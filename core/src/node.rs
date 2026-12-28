use std::{
    path::Path,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
    time::Duration,
};

use anyhow::{Context, Result, ensure};
use iroh::{
    Endpoint, EndpointAddr, EndpointId, RelayMode, TransportAddr,
    endpoint::{Connection, Incoming, QuicTransportConfig, RecvStream, SendStream, presets},
};
use serde::{Deserialize, Serialize};
use tokio::sync::{Semaphore, oneshot};
use std::time::Instant;

use crate::{
    ALPN, Favorite, INVITE_FRAME, Identity, InviteReply, Pick, QUICK_STEP, Request, Selection, Store, Summary, clean_label, shorten,
    limits::{Origin, Strikes, is_local},
    nearby::{Nearby, known_kind}, read_frame, send::Outgoing, source::{MAX_LISTED, title_of}, write_frame,
};

/// How long someone has to answer an invitation.
pub(crate) const ANSWER_TIME: Duration = Duration::from_secs(120);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Network {
    /// Direct when possible, otherwise through a relay.
    Auto,
    /// Never direct. Used to test the path taken between separate networks.
    RelayOnly,
    /// Same network only: contacts no outside server.
    LocalOnly,
}

/// How this device introduces itself, unless the user changes it.
#[derive(Debug, Clone, Default)]
pub struct About {
    pub name: String,
    /// "phone", "tablet", "laptop", "desktop", "terminal", or empty.
    pub kind: String,
    /// Such as "iPhone 16", or empty.
    pub model: String,
}

impl From<&str> for About {
    fn from(name: &str) -> Self {
        Self { name: name.into(), ..Self::default() }
    }
}

/// A device we send to wants its PIN first.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct PinQuestion {
    pub id: u64,
    pub peer: String,
    /// Whether the last one was wrong.
    pub wrong: bool,
}

/// Wrong PINs before the first pause for whoever sent them.
const WRONG_PINS: u32 = 5;
/// Wrong PINs in an hour, from anywhere, before everyone new has to wait.
const WRONG_PINS_AN_HOUR: usize = 60;
/// A declined invitation brings a pause at once, others only if they repeat.
const DECLINED: u32 = 3;

#[derive(Debug, Clone, Serialize)]
pub struct InviteInfo {
    pub id: u64,
    pub peer: String,
    pub peer_id: String,
    pub paired: bool,
    pub summary: Summary,
    /// Every file, or nothing if there are too many to choose from.
    pub files: Vec<Listed>,
}

/// A file named in an invitation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Listed {
    pub path: String,
    pub size: u64,
}

impl Listed {
    /// Without characters that could disturb the screen or disguise the name.
    fn shown(&self) -> Self {
        let path: Vec<_> = self.path.split('/').map(|part| shorten(part, 100)).collect();
        Self { path: path.join("/"), size: self.size }
    }
}

struct Pending {
    info: InviteInfo,
    addr: EndpointAddr,
    /// As sent. The copies in `info` are safe to show.
    summary: Summary,
    files: Vec<Listed>,
    answer: oneshot::Sender<bool>,
}

pub struct Node {
    pub endpoint: Endpoint,
    pub store: Store,
    about: About,
    /// Whether to show up for nearby senders and take invitations.
    listening: bool,
    pub(crate) nearby: Nearby,
    pub(crate) outgoing: Mutex<Vec<Arc<Outgoing>>>,
    /// And what was accepted, if it was an invitation.
    pub(crate) receiving_from: Mutex<Option<(EndpointId, Option<Selection>)>>,
    pending: Mutex<Option<Pending>>,
    next_id: AtomicU64,
    wrong_pins: Strikes,
    /// When all of them came.
    all_wrong_pins: Mutex<Vec<Instant>>,
    /// Invitations from strangers that led to nothing.
    unwanted: Strikes,
    /// Held while the user is asked for a PIN, so that there is one question at a time.
    asking_pin: tokio::sync::Mutex<()>,
    pin_question: Mutex<Option<(PinQuestion, oneshot::Sender<Option<String>>)>>,
}

