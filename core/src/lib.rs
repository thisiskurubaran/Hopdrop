//! Transfer core shared by the command line and the Android app.
//!
//! Files always flow the same way: the receiver dials the sender and fetches,
//! which is what makes resuming simple. To start a transfer from the sending
//! side, the sender first invites the receiver, which then fetches as usual.
//!
//! Fetching, on one QUIC stream:
//!   receiver -> Request::Fetch  (one-time pairing secret, if any)
//!   sender   -> Reply           (names, sizes and BLAKE3 hashes, or a refusal)
//!   receiver -> Want            (which files, and where to resume each one)
//!   sender   -> raw bytes of each file in turn
//!   receiver -> Done            (whether every file matched its hash)

mod gate;
mod hello;
mod history;
mod inbox;
mod limits;
mod nearby;
mod networks;
mod node;
mod receive;
mod send;
mod source;
mod stage;
mod store;
mod system;
#[cfg(test)]
mod tests;
mod tls;
mod web;
mod words;

use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

use anyhow::{Context, Result, ensure};
use iroh::{
    endpoint::{Connection, RecvStream, SendStream},
};
use serde::{Deserialize, Serialize, de::DeserializeOwned};

pub use iroh::EndpointAddr;

pub use gate::{LinkOptions, Visitor, check_pin};
pub use history::{Entry, History};
pub use inbox::{Arrived, Incoming};
pub use nearby::NearbyDevice;
pub use networks::{NetworkCard, networks};
pub use node::{About, InviteInfo, Listed, Network, Node, PinQuestion};
pub use receive::{Pick, Received, Selection};
pub use send::{Audience, new_secret};
pub use source::{Input, Item, Offered};
pub use store::{Favorite, Peer, Settings, Store};
pub use web::WebLink;
pub use words::Language;

const ALPN: &[u8] = b"hopdrop/3";
const CHUNK: usize = 1024 * 1024;
/// How a sender closes the connection when the user stops it.
const STOPPED: u32 = 2;
const SMALL_FRAME: usize = 64 * 1024;
/// Room for the file names in an invitation.
const INVITE_FRAME: usize = 256 * 1024;
/// Room for the names and hashes of the largest folder we allow.
const LARGE_FRAME: usize = 32 * 1024 * 1024;
const QUICK_STEP: Duration = Duration::from_secs(20);
/// Hashing large partial files before resuming can take a while.
const SLOW_STEP: Duration = Duration::from_secs(600);

/// An error that retrying will not fix.
#[derive(Debug)]
pub struct Fatal(pub String);

impl std::fmt::Display for Fatal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for Fatal {}

pub(crate) fn fatal(message: impl Into<String>) -> anyhow::Error {
    Fatal(message.into()).into()
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    #[default]
    Idle,
    /// Reading files before sending.
    Preparing,
    /// Waiting for the other person to accept or scan.
    Waiting,
    Connecting,
    Transferring,
    Reconnecting,
    Done,
    Failed,
}

/// Snapshot that a user interface can poll.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Progress {
    pub state: State,
    pub sending: bool,
    pub peer: String,
    pub title: String,
    pub files: u64,
    pub size: u64,
    pub bytes: u64,
    /// Where the most recent connection picked up from.
    pub resumed_from: u64,
    /// "direct", "relay", or empty while unknown.
    pub route: String,
    pub message: String,
    pub saved: Vec<String>,
    /// Received text, if text was sent.
    pub text: Option<String>,
    /// Filled in when sending to several devices at once.
    pub recipients: Vec<Recipient>,
}

/// How sending to one of several devices is going.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Recipient {
    pub name: String,
    pub state: State,
    pub bytes: u64,
    pub message: String,
}

#[derive(Clone, Default)]
pub struct Shared(Arc<Mutex<Progress>>);

impl Shared {
    pub fn get(&self) -> Progress {
        self.0.lock().unwrap().clone()
    }
    pub fn update(&self, change: impl FnOnce(&mut Progress)) {
        change(&mut self.0.lock().unwrap())
    }
}

/// Contents of the pairing QR code.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Ticket {
    pub addr: EndpointAddr,
    pub secret: [u8; 16],
}

impl Ticket {
    /// Upper-case base32, because QR codes store that more compactly.
    pub fn encode(&self) -> String {
        let raw = postcard::to_allocvec(self).expect("ticket always serializes");
        format!("HOPDROP:{}", data_encoding::BASE32_NOPAD.encode(&raw))
    }

