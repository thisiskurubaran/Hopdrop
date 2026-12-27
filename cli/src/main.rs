use std::{
    io::{IsTerminal, Write},
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, Instant},
};

use anyhow::{Context, Result, anyhow};
use clap::{Parser, Subcommand};
use hopdrop_core::{
    About, Audience, Input, InviteInfo, LinkOptions, Network, Node, Offered, Pick, Progress, Received, Shared, State, Store,
    Ticket, WebLink, new_secret, check_pin,
};

#[derive(Parser)]
#[command(name = "hopdrop", version = "0.1", about = "Send large files between your devices")]
struct Cli {
    /// Never connect directly; go through a relay (for testing)
    #[arg(long, global = true, conflicts_with = "local_only")]
    relay_only: bool,
    /// Stay on the local network and contact no outside server
    #[arg(long, global = true)]
    local_only: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Send files and folders. Without --to, shows a QR code for pairing
    Send {
        #[arg(required = true)]
        paths: Vec<PathBuf>,
        /// Name, ID or IP address of a device. Repeat it to send to several
        #[arg(long)]
        to: Vec<String>,
    },
    /// Send some text
    Text {
        text: String,
        #[arg(long)]
        to: Vec<String>,
    },
    /// Wait for others to send something, or fetch with a code
    Receive {
        code: Option<String>,
        /// Folder to save into
        #[arg(long, default_value = ".")]
        to: PathBuf,
        /// Fetch from the last paired device instead of waiting
        #[arg(long, conflicts_with = "code")]
        last: bool,
        /// Accept from paired devices without asking
        #[arg(long)]
        yes: bool,
        /// Devices you don't know must give this PIN, of 4 to 32 characters
        #[arg(long)]
        pin: Option<String>,
    },
    /// Share through a web page, for devices without Hopdrop on this network
    Link {
        #[arg(required = true)]
        paths: Vec<PathBuf>,
        /// Require a PIN
        #[arg(long)]
        pin: bool,
        /// Encrypt. Browsers warn first, because nobody vouches for the certificate
        #[arg(long)]
        https: bool,
    },
    /// Let any browser on this network send files to this computer
    Inbox {
        /// Folder to save into
        #[arg(long, default_value = ".")]
        to: PathBuf,
        /// Require a PIN
        #[arg(long)]
        pin: bool,
        /// Encrypt. Browsers warn first, because nobody vouches for the certificate
        #[arg(long)]
        https: bool,
    },
    /// List nearby devices that are ready to receive
    Nearby,
    /// List what was received
    History {
        /// Forget all of it. Files stay where they are
        #[arg(long)]
        clear: bool,
    },
    /// List paired devices
    Devices,
    /// Remove a paired device by its ID
    Forget { id: String },
}

fn data_dir() -> Result<PathBuf> {
    if let Some(dir) = std::env::var_os("HOPDROP_HOME") {
        return Ok(dir.into());
    }
    if let Some(dir) = std::env::var_os("APPDATA").filter(|_| cfg!(windows)) {
        return Ok(PathBuf::from(dir).join("hopdrop"));
    }
    let home = std::env::home_dir().context("cannot find your home folder")?;
    let data = if cfg!(target_os = "macos") { "Library/Application Support" } else { ".local/share" };
    Ok(home.join(data).join("hopdrop"))
}

fn device_name() -> String {
    if let Ok(name) = std::env::var("HOPDROP_NAME") {
        return name;
    }
    let (program, args): (&str, &[&str]) = if cfg!(target_os = "macos") {
        ("scutil", &["--get", "ComputerName"])
    } else {
        ("hostname", &[])
    };
    std::process::Command::new(program)
        .args(args)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
        .unwrap_or_else(|| "Computer".into())
}

fn about() -> About {
    let system = match std::env::consts::OS {
        "macos" => "macOS",
        "windows" => "Windows",
        "linux" => "Linux",
        other => other,
    };
    About { name: device_name(), kind: "terminal".into(), model: system.into() }
}

fn show_link(link: &WebLink) -> Result<()> {
    print_qr(&link.url)?;
    println!("\n{}\n", link.url);
    if let Some(pin) = link.pin() {
        println!("PIN: {pin}\n");
    }
    println!("Works in any browser on this network, for anyone with the link.");
    if link.url.starts_with("https") {
        println!("Browsers warn first, because nobody vouches for this certificate.");
    } else {
        println!("It is not encrypted, so use it only on networks you trust.");
    }
    println!("Press Ctrl-C to stop.");
    Ok(())
}