impl Node {
    pub async fn start(
        dir: &Path,
        about: impl Into<About>,
        network: Network,
        listening: bool,
    ) -> Result<Arc<Self>> {
        let store = Store::open(dir)?;
        let transport = QuicTransportConfig::builder()
            .keep_alive_interval(Duration::from_secs(4))
            .max_idle_timeout(Some(Duration::from_secs(20).try_into()?))
            .build();
        let port = store.settings().port;
        let build = |port: Option<u16>| {
        let builder = match network {
            Network::Auto => Endpoint::builder(presets::N0),
            Network::RelayOnly => Endpoint::builder(presets::N0).clear_ip_transports(),
            Network::LocalOnly => {
                Endpoint::builder(presets::Minimal).relay_mode(RelayMode::Disabled)
            }
        };
            let builder = match port {
                Some(port) => builder.bind_addr((std::net::Ipv4Addr::UNSPECIFIED, port))?,
                None => builder,
            };
            let builder = builder.secret_key(store.secret_key()?).alpns(vec![ALPN.to_vec()]);
            anyhow::Ok(builder.transport_config(transport.clone()))
        };
        let mut bound = build(port)?.bind().await;
        if port.is_some() && bound.is_err() {
            // Another app has the port. Working on any other beats not starting.
            bound = build(None)?.bind().await;
        }
        let endpoint = bound.context("could not open a network socket")?;
        let nearby = match network {
            Network::RelayOnly => Nearby::off(),
            _ => Nearby::start(&endpoint),
        };
        if listening && network != Network::RelayOnly {
            tokio::spawn(crate::hello::answer(endpoint.clone()));
        }
        Ok(Self::assemble(endpoint, store, about, listening, nearby))
    }

    pub(crate) fn assemble(
        endpoint: Endpoint,
        store: Store,
        about: impl Into<About>,
        listening: bool,
        nearby: Nearby,
    ) -> Arc<Self> {
        let node = Arc::new(Self {
            endpoint,
            store,
            about: about.into(),
            listening,
            nearby,
            outgoing: Default::default(),
            receiving_from: Default::default(),
            pending: Default::default(),
            next_id: AtomicU64::new(1),
            wrong_pins: Strikes::new(WRONG_PINS, Duration::from_secs(60)),
            all_wrong_pins: Default::default(),
            unwanted: Strikes::new(DECLINED, Duration::from_secs(30)),
            asking_pin: Default::default(),
            pin_question: Default::default(),
        });
        // Ends when the endpoint closes.
        tokio::spawn(node.clone().accept_loop());
        node
    }

    pub fn device_name(&self) -> String {
        clean_label(&self.store.settings().name.unwrap_or_else(|| self.about.name.clone()))
    }

    pub fn kind(&self) -> String {
        known_kind(&self.store.settings().kind.unwrap_or_else(|| self.about.kind.clone())).into()
    }

    pub fn model(&self) -> String {
        self.store.settings().model.unwrap_or_else(|| self.about.model.clone())
    }

    /// Our address, trimmed so the QR code stays easy to scan.
    pub async fn address(&self) -> EndpointAddr {
        // Without internet there is no relay; carry on with local addresses.
        let _ = tokio::time::timeout(Duration::from_secs(8), self.endpoint.online()).await;
        self.address_now()
    }

    pub(crate) fn address_now(&self) -> EndpointAddr {
        let addr = self.endpoint.addr();
        let relay = addr.addrs.iter().filter(|a| a.is_relay()).take(1);
        let mut ips: Vec<_> = addr.ip_addrs().copied().collect();
        ips.sort_by_key(|a| a.is_ipv6());
        let ips = ips.into_iter().take(4).map(TransportAddr::Ip);
        EndpointAddr::from_parts(addr.id, relay.cloned().chain(ips))
    }

