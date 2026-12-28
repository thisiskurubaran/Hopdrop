use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use anyhow::{Context, Result, bail, ensure};
use iroh::{EndpointAddr, endpoint::{Connection, ConnectionError, RecvStream, SendStream}};
use serde::Deserialize;
use tokio::task::block_in_place;

use crate::{
    CHUNK, Done, Fatal, Item, LARGE_FRAME, Listed, Node, QUICK_STEP, Reply, Request, STOPPED, Shared, State, Summary, Ticket, Want,
    clean_label, fatal, read_frame, route,
    source::{self, MAX_FILES, MAX_TEXT},
    stage::{self, Stage},
    write_frame,
};

/// Stop retrying after this long without a single new byte.
const GIVE_UP_AFTER: Duration = Duration::from_secs(600);
/// About 40 seconds of a sender having nothing for us, or of damaged data.
const MAX_FUTILE: u32 = 8;

#[derive(Debug, Clone, PartialEq)]
pub enum Received {
    Files(Vec<PathBuf>),
    Text(String),
}

/// One file to receive from an invitation, by its place in the list.
#[derive(Debug, Clone, Deserialize)]
pub struct Pick {
    pub index: usize,
    /// What to call it instead. Its folder stays the same.
    pub name: Option<String>,
}

/// What was accepted: an invitation, or only some of its files, and under what names.
#[derive(Debug, Clone)]
pub struct Selection {
    /// Everything if there are none.
    picks: Option<Vec<Pick>>,
    /// What we were asked about, to notice if the sender offers something else.
    summary: Summary,
    listed: Vec<Listed>,
}

impl Selection {
    pub(crate) fn all(summary: &Summary, listed: &[Listed]) -> Self {
        Self { picks: None, summary: summary.clone(), listed: listed.to_vec() }
    }

    pub(crate) fn is_of(&self, summary: &Summary, listed: &[Listed]) -> bool {
        self.summary == *summary && self.listed == listed
    }

    pub(crate) fn some(mut picks: Vec<Pick>, summary: &Summary, listed: &[Listed]) -> Result<Self> {
        picks.sort_by_key(|p| p.index);
        picks.dedup_by_key(|p| p.index);
        ensure!(!picks.is_empty(), "choose at least one file");
        ensure!(picks.iter().all(|p| p.index < listed.len()), "that file is not in the list");
        Ok(Self { picks: Some(picks), ..Self::all(summary, listed) })
    }

    /// The chosen items under their new names, with their place in the offer.
    fn apply(&self, items: Vec<Item>, is_text: bool) -> Result<(Vec<usize>, Vec<Item>)> {
        // Long lists do not fit into an invitation. Then we only know the summary.
        let same = (self.listed.is_empty() || items.len() == self.listed.len())
            && items.iter().zip(&self.listed).all(|(i, l)| i.path == l.path && i.size == l.size)
            && items.len() as u64 == self.summary.files
            && items.iter().try_fold(0u64, |sum, i| sum.checked_add(i.size)) == Some(self.summary.size)
            && source::title(&items, is_text) == self.summary.title
            && is_text == self.summary.is_text;
        ensure!(same, fatal("the sender now offers something else"));
        let Some(picks) = &self.picks else { return Ok(((0..items.len()).collect(), items)) };
        let chosen = picks.iter().map(|pick| {
            let mut item = items[pick.index].clone();
            let name = pick.name.as_deref().map(str::trim).filter(|n| !n.is_empty());
            if let Some(name) = name {
                // A name, not a path. Everything else is cleaned up when saving.
                let name = name.replace(['/', '\\'], "_");
                item.path = match item.path.rsplit_once('/') {
                    Some((folder, _)) => format!("{folder}/{name}"),
                    None => name,
                };
            }
            (pick.index, item)
        });
        Ok(chosen.unzip())
    }
}

struct Receiving<'a>(&'a Node);

impl Drop for Receiving<'_> {
    fn drop(&mut self) {
        *self.0.receiving_from.lock().unwrap() = None;
    }
}