async fn prepare(paths: Vec<PathBuf>) -> Result<Offered> {
    println!("Reading files...");
    let offered = Offered::prepare(paths.into_iter().map(Input::Path).collect()).await?;
    let summary = offered.summary();
    println!("{} ({}, {})", summary.title, count(summary.files), size(summary.size));
    Ok(offered)
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let network = match (cli.relay_only, cli.local_only) {
        (true, _) => Network::RelayOnly,
        (_, true) => Network::LocalOnly,
        _ => Network::Auto,
    };
    let dir = data_dir()?;
    let start = async |listening| Node::start(&dir, about(), network, listening).await;

    match cli.command {
        Command::Send { paths, to } => {
            let offered = prepare(paths).await?;
            send(start(false).await?, offered, to).await?;
        }
        Command::Text { text, to } => {
            let offered = Offered::text(text)?;
            send(start(false).await?, offered, to).await?;
        }
        Command::Receive { code, to, last, yes, pin } => {
            let ticket = code.as_deref().map(Ticket::decode).transpose()?;
            let node = start(ticket.is_none() && !last).await?;
            let pin = pin.as_deref().map(check_pin).transpose()?;
            node.store.change_settings(|s| s.pin = pin)?;
            let result = match (ticket, last) {
                (Some(ticket), _) => {
                    with_progress(|p| node.receive_ticket(ticket, &to, p)).await.map(report)
                }
                (None, true) => with_progress(|p| node.receive_from_last(&to, p)).await.map(report),
                (None, false) => listen(&node, &to, yes).await,
            };
            // Closing tells the other device at once, instead of after a timeout.
            node.endpoint.close().await;
            result?;
        }
        Command::Link { paths, pin, https } => {
            let node = start(false).await?;
            let pin = pin.then(String::new);
            let options = LinkOptions { pin, https, ..LinkOptions::default() };
            let link = WebLink::share(node.local_ip()?, prepare(paths).await?, options).await?;
            show_link(&link)?;
            tokio::signal::ctrl_c().await?;
        }
        Command::Inbox { to, pin, https } => {
            let node = start(false).await?;
            let pin = pin.then(String::new);
            let options = LinkOptions { pin, https, ..LinkOptions::default() };
            let (ip, progress) = (node.local_ip()?, Shared::default());
            let link = WebLink::receive(ip, node, &to, progress.clone(), options).await?;
            show_link(&link)?;
            let (mut files, mut texts) = (0, 0);
            loop {
                tokio::select! {
                    _ = tokio::signal::ctrl_c() => break,
                    _ = tokio::time::sleep(Duration::from_millis(300)) => {}
                }
                let saved = progress.get().saved;
                saved[files..].iter().for_each(|path| println!("Saved: {}", printable(path)));
                files = saved.len();
                let arrived = link.arrived().unwrap_or_default();
                let all: Vec<_> = arrived.iter().rev().filter_map(|a| a.text.as_ref()).collect();
                all.iter().skip(texts).for_each(|text| println!("Text received:\n{}", printable(text)));
                texts = all.len();
            }
        }
        Command::Nearby => {
            let node = start(false).await?;
            println!("Looking for 5 seconds...");
            tokio::join!(tokio::time::sleep(Duration::from_secs(5)), node.rescan());
            let devices = node.nearby_devices();
            if devices.is_empty() {
                println!("None found. The other device must be open and receiving.");
            }
            for device in devices {
                println!("{}  {}  {}", device.name, printable(&device.model), device.id);
            }
            node.endpoint.close().await;
        }
        Command::History { clear } => {
            let history = Store::open(&dir)?.history;
            if clear {
                history.remove(None)?;
            }
            for entry in history.list() {
                println!("{} from {} ({})", printable(&entry.title), entry.peer, size(entry.size));
                entry.saved.iter().for_each(|path| println!("  {path}"));
                entry.text.iter().for_each(|text| println!("  {}", printable(text)));
            }
        }
        Command::Devices => {
            let peers = Store::open(&dir)?.peers();
            if peers.is_empty() {
                println!("No paired devices.");
            }
            for (id, peer) in peers {
                println!("{}  {id}", peer.name);
            }
        }
        Command::Forget { id } => {
            let removed = Store::open(&dir)?.forget(&id)?;
            println!("{}", if removed { "Removed." } else { "No paired device has that ID." });
        }
    }
    Ok(())
}

async fn send(node: Arc<Node>, offered: Offered, to: Vec<String>) -> Result<()> {
    let result = offer(&node, offered, to).await;
    node.endpoint.close().await;
    result
}