    async fn accept_loop(self: Arc<Self>) {
        let limit = Arc::new(Semaphore::new(32));
        while let Some(incoming) = self.endpoint.accept().await {
            let Ok(permit) = limit.clone().try_acquire_owned() else {
                incoming.refuse();
                continue;
            };
            let node = self.clone();
            tokio::spawn(async move {
                // Failures that matter are reported through the transfer's progress.
                let _ = node.handle(incoming).await;
                drop(permit);
            });
        }
    }

    async fn handle(&self, incoming: Incoming) -> Result<()> {
        let connection = tokio::time::timeout(QUICK_STEP, incoming).await??;
        let (mut tx, mut rx) = tokio::time::timeout(QUICK_STEP, connection.accept_bi()).await??;
        let result = match read_frame(&mut rx, INVITE_FRAME, QUICK_STEP).await? {
            Request::Fetch { secret, device } => {
                self.serve_fetch(&connection, &mut tx, &mut rx, secret, &device).await
            }
            Request::Invite { device, addr, summary, files, pin } => {
                self.take_invite(&connection, &mut tx, device, addr, summary, files, pin).await
            }
            Request::Who => {
                // Anyone who has our ID can ask, so a hidden device stays nameless,
                // and so does every other to those who are far away.
                let me = if self.listening && self.may_know_us(&connection).await {
                    Identity { device: self.device_name(), kind: self.kind(), model: self.model(), listening: true }
                } else {
                    Identity::default()
                };
                write_frame(&mut tx, &me).await
            }
        };
        let _ = tx.finish();
        // Let the last message arrive; the dialing side closes the connection.
        let _ = tokio::time::timeout(Duration::from_secs(3), connection.closed()).await;
        result
    }