impl Node {
    /// Fetch what a sender is offering, reconnecting until it is complete.
    pub async fn receive(
        &self,
        from: EndpointAddr,
        secret: Option<[u8; 16]>,
        folder: &Path,
        progress: Shared,
    ) -> Result<Received> {
        self.receive_chosen(from, secret, None, folder, progress).await
    }

    /// The same, but only for what was accepted.
    pub async fn receive_chosen(
        &self,
        from: EndpointAddr,
        secret: Option<[u8; 16]>,
        selection: Option<Selection>,
        folder: &Path,
        progress: Shared,
    ) -> Result<Received> {
        {
            let mut current = self.receiving_from.lock().unwrap();
            ensure!(current.is_none(), "something else is already being received");
            *current = Some((from.id, selection.clone()));
        }
        let _receiving = Receiving(self);
        progress.update(|p| p.state = State::Connecting);

        // Kept between attempts, so a reconnect need not read everything again.
        let mut stage = None;
        let mut futile = 0;
        let mut best = 0;
        let mut last_gain = Instant::now();
        let mut wait = Duration::from_millis(500);
        loop {
            let error = match self
                .fetch(&from, secret, selection.as_ref(), folder, &progress, &mut stage)
                .await
            {
                Ok(Some(received)) => {
                    progress.update(|p| {
                        p.bytes = p.size;
                        p.message.clear();
                        match &received {
                            Received::Text(text) => p.text = Some(text.clone()),
                            Received::Files(files) => {
                                p.saved = files.iter().map(|f| f.display().to_string()).collect();
                            }
                        }
                    });
                    if self.store.keeps_history() {
                        // The files have arrived, whether or not this works.
                        let _ = self.store.history.add(progress.get());
                    }
                    // Last, so that whoever sees this can already look it up.
                    progress.update(|p| p.state = State::Done);
                    return Ok(received);
                }
                Ok(None) => {
                    futile += 1;
                    let message = "the sender has nothing for this device any more";
                    if futile >= MAX_FUTILE { fatal(message) } else { anyhow::anyhow!(message) }
                }
                Err(error) => error,
            };
            let bytes = progress.get().bytes;
            if bytes > best {
                (best, futile) = (bytes, 0);
                last_gain = Instant::now();
                wait = Duration::from_millis(500);
            }
            let give_up = error.is::<Fatal>() || last_gain.elapsed() > GIVE_UP_AFTER;
            progress.update(|p| {
                p.state = if give_up { State::Failed } else { State::Reconnecting };
                p.message = format!("{error:#}");
            });
            if give_up {
                return Err(error);
            }
            tokio::time::sleep(wait).await;
            wait = (wait * 2).min(Duration::from_secs(8));
        }
    }

    pub async fn receive_ticket(
        &self,
        ticket: Ticket,
        folder: &Path,
        progress: Shared,
    ) -> Result<Received> {
        self.receive(ticket.addr, Some(ticket.secret), folder, progress).await
    }

    /// Fetch from the device we paired with or used most recently.
    pub async fn receive_from_last(&self, folder: &Path, progress: Shared) -> Result<Received> {
        let (id, peer) = self.store.peers().into_iter().next().context("no paired device yet")?;
        let addr = match peer.addr {
            Some(addr) => addr,
            None => EndpointAddr::new(id.parse()?),
        };
        progress.update(|p| p.peer = peer.name);
        self.receive(addr, None, folder, progress).await
    }

    /// One attempt. `None` means the sender has nothing for us right now.
    async fn fetch(
        &self,
        from: &EndpointAddr,
        secret: Option<[u8; 16]>,
        selection: Option<&Selection>,
        folder: &Path,
        progress: &Shared,
        stage: &mut Option<Stage>,
    ) -> Result<Option<Received>> {
        let (connection, tx, rx) = self.dial(from.clone()).await?;
        let fetched = self.fetch_over(&connection, tx, rx, from, secret, selection, folder, progress, stage).await;
        match connection.close_reason() {
            Some(ConnectionError::ApplicationClosed(close)) if fetched.is_err() && close.error_code == STOPPED.into() => {
                Err(fatal("the sender stopped early"))
            }
            _ => fetched,
        }
    }