async fn offer(node: &Arc<Node>, offered: Offered, to: Vec<String>) -> Result<()> {
    if !to.is_empty() {
        let mut targets = vec![];
        for name in &to {
            let mut target = node.find(name).await;
            // Nearby devices take a moment to show up.
            for _ in 0..40 {
                if target.is_ok() {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(250)).await;
                target = node.find_device(name);
            }
            targets.push((name.clone(), target?));
        }
        // The invitation carries our address, so wait until we know it.
        node.address().await;
        println!("Asking {} to accept...", to.join(", "));
        let progress = Shared::default();
        let watched = progress.clone();
        let asked = node.clone();
        let questions = tokio::spawn(async move { answer_pins(&asked).await });
        let sent = with_progress(async |p| {
            if targets.len() == 1 {
                return node.send_to(targets.remove(0).1, offered, p).await;
            }
            let result = node.send_to_all(targets, offered, p.clone()).await;
            watched.update(|w| w.message = p.get().message);
            result
        })
        .await;
        questions.abort();
        sent?;
        let failed = progress.get().message;
        if !failed.is_empty() {
            println!("Not everyone got it:\n{failed}");
        }
    } else {
        let secret = new_secret();
        let serving = {
            let node = node.clone();
            // Offer first: a paired device may already be trying to resume.
            async move |p| {
                let show = async {
                    let code = Ticket { addr: node.address().await, secret }.encode();
                    println!("New device: scan this code in Hopdrop. It works once.\n");
                    print_qr(&code)?;
                    println!("\n{code}\n");
                    println!("Paired device: choose Receive from last. Ctrl-C stops.\n");
                    anyhow::Ok(())
                };
                let serve = node.serve(offered, Audience::Paired(secret), p);
                tokio::pin!(serve);
                tokio::select! {
                    result = &mut serve => return result,
                    shown = show => shown?,
                }
                serve.await
            }
        };
        with_progress(serving).await?;
    }
    println!("Delivered and verified.");
    Ok(())
}

/// Ask for the PIN of a device that wants one.
async fn answer_pins(node: &Node) {
    loop {
        tokio::time::sleep(Duration::from_millis(200)).await;
        let Some(question) = node.pin_question() else { continue };
        if !std::io::stdin().is_terminal() {
            node.give_pin(None);
            continue;
        }
        let again = if question.wrong { "That was wrong. " } else { "" };
        print!("{again}PIN of {}: ", printable(&question.peer));
        let _ = std::io::stdout().flush();
        let line = tokio::task::spawn_blocking(|| {
            let mut line = String::new();
            std::io::stdin().read_line(&mut line).map(|_| line)
        });
        let pin = line.await.ok().and_then(Result::ok).map(|l| l.trim().to_owned());
        node.give_pin(pin.filter(|p| !p.is_empty()));
    }
}

async fn listen(node: &Arc<Node>, folder: &Path, yes: bool) -> Result<()> {
    println!("Ready to receive as \"{}\". Ctrl-C stops.", node.device_name());
    loop {
        let wait = async {
            loop {
                if let Some(invite) = node.pending_invite() {
                    return invite;
                }
                tokio::time::sleep(Duration::from_millis(200)).await;
            }
        };
        let invite = tokio::select! {
            invite = wait => invite,
            _ = tokio::signal::ctrl_c() => return Ok(()),
        };
        let answer = if yes && invite.paired { Answer::All } else { ask(&invite).await? };
        let accepted = match answer {
            Answer::No => {
                node.answer_invite(invite.id, false);
                println!("Declined.");
                continue;
            }
            Answer::All => node.answer_invite(invite.id, true).map(|from| (from, None)),
            Answer::Some(picks) => node.accept_some(invite.id, picks)?.map(|(f, s)| (f, Some(s))),
        };
        let Some((from, selection)) = accepted else {
            println!("The sender is no longer waiting.");
            continue;
        };
        match with_progress(|p| node.receive_chosen(from, None, selection, folder, p)).await {
            Ok(received) => report(received),
            Err(error) => println!("Not received: {error:#}"),
        }
    }
}

enum Answer {
    All,
    Some(Vec<Pick>),
    No,
}

impl Answer {
    /// "y", or the numbers of the wanted files. Anything unclear is a no.
    fn parse(line: &str, files: usize) -> Self {
        let line = line.trim().to_lowercase();
        if matches!(line.as_str(), "y" | "yes") {
            return Self::All;
        }
        let numbers = line.split([',', ' ']).filter(|n| !n.is_empty());
        let picks = numbers.map(|n| {
            let index = n.parse::<usize>().ok()?.checked_sub(1).filter(|i| *i < files)?;
            Some(Pick { index, name: None })
        });
        match picks.collect::<Option<Vec<_>>>() {
            Some(picks) if !picks.is_empty() => Self::Some(picks),
            _ => Self::No,
        }
    }
}

/// Control characters from another device could take over the terminal.
fn printable(text: &str) -> String {
    text.chars().filter(|c| !c.is_control() || matches!(c, '\n' | '\t')).collect()
}