    /// Whether the other device is on the same network, or the user knows it.
    async fn may_know_us(&self, connection: &Connection) -> bool {
        let peer = connection.remote_id();
        if self.store.is_known(peer) || self.nearby.addr(peer).is_some() {
            return true;
        }
        // Even a device next to us may start through a relay.
        for _ in 0..30 {
            let own = self.endpoint.addr();
            let near = connection.paths().iter().any(|path| match path.remote_addr() {
                TransportAddr::Ip(addr) => is_local(addr.ip(), own.ip_addrs().map(|a| a.ip())),
                _ => false,
            });
            if near {
                return true;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        false
    }

    #[allow(clippy::too_many_arguments)]
    async fn take_invite(
        &self,
        connection: &Connection,
        tx: &mut SendStream,
        device: String,
        addr: EndpointAddr,
        summary: Summary,
        files: Vec<Listed>,
        pin: Option<String>,
    ) -> Result<()> {
        let peer = connection.remote_id();
        ensure!(addr.id == peer, "an invitation must point back to its sender");
        ensure!(files.len() <= MAX_LISTED, "an invitation with too many files");
        // The title is what people read, so it has to fit the list.
        let honest = files.is_empty()
            || files.len() as u64 == summary.files
                && files.iter().try_fold(0u64, |sum, f| sum.checked_add(f.size)) == Some(summary.size)
                && title_of(files.iter().map(|f| f.path.as_str())) == summary.title;
        ensure!(honest, "an invitation that contradicts itself");
        let again = self.receiving_from.lock().unwrap().as_ref().is_some_and(|(from, accepted)| {
            *from == peer && accepted.as_ref().is_none_or(|a| a.is_of(&summary, &files))
        });
        if again {
            // The sender restarted; our receive loop is already retrying.
            let reply = InviteReply { accepted: true, needs_pin: false, reason: String::new() };
            return write_frame(tx, &reply).await;
        }
        let no = |needs_pin, reason: &str| InviteReply { accepted: false, needs_pin, reason: reason.into() };
        let (stranger, origin) = (!self.store.is_known(peer), Origin::of(connection));
        if self.listening && let Some(reply) = self.check_pin(peer, origin, pin.as_deref()) {
            let reason = if reply { "This device needs a PIN." } else { "Too many wrong PINs. Try again later." };
            return write_frame(tx, &no(reply, reason)).await;
        }
        if self.listening && stranger && self.unwanted.paused(origin) {
            return write_frame(tx, &no(false, "The other device declined.")).await;
        }
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let (answer, answered) = oneshot::channel();
        let refused = {
            let mut pending = self.pending.lock().unwrap();
            if !self.listening {
                Some("This device is not receiving right now.")
            } else if pending.is_some() || self.receiving_from.lock().unwrap().is_some() {
                Some("The other device is busy with another transfer.")
            } else {
                let info = InviteInfo {
                    id,
                    peer: clean_label(&device),
                    peer_id: peer.to_string(),
                    paired: self.store.is_trusted(peer),
                    summary: Summary { title: clean_label(&summary.title), ..summary.clone() },
                    files: files.iter().map(Listed::shown).collect(),
                };
                *pending = Some(Pending { info, addr, summary, files, answer });
                None
            }
        };
        if let Some(reason) = refused {
            return write_frame(tx, &no(false, reason)).await;
        }
        let accepted = tokio::select! {
            answer = answered => answer.ok(),
            _ = tokio::time::sleep(ANSWER_TIME) => None,
            _ = connection.closed() => None,
        };
        if stranger {
            match accepted {
                Some(true) => self.unwanted.forgive(origin),
                Some(false) => self.unwanted.add(origin, DECLINED),
                None => self.unwanted.add(origin, 1),
            }
        }
        let accepted = accepted.unwrap_or(false);
        self.pending.lock().unwrap().take_if(|p| p.info.id == id);
        let reason = if accepted { "" } else { "The other device declined." };
        write_frame(tx, &InviteReply { accepted, needs_pin: false, reason: reason.into() }).await
    }

    /// `None` if the sender may go on, otherwise whether another try is allowed.
    /// Devices the user already knows need no PIN.
    fn check_pin(&self, peer: EndpointId, from: Origin, given: Option<&str>) -> Option<bool> {
        let wanted = self.store.settings().pin.filter(|_| !self.store.is_known(peer))?;
        let Some(given) = given else { return Some(true) };
        let mut all = self.all_wrong_pins.lock().unwrap();
        all.retain(|at| at.elapsed() < Duration::from_secs(60 * 60));
        if self.wrong_pins.paused(from) || all.len() >= WRONG_PINS_AN_HOUR {
            return Some(false);
        }
        // blake3's Hash comparison is constant time.
        if blake3::hash(given.trim().as_bytes()) == blake3::hash(wanted.as_bytes()) {
            self.wrong_pins.forgive(from);
            return None;
        }
        self.wrong_pins.add(from, 1);
        all.push(Instant::now());
        Some(true)
    }

    /// The PIN that the user should be asked for, if any.
    pub fn pin_question(&self) -> Option<PinQuestion> {
        self.pin_question.lock().unwrap().as_ref().map(|(question, _)| question.clone())
    }

    /// Answer `pin_question`, or give up with `None`.
    pub fn give_pin(&self, pin: Option<String>) {
        if let Some((_, answer)) = self.pin_question.lock().unwrap().take() {
            let _ = answer.send(pin);
        }
    }

    pub(crate) async fn ask_pin(&self, peer: String, wrong: bool) -> Option<String> {
        /// Withdraws the question, also when sending is cancelled.
        struct Done<'a>(&'a Node);
        impl Drop for Done<'_> {
            fn drop(&mut self) {
                self.0.pin_question.lock().unwrap().take();
            }
        }
        let _one_at_a_time = self.asking_pin.lock().await;
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let (answer, answered) = oneshot::channel();
        *self.pin_question.lock().unwrap() = Some((PinQuestion { id, peer, wrong }, answer));
        let _done = Done(self);
        tokio::time::timeout(ANSWER_TIME, answered).await.ok()?.ok()?
    }