    #[allow(clippy::too_many_arguments)]
    async fn fetch_over(
        &self,
        connection: &Connection,
        mut tx: SendStream,
        mut rx: RecvStream,
        from: &EndpointAddr,
        secret: Option<[u8; 16]>,
        selection: Option<&Selection>,
        folder: &Path,
        progress: &Shared,
        stage: &mut Option<Stage>,
    ) -> Result<Option<Received>> {
        let device = self.device_name();
        write_frame(&mut tx, &Request::Fetch { secret, device }).await?;
        let (device, items, text, pair) = match read_frame(&mut rx, LARGE_FRAME, QUICK_STEP).await?
        {
            Reply::Offer { device, items, text, pair } => (device, items, text, pair),
            Reply::Refused(reason) => return Err(fatal(clean_label(&reason))),
            Reply::NothingYet => return Ok(None),
        };
        ensure!(items.len() <= MAX_FILES, fatal("the sender listed too many files"));
        let offered = items.len();
        let (places, items) = match selection {
            Some(selection) => selection.apply(items, text.is_some())?,
            None => ((0..offered).collect(), items),
        };
        let total = items.iter().try_fold(0u64, |sum, i| sum.checked_add(i.size));
        let total = total.context(Fatal("the sender listed impossible sizes".into()))?;
        // Accepting one invitation does not pair; scanning a code does. The sender
        // must not be the one to decide that.
        if pair && (secret.is_some() || self.store.is_trusted(from.id)) {
            self.store.trust(from.id, &device, Some(from.clone()))?;
        }

        // A different offer means that the sender started something new.
        if stage.as_ref().is_none_or(|s| s.id != stage::id(&items)) {
            *stage = None;
            if !items.is_empty() {
                *stage = Some(block_in_place(|| Stage::open(folder, &items))?);
            }
        }
        let resumed = stage.as_ref().map_or(0, Stage::received);
        progress.update(|p| {
            p.state = State::Transferring;
            p.peer = clean_label(&device);
            p.title = clean_label(&source::title(&items, text.is_some()));
            p.files = items.len() as u64;
            p.size = total;
            p.bytes = resumed;
            p.resumed_from = resumed;
            p.message.clear();
        });
        let mut offsets = vec![None; offered];
        for (place, offset) in places.into_iter().zip(stage.iter().flat_map(Stage::offsets)) {
            offsets[place] = Some(offset);
        }
        write_frame(&mut tx, &Want { offsets }).await?;

        let mut ok = true;
        if let Some(stage) = stage {
            for index in 0..items.len() {
                let mut fetched = false;
                while stage.remaining(index) > 0 {
                    // The QUIC idle timeout turns a dead link into an error here.
                    let room = (CHUNK as u64).min(stage.remaining(index)) as usize;
                    let Some(chunk) = rx.read_chunk(room).await? else {
                        bail!("the sender stopped early")
                    };
                    block_in_place(|| stage.append(index, &chunk))
                        .map_err(|e| fatal(format!("cannot save the file: {e}")))?;
                    fetched = true;
                    progress.update(|p| {
                        p.bytes += chunk.len() as u64;
                        p.route = route(connection);
                    });
                }
                if fetched {
                    ok &= block_in_place(|| stage.finish(index))?;
                }
            }
        }

        // Files are moved into place before we report success, so a lost
        // acknowledgement is not a failure.
        let received = match (ok, text) {
            (false, _) => None,
            (true, Some(text)) => {
                ensure!(text.len() <= MAX_TEXT, fatal("the sender sent too much text"));
                Some(Received::Text(text))
            }
            (true, None) => {
                let stage = stage.take().context(Fatal("the sender offered nothing".into()))?;
                Some(Received::Files(block_in_place(|| stage.publish())?))
            }
        };
        let _ = write_frame(&mut tx, &Done { ok }).await;
        let _ = tx.finish();
        let _ = tokio::time::timeout(Duration::from_secs(3), tx.stopped()).await;
        connection.close(0u32.into(), b"finished");
        match received {
            Some(received) => Ok(Some(received)),
            None => bail!("some data arrived damaged; fetching it again"),
        }
    }
}
