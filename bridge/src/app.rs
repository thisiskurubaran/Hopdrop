use std::{
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex, OnceLock,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

use anyhow::{Context, Result, ensure};
use hopdrop_core::{
    About, Audience, EndpointAddr, Input, InviteInfo, Language, LinkOptions, Network, Node, Offered, Pick, Selection, Shared, State, Store, Ticket, WebLink, check_pin, networks, new_secret,
};
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::{runtime::Runtime, task::JoinHandle};

#[derive(Deserialize)]
#[serde(tag = "do", rename_all = "snake_case")]
enum Command {
    /// All texts in the first of these languages that we speak, such as "de-AT".
    /// Errors and help follow in it. Works before `Start`.
    Words { prefer: Vec<String> },
    /// Must come first. Later calls change nothing.
    Start {
        data: PathBuf,
        folder: PathBuf,
        device: String,
        /// See `About`.
        #[serde(default)]
        kind: String,
        #[serde(default)]
        model: String,
    },
    /// Everything the screen shows.
    Status,
    /// With a code, or from the last paired device if it is empty.
    Receive { code: String },
    /// With `picks`, accept only those files.
    Answer { id: u64, accept: bool, picks: Option<Vec<Pick>> },
    /// Receive from paired devices and favorites without asking.
    AutoAccept { on: bool },
    /// Where to save, or null for the folder given at the start.
    Folder { path: Option<PathBuf> },
    KeepHistory { on: bool },
    /// What was received. Ask again when `history` in the status changes.
    History,
    /// Forget one entry, or everything. Files stay.
    ForgetHistory { id: Option<u64> },
    /// The app moved a received file or folder somewhere else.
    Moved { from: String, to: String },
    /// Send files, or `text` if there are none. The target is a device ID,
    /// "code" to show a pairing code, or "link" to share through a web page.
    /// With several device IDs in `targets`, sends to all of them instead.
    /// Text that comes with files is sent as a file.
    Send {
        #[serde(default)]
        target: String,
        #[serde(default)]
        targets: Vec<String>,
        files: Vec<Source>,
        text: String,
        #[serde(flatten)]
        link: Linking,
    },
    /// Let browsers send files and text to us through a web page.
    Inbox(Linking),
    /// Answer `pin_question` in the status, or give up with null.
    Pin { pin: Option<String> },
    /// Change one setting. See `set`.
    Set { key: String, value: Value },
    /// The networks that this device is connected to.
    Networks,
    /// Pages of explanations, the same in every app.
    Help,
    /// Close the network and open it again.
    Restart,
    /// Let someone who opened the link in, or not.
    AnswerVisitor { id: u64, accept: bool },
    /// Look for a device at an address that the user typed.
    Find { address: String },
    /// Look around again, also where multicast is blocked.
    Rescan,
    /// Add or rename a favorite, or remove it.
    Favorite { id: String, on: bool, name: Option<String> },
    /// Stop, keeping partial files so that a later receive resumes.
    Cancel,
    /// Android hides network changes from native code, so the app reports them.
    NetworkChanged,
    LocalOnly { on: bool },
    Forget { id: String },
}

/// How a web link lets visitors in.
#[derive(Deserialize)]
struct Linking {
    /// The PIN, or true to have one chosen.
    #[serde(default)]
    pin: Value,
    #[serde(default)]
    ask: bool,
    #[serde(default)]
    https: bool,
}

impl Linking {
    fn options(self, node: &Node) -> LinkOptions {
        let pin = match self.pin {
            Value::String(pin) => Some(pin),
            Value::Bool(true) => Some(String::new()),
            _ => None,
        };
        let port = node.store.settings().port;
        LinkOptions { pin, ask: self.ask, https: self.https, port }
    }
}

#[derive(Deserialize)]
struct Source {
    /// A path to open, or just a name when `fd` is given.
    path: String,
    /// An open file, which now belongs to us.
    fd: Option<i32>,
}

/// The one transfer that the app runs at a time.
#[derive(Default)]
struct Job {
    progress: Shared,
    /// Pairing code or web address to show as a QR code.
    code: Arc<Mutex<String>>,
    /// Shared until this is dropped.
    link: Arc<Mutex<Option<WebLink>>>,
    task: Option<JoinHandle<()>>,
}

struct App {
    runtime: Runtime,
    data: PathBuf,
    folder: PathBuf,
    about: About,
    /// Replaced when the network setting changes.
    node: Mutex<Arc<Node>>,
    job: Mutex<Job>,
    scanning: AtomicBool,
    /// Our address, and when we last looked.
    address: Mutex<Option<(Instant, String)>>,
}

static APP: OnceLock<App> = OnceLock::new();
static STARTING: Mutex<()> = Mutex::new(());

static LANGUAGE: Mutex<Option<&Language>> = Mutex::new(None);

/// Put a message into the user's language.
pub fn explain(message: &str) -> String {
    match *LANGUAGE.lock().unwrap() {
        Some(language) => language.explain(message),
        None => message.to_owned(),
    }
}

fn help() -> Result<Value> {
    let mut pages: Value = serde_json::from_str(include_str!("help.json"))?;
    let translate = |part: &mut Value| {
        for key in ["title", "text"] {
            if let Some(text) = part[key].as_str() {
                part[key] = explain(text).into();
            }
        }
    };
    for page in pages.as_array_mut().into_iter().flatten() {
        translate(page);
        page["sections"].as_array_mut().into_iter().flatten().for_each(translate);
    }
    Ok(pages)
}

pub fn run(command: &str) -> Result<Value> {
    let command = serde_json::from_str(command).context("bad command")?;
    if let Command::Start { data, folder, device, kind, model } = command {
        let _one_at_a_time = STARTING.lock().unwrap();
        if APP.get().is_none() {
            let runtime = tokio::runtime::Builder::new_multi_thread().enable_all().build()?;
            let about = About { name: device, kind, model };
            let node = runtime.block_on(open(&data, &about))?;
            let (node, job) = (Mutex::new(node), Mutex::default());
            let _ = APP.set(App {
                runtime,
                data,
                folder,
                about,
                node,
                job,
                scanning: false.into(),
                address: Default::default(),
            });
            // A plain thread, because starting a job waits for the old one to end.
            std::thread::spawn(accept_known);
        }
        return Ok(Value::Null);
    }
    if let Command::Words { prefer } = command {
        let language = Language::choose(prefer.iter().map(String::as_str));
        *LANGUAGE.lock().unwrap() = Some(language);
        let all: Vec<_> = Language::all().map(|l| json!({ "code": l.code, "name": l.name })).collect();
        return Ok(json!({
            "code": language.code,
            "right_to_left": language.right_to_left(),
            "words": language.words(),
            "languages": all,
        }));
    }
    let app = APP.get().context("Hopdrop has not started")?;
    let node = app.node.lock().unwrap().clone();
    match command {
        Command::Start { .. } | Command::Words { .. } => unreachable!("handled above"),
        Command::Status => return Ok(app.status(&node)),
        Command::Receive { code } => {
            let ticket = if code.is_empty() { None } else { Some(Ticket::decode(&code)?) };
            app.begin(move |progress, _| async move {
                match ticket {
                    Some(ticket) => node.receive_ticket(ticket, &app.folder(&node), progress).await?,
                    None => node.receive_from_last(&app.folder(&node), progress).await?,
                };
                Ok(())
            });
        }
        Command::Answer { id, accept, picks } => {
            let accepted = match picks {
                Some(picks) if accept => node.accept_some(id, picks)?.map(|(a, s)| (a, Some(s))),
                _ => node.answer_invite(id, accept).map(|from| (from, None)),
            };
            match accepted {
                Some((from, selection)) => app.receive(node, from, selection),
                None => ensure!(!accept, "The sender is no longer waiting."),
            }
        }
        Command::AutoAccept { on } => node.store.set_auto_accept(on)?,
        Command::Folder { path } => {
            if let Some(path) = &path {
                ensure!(path.is_dir(), "{} is not a folder.", path.display());
            }
            node.store.set_folder(path)?;
        }
        Command::KeepHistory { on } => node.store.set_keeps_history(on)?,
        Command::History => return Ok(json!(node.store.history.list())),
        Command::ForgetHistory { id } => node.store.history.remove(id)?,
        Command::Moved { from, to } => {
            node.store.history.moved(&from, &to)?;
            let progress = app.job.lock().unwrap().progress.clone();
            progress.update(|p| {
                p.saved.iter_mut().filter(|s| **s == from).for_each(|s| *s = to.clone());
            });
        }
        Command::Send { target, targets, files, mut text, link } => {
            // Take over every descriptor first, so that an error leaks none.
            let mut inputs = files.into_iter().map(input).collect::<Result<Vec<_>>>()?;
            if !inputs.is_empty() && !text.is_empty() {
                inputs.push(app.as_file(&std::mem::take(&mut text))?);
            }
            let to = match (target.as_str(), targets.is_empty()) {
                (_, false) => To::Devices(targets),
                ("code", _) => To::Code,
                ("link", _) => To::Link(link.options(&node)),
                _ => To::Devices(vec![target]),
            };
            app.send(node, to, inputs, text);
        }
        Command::Inbox(link) => {
            let options = link.options(&node);
            app.begin(move |progress, (code, shared)| async move {
                let folder = app.folder(&node);
                let ip = node.local_ip()?;
                let link = WebLink::receive(ip, node, &folder, progress.clone(), options).await?;
                *code.lock().unwrap() = link.url.clone();
                *shared.lock().unwrap() = Some(link);
                progress.update(|p| p.state = State::Waiting);
                // Open until the user stops it, which drops the link.
                std::future::pending().await
            });
        }
        Command::Pin { pin } => node.give_pin(pin),
        Command::Set { key, value } => app.set(&node, &key, value)?,
        Command::Networks => return Ok(json!(networks())),
        Command::Help => return help(),
        Command::Restart => {
            drop(app.stop());
            app.restart()?;
        }
        Command::AnswerVisitor { id, accept } => {
            let link = app.job.lock().unwrap().link.clone();
            if let Some(link) = &*link.lock().unwrap() {
                link.answer_visitor(id, accept);
            }
        }
        Command::Find { address } => {
            let device = app.runtime.block_on(node.find_at(&address))?;
            return Ok(json!(device));
        }
        Command::Rescan => {
            if !app.scanning.swap(true, Ordering::SeqCst) {
                app.runtime.spawn(async move {
                    node.rescan().await;
                    app.scanning.store(false, Ordering::SeqCst);
                });
            }
        }
        Command::Favorite { id, on: true, name } => node.add_favorite(&id, name.as_deref())?,
        Command::Favorite { id, .. } => node.store.set_favorite(&id, None)?,
        Command::Cancel => {
            drop(app.stop());
        }
        Command::NetworkChanged => {
            *app.address.lock().unwrap() = None;
            app.runtime.spawn(async move { node.endpoint.network_change().await });
        }
        Command::LocalOnly { on } => {
            if node.store.local_only() != on {
                drop(app.stop());
                node.store.set_local_only(on)?;
                app.restart()?;
            }
        }
        Command::Forget { id } => {
            node.store.forget(&id)?;
        }
    }
    Ok(Value::Null)
}

/// Accept what may come without asking.
fn accept_known() {
    loop {
        std::thread::sleep(Duration::from_millis(200));
        let app = APP.get().expect("started before this thread");
        let node = app.node.lock().unwrap().clone();
        let Some(invite) = node.pending_invite().filter(|i| app.takes(&node, i)) else { continue };
        if let Some(from) = node.answer_invite(invite.id, true) {
            app.receive(node, from, None);
        }
    }
}

enum To {
    Devices(Vec<String>),
    Code,
    Link(LinkOptions),
}

/// As the user has set it up.
async fn open(data: &Path, about: &About) -> Result<Arc<Node>> {
    let (local_only, hidden) = {
        let store = Store::open(data)?;
        (store.local_only(), store.settings().hidden)
    };
    let network = if local_only { Network::LocalOnly } else { Network::Auto };
    Node::start(data, about.clone(), network, !hidden).await
}

#[cfg(unix)]
fn input(pick: Source) -> Result<Input> {
    use std::os::fd::{FromRawFd, OwnedFd};
    Ok(match pick.fd {
        // SAFETY: the app detached this descriptor and no longer uses it.
        Some(fd) if fd >= 0 => {
            let file = unsafe { OwnedFd::from_raw_fd(fd) }.into();
            Input::Open { path: pick.path, file }
        }
        Some(_) => anyhow::bail!("that file could not be opened"),
        None => Input::Path(pick.path.into()),
    })
}

#[cfg(not(unix))]
fn input(pick: Source) -> Result<Input> {
    ensure!(pick.fd.is_none(), "open files are not supported here");
    Ok(Input::Path(pick.path.into()))
}

/// Where a job puts its code and its link.
type Showing = (Arc<Mutex<String>>, Arc<Mutex<Option<WebLink>>>);

impl App {
    fn folder(&self, node: &Node) -> PathBuf {
        node.store.folder().unwrap_or_else(|| self.folder.clone())
    }

    /// Whether to accept without asking. Never interrupts a running transfer.
    fn takes(&self, node: &Node, invite: &InviteInfo) -> bool {
        let free = self.is_free();
        let known = || invite.peer_id.parse().is_ok_and(|id| node.store.is_known(id));
        free && (node.store.settings().accept_all || node.store.auto_accept() && known())
    }

    /// Change a setting. An empty text or null goes back to the default.
    fn set(&self, node: &Node, key: &str, value: Value) -> Result<()> {
        let text = || value.as_str().map(|t| t.trim().to_owned()).filter(|t| !t.is_empty());
        let on = || value.as_bool().context("this setting is on or off");
        let number = || value.as_u64();
        match key {
            "name" => node.store.change_settings(|s| s.name = text())?,
            "kind" => node.store.change_settings(|s| s.kind = text())?,
            "model" => node.store.change_settings(|s| s.model = text())?,
            "accept_all" => {
                let on = on()?;
                node.store.change_settings(|s| s.accept_all = on)?;
            }
            "pin" => {
                // An empty text asks for a new PIN; null turns it off.
                let pin = value.as_str().map(check_pin).transpose()?;
                node.store.change_settings(|s| s.pin = pin)?;
            }
            "hidden" => {
                let on = on()?;
                node.store.change_settings(|s| s.hidden = on)?;
            }
            "port" => {
                let port = number().map(u16::try_from).transpose().ok();
                let port = port.filter(|p| p.is_none_or(|p| p >= 1024 && !(53418..=53421).contains(&p)));
                let port = port.context("Use a port from 1024 to 65535, except 53418 to 53421.")?;
                node.store.change_settings(|s| s.port = port)?;
            }
            "network" => node.store.change_settings(|s| s.network = text())?,
            "search_ms" => {
                let time = number().map(|t| t.clamp(100, 10_000));
                node.store.change_settings(|s| s.search_ms = time)?;
            }
            _ => anyhow::bail!("there is no setting called {key}"),
        }
        *self.address.lock().unwrap() = None;
        match key {
            "hidden" | "port" => {
                drop(self.stop());
                self.restart()
            }
            // Others ask for our name again when we come back. Not worth a transfer.
            "name" | "kind" | "model" if self.is_free() => self.restart(),
            _ => Ok(()),
        }
    }

    fn is_free(&self) -> bool {
        let state = self.job.lock().unwrap().progress.get().state;
        matches!(state, State::Idle | State::Done | State::Failed)
    }

    /// Looking takes a moment, and the apps ask several times a second.
    fn address(&self, node: &Node) -> String {
        let mut known = self.address.lock().unwrap();
        if known.as_ref().is_none_or(|(when, _)| when.elapsed() > Duration::from_secs(5)) {
            let ip = node.local_ip().map(|ip| ip.to_string()).unwrap_or_default();
            *known = Some((Instant::now(), ip));
        }
        known.as_ref().map(|(_, ip)| ip.clone()).unwrap_or_default()
    }

    fn receive(&'static self, node: Arc<Node>, from: EndpointAddr, selection: Option<Selection>) {
        self.begin(move |progress, _| async move {
            let folder = self.folder(&node);
            node.receive_chosen(from, None, selection, &folder, progress).await?;
            Ok(())
        });
    }

    /// Text that goes along with files. It vanishes once it has been sent.
    fn as_file(&self, text: &str) -> Result<Input> {
        let path = self.data.join("message.tmp");
        std::fs::write(&path, text)?;
        let file = std::fs::File::open(&path)?;
        // Windows cannot delete an open file; there it is overwritten next time.
        let _ = std::fs::remove_file(&path);
        Ok(Input::Open { path: "Message.txt".into(), file })
    }

    fn stop(&self) -> std::sync::MutexGuard<'_, Job> {
        let mut job = self.job.lock().unwrap();
        if let Some(old) = job.task.take() {
            old.abort();
            // Wait for it to end, so that it lets go of its files.
            let _ = self.runtime.block_on(old);
        }
        *job = Job::default();
        job
    }

    /// Replace the current transfer with a new one.
    fn begin<F>(&'static self, work: impl FnOnce(Shared, Showing) -> F)
    where
        F: Future<Output = Result<()>> + Send + 'static,
    {
        let mut job = self.stop();
        let progress = job.progress.clone();
        progress.update(|p| p.state = State::Connecting);
        let work = work(progress.clone(), (job.code.clone(), job.link.clone()));
        job.task = Some(self.runtime.spawn(async move {
            if let Err(error) = work.await {
                progress.update(|p| {
                    p.state = State::Failed;
                    p.message = format!("{error:#}");
                });
            }
        }));
    }

    /// Reopen the network. The old node is closed first, because two nodes
    /// must not use one identity at the same time.
    fn restart(&self) -> Result<()> {
        let mut current = self.node.lock().unwrap();
        let old = current.clone();
        *current = self.runtime.block_on(async {
            let _ = tokio::time::timeout(Duration::from_secs(5), old.endpoint.close()).await;
            open(&self.data, &self.about).await
        })?;
        Ok(())
    }

    fn send(&'static self, node: Arc<Node>, to: To, inputs: Vec<Input>, text: String) {
        self.begin(move |progress, (code, shared)| async move {
            progress.update(|p| (p.state, p.sending) = (State::Preparing, true));
            let offered = if inputs.is_empty() {
                Offered::text(text)?
            } else {
                Offered::prepare(inputs).await?
            };
            match to {
                To::Devices(ids) if ids.len() == 1 => {
                    let device = node.find(&ids[0]).await?;
                    node.send_to(device, offered, progress).await
                }
                To::Devices(ids) => {
                    let mut devices = vec![];
                    for id in ids {
                        let name = node.device_name_of(&id).unwrap_or_default();
                        devices.push((name, node.find(&id).await?));
                    }
                    node.send_to_all(devices, offered, progress).await
                }
                To::Link(options) => {
                    let summary = offered.summary();
                    let link = WebLink::share(node.local_ip()?, offered, options).await?;
                    *code.lock().unwrap() = link.url.clone();
                    *shared.lock().unwrap() = Some(link);
                    progress.update(|p| (p.state, p.title) = (State::Waiting, summary.title));
                    // Shared until the user stops it, which drops the link.
                    std::future::pending().await
                }
                To::Code => {
                    let ticket = Ticket { addr: node.address().await, secret: new_secret() };
                    *code.lock().unwrap() = ticket.encode();
                    node.serve(offered, Audience::Paired(ticket.secret), progress).await
                }
            }
        });
    }

    fn status(&self, node: &Node) -> Value {
        let (progress, code, link) = {
            let job = self.job.lock().unwrap();
            let link = job.link.lock().unwrap();
            let link = link.as_ref().map(|l| {
                json!({
                    "pin": l.pin(),
                    "visitors": l.visitors(),
                    "secure": l.url.starts_with("https"),
                    // Null for a link that offers something.
                    "arrived": l.arrived(),
                    "incoming": l.incoming(),
                })
            });
            (job.progress.get(), job.code.lock().unwrap().clone(), link)
        };
        let nearby = node.nearby_devices();
        // Only devices that are around have told us what they are.
        let device = |id: String, name: String| {
            let seen = nearby.iter().find(|d| d.id == id);
            let kind = seen.map(|d| d.kind.as_str()).unwrap_or_default();
            let model = seen.map(|d| d.model.as_str()).unwrap_or_default();
            json!({ "id": id, "name": name, "kind": kind, "model": model })
        };
        let settings = node.store.settings();
        let favorites: Vec<_> = node
            .store
            .favorites()
            .into_iter()
            .map(|(id, favorite)| device(id, favorite.name))
            .collect();
        let paired: Vec<_> = node
            .store
            .peers()
            .into_iter()
            .map(|(id, peer)| device(id, peer.name))
            .collect();
        let mut progress = json!(progress);
        if let Some(message) = progress["message"].as_str() {
            progress["message"] = explain(message).into();
        }
        json!({
            "device": node.device_name(),
            "kind": node.kind(),
            "model": node.model(),
            "address": self.address(node),
            "port": node.endpoint.bound_sockets().iter().find(|a| a.is_ipv4()).map(|a| a.port()),
            "own_port": settings.port,
            "network": settings.network,
            "search_ms": settings.search_ms.unwrap_or(800),
            "accept_all": settings.accept_all,
            "pin": settings.pin,
            "hidden": settings.hidden,
            "pin_question": node.pin_question(),
            "local_only": node.store.local_only(),
            "progress": progress,
            "code": code,
            "link": link,
            "favorites": favorites,
            "scanning": self.scanning.load(Ordering::SeqCst),
            "invite": node.pending_invite().filter(|i| !self.takes(node, i)),
            "auto_accept": node.store.auto_accept(),
            "keep_history": node.store.keeps_history(),
            "history": node.store.history.revision(),
            "folder": self.folder(node),
            "own_folder": node.store.folder().is_some(),
            "nearby": nearby,
            "paired": paired,
        })
    }
}
