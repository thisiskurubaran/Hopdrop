use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    time::{Duration, Instant},
};

use anyhow::{Context, Result, bail, ensure};
use iroh::{
    EndpointAddr, EndpointId,
    endpoint::{Connection, RecvStream, SendStream},
};
use tokio::{sync::mpsc, task::block_in_place};
use tokio_util::sync::CancellationToken;

use crate::{
    CHUNK, Done, InviteReply, LARGE_FRAME, Node, Offered, Reply, Request, SLOW_STEP, SMALL_FRAME, STOPPED,
    Shared, State, Want, clean_label, fatal, node::ANSWER_TIME, read_frame, route,
    source::read_at, write_frame,
};

/// After accepting, a receiver that stays away this long has given up.
const ABANDONED_AFTER: Duration = Duration::from_secs(600);

pub fn new_secret() -> [u8; 16] {
    let mut secret = [0u8; 16];
    getrandom::fill(&mut secret).expect("the system has a random source");
    secret
}

/// Who may fetch what we are offering.
pub enum Audience {
    /// Paired devices, plus one new device that knows this secret.
    Paired([u8; 16]),
    /// Exactly one device, which we invited.
    Only(EndpointId),
}

pub(crate) struct Outgoing {
    offered: Offered,
    only: Option<EndpointId>,
    /// Removed once used.
    secret: Mutex<Option<[u8; 16]>>,
    progress: Shared,
    active: AtomicUsize,
    last_active: Mutex<Instant>,
    received: Mutex<bool>,
    finished: mpsc::UnboundedSender<Result<()>>,
    /// Ends running transfers too.
    stopped: CancellationToken,
}

/// Withdraws the offer when sending ends, including when it is cancelled.
struct Withdraw<'a>(&'a Node, Arc<Outgoing>);

impl Withdraw<'_> {
    /// It was received. Others who are still fetching it may finish.
    fn received(&self, result: &Result<()>) {
        *self.1.received.lock().unwrap() = result.is_ok();
    }
}

impl Drop for Withdraw<'_> {
    fn drop(&mut self) {
        if !*self.1.received.lock().unwrap() {
            self.1.stopped.cancel();
        }
        self.0.outgoing.lock().unwrap().retain(|o| !Arc::ptr_eq(o, &self.1));
    }
}

impl Node {
    /// Offer files until one device has received and verified all of them.
    pub async fn serve(&self, offered: Offered, to: Audience, progress: Shared) -> Result<()> {
        let (withdraw, mut finished) = self.offer(offered, to, &progress)?;
        let result = finished.recv().await.context("sending stopped")?;
        withdraw.received(&result);
        conclude(&progress, result)
    }

    /// Ask a device to accept, then serve it.
    pub async fn send_to(
        &self,
        to: EndpointAddr,
        offered: Offered,
        progress: Shared,
    ) -> Result<()> {
        let (summary, files) = (offered.summary(), offered.listed());
        let (withdraw, mut finished) =
            self.offer(offered, Audience::Only(to.id), &progress)?;
        let served = async {
            self.invite(to, summary, files).await?;
            progress.update(|p| {
                if p.state == State::Waiting {
                    p.state = State::Connecting;
                }
            });
            *withdraw.1.last_active.lock().unwrap() = Instant::now();
            loop {
                tokio::select! {
                    result = finished.recv() => return result.context("sending stopped")?,
                    _ = tokio::time::sleep(Duration::from_secs(5)) => {
                        let idle = withdraw.1.active.load(Ordering::SeqCst) == 0;
                        let since = withdraw.1.last_active.lock().unwrap().elapsed();
                        ensure!(!idle || since < ABANDONED_AFTER, "the other device went away");
                    }
                }
            }
        };
        let result = served.await;
        withdraw.received(&result);
        conclude(&progress, result)
    }