async fn ask(invite: &InviteInfo) -> Result<Answer> {
    if !std::io::stdin().is_terminal() {
        println!("Declined {}: not running in a terminal, so nobody can accept.", invite.peer);
        return Ok(Answer::No);
    }
    let s = &invite.summary;
    let known = if invite.paired { "paired" } else { "NOT paired" };
    let what = if s.is_text {
        "some text".into()
    } else {
        format!("{} ({}, {})", s.title, count(s.files), size(s.size))
    };
    let choose = (2..=50).contains(&invite.files.len());
    if choose {
        for (index, file) in invite.files.iter().enumerate() {
            println!("{:3}. {} ({})", index + 1, printable(&file.path), size(file.size));
        }
    }
    let hint = if choose { " Or type the numbers you want." } else { "" };
    print!("{} ({known}) wants to send {what}.{hint} Accept? [y/N] ", invite.peer);
    std::io::stdout().flush()?;
    let answer = tokio::task::spawn_blocking(|| {
        let mut line = String::new();
        std::io::stdin().read_line(&mut line).map(|_| line)
    });
    let answer = tokio::select! {
        answer = answer => answer??,
        // The blocked read would keep the process alive, so leave directly.
        _ = tokio::signal::ctrl_c() => std::process::exit(130),
    };
    Ok(Answer::parse(&answer, if choose { invite.files.len() } else { 0 }))
}

fn report(received: Received) {
    match received {
        Received::Files(files) => {
            for file in files {
                println!("Saved and verified: {}", file.display());
            }
        }
        Received::Text(text) => println!("Text received:\n{}", printable(&text)),
    }
}

/// Run a transfer while printing its progress, until it ends or Ctrl-C.
async fn with_progress<T, F>(work: impl FnOnce(Shared) -> F) -> Result<T>
where
    F: Future<Output = Result<T>>,
{
    let progress = Shared::default();
    let printer = tokio::spawn(show(progress.clone()));
    let result = tokio::select! {
        result = work(progress.clone()) => result,
        _ = tokio::signal::ctrl_c() => Err(anyhow!("stopped; send or receive again to resume")),
    };
    printer.abort();
    if std::io::stdout().is_terminal() {
        print!("\r\x1b[2K");
    }
    let Progress { bytes, resumed_from, .. } = progress.get();
    match result {
        Ok(value) => {
            if resumed_from > 0 {
                println!("Resumed at {} of {}.", size(resumed_from), size(bytes));
            }
            Ok(value)
        }
        Err(error) => Err(error),
    }
}

/// Print black on white, whatever the terminal theme, so cameras can read it.
fn print_qr(text: &str) -> Result<()> {
    let code = qrcode::QrCode::with_error_correction_level(text, qrcode::EcLevel::L)
        .map_err(|e| anyhow!("cannot draw the QR code: {e:?}"))?;
    let image = code.render::<qrcode::render::unicode::Dense1x2>().build();
    for line in image.lines() {
        println!("\x1b[38;5;16;48;5;231m{line}\x1b[0m");
    }
    Ok(())
}

fn count(files: u64) -> String {
    if files == 1 { "1 file".into() } else { format!("{files} files") }
}

fn size(bytes: u64) -> String {
    match bytes as f64 {
        b if b >= 1e9 => format!("{:.2} GB", b / 1e9),
        b if b >= 1e6 => format!("{:.1} MB", b / 1e6),
        b => format!("{:.0} kB", b / 1e3),
    }
}

async fn show(progress: Shared) {
    let live = std::io::stdout().is_terminal();
    let (mut last_bytes, mut last_time, mut last_line) = (0, Instant::now(), String::new());
    loop {
        tokio::time::sleep(Duration::from_millis(500)).await;
        let p = progress.get();
        let speed = p.bytes.saturating_sub(last_bytes) as f64 / last_time.elapsed().as_secs_f64();
        (last_bytes, last_time) = (p.bytes, Instant::now());
        let line = match p.state {
            State::Transferring => {
                let percent = (p.bytes * 100).checked_div(p.size).unwrap_or(100);
                let resumed = match p.resumed_from {
                    0 => String::new(),
                    from => format!(", resumed at {}", size(from)),
                };
                let route = if p.route.is_empty() { "connecting" } else { &p.route };
                format!(
                    "{percent}% of {} with {}, {}/s, {route}{resumed}",
                    size(p.size),
                    p.peer,
                    size(speed as u64)
                )
            }
            State::Connecting => "Connecting...".into(),
            State::Reconnecting => format!("Connection lost, waiting to resume ({})", p.message),
            _ => continue,
        };
        if line == last_line {
            continue;
        }
        if live {
            print!("\r\x1b[2K{line}");
        } else {
            println!("{line}");
        }
        let _ = std::io::stdout().flush();
        last_line = line;
    }
}