    pub fn decode(text: &str) -> Result<Self> {
        let text = text.trim().to_ascii_uppercase();
        let body = text.strip_prefix("HOPDROP:").context("this is not a Hopdrop code")?;
        let raw = data_encoding::BASE32_NOPAD
            .decode(body.as_bytes())
            .context("the Hopdrop code is damaged")?;
        postcard::from_bytes(&raw).context("the Hopdrop code is damaged")
    }
}

/// Short description shown before someone accepts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Summary {
    pub title: String,
    pub files: u64,
    pub size: u64,
    pub is_text: bool,
}

/// First message on every connection.
#[derive(Serialize, Deserialize)]
enum Request {
    Fetch { secret: Option<[u8; 16]>, device: String },
    Invite {
        device: String,
        addr: EndpointAddr,
        summary: Summary,
        files: Vec<Listed>,
        /// What the receiver asked for, if it did.
        pin: Option<String>,
    },
    Who,
}

#[derive(Serialize, Deserialize)]
enum Reply {
    Offer { device: String, items: Vec<Item>, text: Option<String>, pair: bool },
    Refused(String),
    /// The sender is starting up or has stopped; worth a few more tries.
    NothingYet,
}

#[derive(Serialize, Deserialize)]
struct InviteReply {
    accepted: bool,
    /// The receiver wants its PIN first. Ask again with one.
    needs_pin: bool,
    reason: String,
}

#[derive(Default, Serialize, Deserialize)]
struct Identity {
    device: String,
    /// Such as "phone". See `About`.
    kind: String,
    model: String,
    listening: bool,
}

#[derive(Serialize, Deserialize)]
struct Want {
    /// One for each offered file, or `None` for a file that is not wanted.
    offsets: Vec<Option<u64>>,
}

#[derive(Serialize, Deserialize)]
struct Done {
    ok: bool,
}

async fn write_frame<T: Serialize>(stream: &mut SendStream, value: &T) -> Result<()> {
    let body = postcard::to_allocvec(value)?;
    stream.write_all(&(body.len() as u32).to_be_bytes()).await?;
    stream.write_all(&body).await?;
    Ok(())
}

async fn read_frame<T: DeserializeOwned>(
    stream: &mut RecvStream,
    max: usize,
    limit: Duration,
) -> Result<T> {
    let read = async {
        let mut len = [0u8; 4];
        stream.read_exact(&mut len).await?;
        let len = u32::from_be_bytes(len) as usize;
        ensure!(len <= max, "the other device sent an oversized message");
        // Grow as data arrives, so a false length cannot reserve memory.
        let mut body = Vec::new();
        while body.len() < len {
            let chunk = stream.read_chunk(len - body.len()).await?;
            body.extend_from_slice(&chunk.context("the other device hung up")?);
        }
        Ok(postcard::from_bytes(&body)?)
    };
    tokio::time::timeout(limit, read).await.context("the other device stopped responding")?
}

fn route(connection: &Connection) -> String {
    for path in connection.paths().iter() {
        if path.is_selected() {
            return if path.is_relay() { "relay" } else { "direct" }.into();
        }
    }
    String::new()
}

/// Whether a character shows nothing itself, but can disturb the screen or make a
/// name look like another one: "photo<U+202E>gpj.exe" reads as "photoexe.jpg".
/// Joiners stay, because several scripts and emoji need them.
fn is_hidden(c: char) -> bool {
    c.is_control()
        || matches!(c, '\u{ad}' | '\u{61c}' | '\u{180e}' | '\u{200b}' | '\u{200e}' | '\u{200f}'
            | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}' | '\u{fff9}'..='\u{fffb}')
}

/// Names come from the other device. Keeps the end of long ones, because that says
/// what kind of file it is, and does not let spaces push it out of sight.
fn shorten(name: &str, most: usize) -> String {
    let name: String = name.chars().filter(|c| !is_hidden(*c)).collect();
    let name: Vec<char> = name.split_whitespace().collect::<Vec<_>>().join(" ").chars().collect();
    if name.len() <= most {
        return name.into_iter().collect();
    }
    let (start, end) = (&name[..most - 25], &name[name.len() - 24..]);
    start.iter().chain(&['…']).chain(end).collect()
}

fn clean_label(name: &str) -> String {
    let name = shorten(name, 80);
    if name.is_empty() { "Unnamed device".into() } else { name }
}