    /// Send the same thing to several devices at once. Each one accepts or
    /// declines for itself. Fails only if nobody received it.
    pub async fn send_to_all(
        &self,
        to: Vec<(String, EndpointAddr)>,
        offered: Offered,
        progress: Shared,
    ) -> Result<()> {
        let summary = offered.summary();
        let each: Vec<Shared> = to.iter().map(|_| Shared::default()).collect();
        let names: Vec<String> = to.iter().map(|(name, _)| clean_label(name)).collect();
        progress.update(|p| {
            p.sending = true;
            p.title = summary.title;
            p.files = summary.files;
            p.size = summary.size * to.len() as u64;
            p.peer = format!("{} devices", to.len());
        });
        let combine = || {
            let now: Vec<_> = each.iter().map(Shared::get).collect();
            // Show the liveliest state of them all.
            let order = [State::Transferring, State::Reconnecting, State::Connecting];
            let state = order.into_iter().find(|s| now.iter().any(|p| p.state == *s));
            progress.update(|p| {
                p.state = state.unwrap_or(State::Waiting);
                // Someone may have accepted only some of the files.
                p.size = now.iter().map(|p| p.size).sum();
                p.bytes = now.iter().map(|p| p.bytes).sum();
                p.recipients = std::iter::zip(&names, now)
                    .map(|(name, p)| crate::Recipient {
                        name: name.clone(),
                        state: p.state,
                        bytes: p.bytes,
                        message: p.message,
                    })
                    .collect();
            });
        };
        let sends = to.into_iter().zip(&each).map(|((_, addr), progress)| {
            self.send_to(addr, offered.clone(), progress.clone())
        });
        let mut all = std::pin::pin!(n0_future::join_all(sends));
        let results = loop {
            tokio::select! {
                results = &mut all => break results,
                _ = tokio::time::sleep(Duration::from_millis(200)) => combine(),
            }
        };
        combine();
        let failed: Vec<_> = std::iter::zip(&names, &results)
            .filter_map(|(name, result)| Some(format!("{name}: {:#}", result.as_ref().err()?)))
            .collect();
        let message = failed.join("\n");
        let outcome =
            if failed.len() == results.len() { Err(fatal(message.clone())) } else { Ok(()) };
        let outcome = conclude(&progress, outcome);
        progress.update(|p| p.message = message);
        outcome
    }

    fn offer(
        &self,
        offered: Offered,
        to: Audience,
        progress: &Shared,
    ) -> Result<(Withdraw<'_>, mpsc::UnboundedReceiver<Result<()>>)> {
        let summary = offered.summary();
        progress.update(|p| {
            p.state = State::Waiting;
            p.sending = true;
            p.title = summary.title;
            p.files = summary.files;
            p.size = summary.size;
        });
        let (sender, receiver) = mpsc::unbounded_channel();
        let (only, secret) = match to {
            Audience::Only(id) => (Some(id), None),
            Audience::Paired(secret) => (None, Some(secret)),
        };
        let outgoing = Arc::new(Outgoing {
            offered,
            only,
            secret: Mutex::new(secret),
            progress: progress.clone(),
            active: AtomicUsize::new(0),
            last_active: Mutex::new(Instant::now()),
            received: Mutex::new(false),
            finished: sender,
            stopped: CancellationToken::new(),
        });
        let mut offers = self.outgoing.lock().unwrap();
        // Several offers may be open, but only one for each audience.
        let clash = offers.iter().any(|o| o.only == outgoing.only);
        ensure!(!clash, "something else is already being sent");
        offers.push(outgoing.clone());
        drop(offers);
        Ok((Withdraw(self, outgoing), receiver))
    }

    async fn invite(
        &self,
        to: EndpointAddr,
        summary: crate::Summary,
        files: Vec<crate::Listed>,
    ) -> Result<()> {
        let addr = self.address_now();
        let mut pin = None;
        loop {
            let (connection, mut tx, mut rx) = self.dial(to.clone()).await?;
            let request = Request::Invite {
                device: self.device_name(),
                addr: addr.clone(),
                summary: summary.clone(),
                files: files.clone(),
                pin: pin.clone(),
            };
            write_frame(&mut tx, &request).await?;
            let patience = ANSWER_TIME + Duration::from_secs(10);
            let reply: Result<InviteReply> = read_frame(&mut rx, SMALL_FRAME, patience).await;
            connection.close(0u32.into(), b"finished");
            let reply = reply?;
            if !reply.needs_pin {
                ensure!(reply.accepted, fatal(clean_label(&reply.reason)));
                return Ok(());
            }
            let peer = self.device_name_of(&to.id.to_string()).unwrap_or("The other device".into());
            let given = self.ask_pin(peer, pin.is_some()).await;
            pin = Some(given.ok_or_else(|| fatal("The other device needs a PIN."))?);
        }
    }