    /// The invitation waiting for an answer, if any.
    pub fn pending_invite(&self) -> Option<InviteInfo> {
        self.pending.lock().unwrap().as_ref().map(|p| p.info.clone())
    }

    /// Answer an invitation. When accepted, returns where to receive from, and
    /// what: the sender must not offer anything else then.
    pub fn answer_invite(&self, id: u64, accept: bool) -> Option<(EndpointAddr, Selection)> {
        let pending = self.pending.lock().unwrap().take_if(|p| p.info.id == id)?;
        let delivered = pending.answer.send(accept).is_ok();
        let accepted = Selection::all(&pending.summary, &pending.files);
        (accept && delivered).then_some((pending.addr, accepted))
    }

    /// Accept an invitation, but only for some of its files.
    pub fn accept_some(
        &self,
        id: u64,
        picks: Vec<Pick>,
    ) -> Result<Option<(EndpointAddr, Selection)>> {
        let selection = {
            let pending = self.pending.lock().unwrap();
            let Some(pending) = pending.as_ref().filter(|p| p.info.id == id) else {
                return Ok(None);
            };
            Selection::some(picks, &pending.summary, &pending.files)?
        };
        Ok(self.answer_invite(id, true).map(|(from, _)| (from, selection)))
    }

    pub(crate) async fn dial(
        &self,
        to: EndpointAddr,
    ) -> Result<(Connection, SendStream, RecvStream)> {
        let connection =
            tokio::time::timeout(Duration::from_secs(30), self.endpoint.connect(to, ALPN))
                .await
                .context("could not reach the other device")?
                .context("could not reach the other device")?;
        let (tx, rx) = connection.open_bi().await?;
        Ok((connection, tx, rx))
    }

    /// The user's own name for a device comes first.
    pub fn device_name_of(&self, id: &str) -> Option<String> {
        let favorite = self.store.favorites().into_iter().find(|(f, _)| f == id);
        let nearby = || self.nearby.list().into_iter().find(|d| d.id == id).map(|d| d.name);
        let paired = || self.store.peers().into_iter().find(|(p, _)| p == id);
        favorite.map(|(_, f)| f.name).or_else(nearby).or_else(|| paired().map(|(_, p)| p.name))
    }

    /// Keep a device at hand, under the user's own name for it if given.
    pub fn add_favorite(&self, id: &str, name: Option<&str>) -> Result<()> {
        let name = name.map(clean_label).or_else(|| self.device_name_of(id));
        let name = name.context("that device is no longer nearby")?;
        let old = self.store.favorites().into_iter().find(|(f, _)| f == id);
        let addr = self.nearby.addr(id.parse()?).or(old.and_then(|(_, f)| f.addr));
        self.store.set_favorite(id, Some(Favorite { name, addr }))
    }

    /// Resolve a device by ID or name among paired and nearby devices.
    pub fn find_device(&self, wanted: &str) -> Result<EndpointAddr> {
        let nearby = self.nearby.list();
        let known = nearby
            .iter()
            .map(|d| (d.id.clone(), d.name.clone()))
            .chain(self.store.peers().into_iter().map(|(id, p)| (id, p.name)))
            .chain(self.store.favorites().into_iter().map(|(id, f)| (id, f.name)));
        let mut ids: Vec<String> = known
            .filter(|(id, name)| id == wanted || name.eq_ignore_ascii_case(wanted))
            .map(|(id, _)| id)
            .collect();
        ids.sort();
        ids.dedup();
        ensure!(ids.len() < 2, "several devices are called \"{wanted}\"; use the ID instead");
        let id: EndpointId = ids
            .first()
            .with_context(|| format!("no paired or nearby device is called \"{wanted}\""))?
            .parse()?;
        Ok(self.nearby.addr(id).unwrap_or_else(|| EndpointAddr::new(id)))
    }
}