    pub(crate) async fn serve_fetch(
        &self,
        connection: &Connection,
        tx: &mut SendStream,
        rx: &mut RecvStream,
        secret: Option<[u8; 16]>,
        device: &str,
    ) -> Result<()> {
        // QUIC has already proved that the peer holds the key behind this ID.
        let id = connection.remote_id();
        let outgoing = {
            let offers = self.outgoing.lock().unwrap();
            let theirs = offers.iter().find(|o| o.only == Some(id));
            let open = || offers.iter().find(|o| o.only.is_none());
            theirs.or_else(open).or(offers.first()).cloned()
        };
        let Some(outgoing) = outgoing else {
            return write_frame(tx, &Reply::NothingYet).await;
        };
        let allowed = match outgoing.only {
            Some(only) => only == id,
            None => {
                let mut expected = outgoing.secret.lock().unwrap();
                let matches = match (secret, *expected) {
                    // blake3's Hash comparison is constant time.
                    (Some(given), Some(wanted)) => blake3::hash(&given) == blake3::hash(&wanted),
                    _ => false,
                };
                if matches {
                    *expected = None;
                    // Pair now, so this device can reconnect after a drop.
                    self.store.trust(id, device, None)?;
                }
                matches || self.store.is_trusted(id)
            }
        };
        if !allowed {
            let reason = "This device is not allowed, or the code was already used.";
            return write_frame(tx, &Reply::Refused(reason.into())).await;
        }

        outgoing.active.fetch_add(1, Ordering::SeqCst);
        let own_name = self.device_name();
        let result = tokio::select! {
            biased;
            _ = outgoing.stopped.cancelled() => {
                // Says so, or the other device would keep trying.
                connection.close(STOPPED.into(), b"stopped");
                Err(fatal("sending stopped"))
            }
            result = outgoing.transfer(connection, tx, rx, &own_name, device) => result,
        };
        *outgoing.last_active.lock().unwrap() = Instant::now();
        let others = outgoing.active.fetch_sub(1, Ordering::SeqCst) - 1;
        match result {
            Err(error) if !error.is::<crate::Fatal>() => {
                outgoing.progress.update(|p| {
                    p.message = format!("{error:#}");
                    if others == 0 && p.state == State::Transferring {
                        p.state = State::Reconnecting;
                    }
                });
                Err(error)
            }
            conclusive => {
                let _ = outgoing.finished.send(conclusive);
                Ok(())
            }
        }
    }
}

impl Outgoing {
    async fn transfer(
        &self,
        connection: &Connection,
        tx: &mut SendStream,
        rx: &mut RecvStream,
        own_name: &str,
        peer_name: &str,
    ) -> Result<()> {
        let items = &self.offered.items;
        let offer = Reply::Offer {
            device: own_name.to_owned(),
            items: items.to_vec(),
            text: self.offered.text.clone(),
            pair: self.only.is_none(),
        };
        write_frame(tx, &offer).await?;
        let Want { offsets } = read_frame(rx, LARGE_FRAME, SLOW_STEP).await?;
        ensure!(
            offsets.len() == items.len() && offsets.iter().zip(&**items).all(|(o, i)| o.is_none_or(|o| o <= i.size)),
            "the other device asked for data that does not exist"
        );

        let resumed = offsets.iter().flatten().sum();
        let wanted = || std::iter::zip(&offsets, &**items).filter(|(o, _)| o.is_some());
        let (files, size) = (wanted().count() as u64, wanted().map(|(_, i)| i.size).sum());
        self.progress.update(|p| {
            p.state = State::Transferring;
            p.peer = clean_label(peer_name);
            p.files = files;
            p.size = size;
            p.bytes = resumed;
            p.resumed_from = resumed;
            p.message.clear();
        });

        let mut buffer = vec![0u8; CHUNK];
        for (index, (item, start)) in items.iter().zip(offsets).enumerate() {
            let Some(start) = start.filter(|start| *start < item.size) else { continue };
            let source = match block_in_place(|| self.offered.sources[index].open(item.size)) {
                Ok(source) => source,
                Err(error) => {
                    // The receiver sees the stream end early and learns why on retry.
                    return Err(fatal(format!("{error:#}")));
                }
            };
            let mut position = start;
            while position < item.size {
                let room = buffer.len().min((item.size - position) as usize);
                let read = block_in_place(|| read_at(&source, &mut buffer[..room], position))?;
                ensure!(read > 0, fatal("a file became shorter while sending"));
                tx.write_all(&buffer[..read]).await?;
                position += read as u64;
                self.progress.update(|p| {
                    p.bytes += read as u64;
                    p.route = route(connection);
                });
                #[cfg(test)]
                {
                    let sent = self.progress.get().bytes;
                    let mut cut = self.offered.cut_once_after.lock().unwrap();
                    if cut.is_some_and(|limit| sent >= limit) {
                        *cut = None;
                        connection.close(1u32.into(), b"test");
                        bail!("test cut the connection");
                    }
                }
            }
        }

        let done: Done = read_frame(rx, SMALL_FRAME, SLOW_STEP).await?;
        if !done.ok {
            bail!("some data arrived damaged; the other device will retry");
        }
        Ok(())
    }
}

fn conclude(progress: &Shared, result: Result<()>) -> Result<()> {
    progress.update(|p| match &result {
        Ok(()) => {
            p.state = State::Done;
            p.bytes = p.size;
            p.message.clear();
        }
        Err(error) => {
            p.state = State::Failed;
            p.message = format!("{error:#}");
        }
    });
    result
}
