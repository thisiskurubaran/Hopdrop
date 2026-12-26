//! Who may use a web link: an optional PIN, and optional approval by the sender.

use std::{
    collections::HashMap,
    net::IpAddr,
    sync::Mutex,
};

use anyhow::{Result, ensure};
use axum::http::{HeaderMap, header};
use serde::Serialize;

use crate::{clean_label, new_secret};

const WRONG_PINS: u32 = 5;
const MAX_SESSIONS: usize = 200;

#[derive(Debug, Clone, Default)]
pub struct LinkOptions {
    /// Visitors must type this. If it is empty, we choose one.
    pub pin: Option<String>,
    /// The user approves each visitor.
    pub ask: bool,
    /// Encrypt with a certificate of our own. Browsers warn about those.
    pub https: bool,
    /// Otherwise the system chooses.
    pub port: Option<u16>,
}

/// Six digits.
pub fn new_pin() -> String {
    format!("{:06}", u128::from_le_bytes(new_secret()) % 1_000_000)
}

/// What the user typed as a PIN, or a new one if that is empty.
pub fn check_pin(typed: &str) -> Result<String> {
    let typed = typed.trim();
    if typed.is_empty() {
        return Ok(new_pin());
    }
    ensure!((4..=32).contains(&typed.chars().count()), "A PIN needs 4 to 32 characters.");
    Ok(typed.to_owned())
}

/// Someone waiting for the sender's approval.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Visitor {
    pub id: u64,
    pub name: String,
}

#[derive(Clone, Copy, PartialEq)]
enum Standing {
    Waiting,
    Allowed,
    Denied,
}

struct Session {
    visitor: Visitor,
    standing: Standing,
}

/// What to show a visitor.
#[derive(Debug, PartialEq)]
pub(crate) enum Entry {
    Allowed,
    NeedsPin,
    WrongPin,
    /// Too many wrong PINs, or too many visitors.
    Blocked,
    /// With a cookie to set, if this visit started a session.
    Waiting(Option<String>),
    Denied,
    /// The PIN was right. Set this cookie and load the page again.
    Welcome(String),
}

pub(crate) struct Gate {
    pub pin: Option<String>,
    ask: bool,
    sessions: Mutex<HashMap<String, Session>>,
    wrong: Mutex<HashMap<IpAddr, u32>>,
}

impl Gate {
    pub fn new(options: &LinkOptions) -> Result<Self> {
        let pin = options.pin.as_deref().map(check_pin).transpose()?;
        Ok(Self { pin, ask: options.ask, sessions: Default::default(), wrong: Default::default() })
    }

    pub fn enter(&self, headers: &HeaderMap, from: IpAddr) -> Entry {
        if self.pin.is_none() && !self.ask {
            return Entry::Allowed;
        }
        let sessions = self.sessions.lock().unwrap();
        match cookie(headers).and_then(|key| sessions.get(key)).map(|s| s.standing) {
            Some(Standing::Allowed) => Entry::Allowed,
            Some(Standing::Waiting) => Entry::Waiting(None),
            Some(Standing::Denied) => Entry::Denied,
            None if self.pin.is_some() => Entry::NeedsPin,
            None => {
                drop(sessions);
                self.admit(headers, from).map_or(Entry::Blocked, |key| Entry::Waiting(Some(key)))
            }
        }
    }

    pub fn try_pin(&self, given: &str, headers: &HeaderMap, from: IpAddr) -> Entry {
        let Some(pin) = &self.pin else { return Entry::Allowed };
        {
            let mut wrong = self.wrong.lock().unwrap();
            let count = wrong.entry(from).or_default();
            if *count >= WRONG_PINS {
                return Entry::Blocked;
            }
            // blake3's Hash comparison is constant time.
            if blake3::hash(given.trim().as_bytes()) != blake3::hash(pin.as_bytes()) {
                *count += 1;
                return Entry::WrongPin;
            }
            *count = 0;
        }
        self.admit(headers, from).map_or(Entry::Blocked, Entry::Welcome)
    }

    /// Start a session and return its key.
    fn admit(&self, headers: &HeaderMap, from: IpAddr) -> Option<String> {
        let mut sessions = self.sessions.lock().unwrap();
        if sessions.len() >= MAX_SESSIONS {
            return None;
        }
        let key = data_encoding::HEXLOWER.encode(&new_secret());
        let visitor = Visitor { id: sessions.len() as u64 + 1, name: describe(headers, from) };
        let standing = if self.ask { Standing::Waiting } else { Standing::Allowed };
        sessions.insert(key.clone(), Session { visitor, standing });
        Some(key)
    }

    pub fn waiting(&self) -> Vec<Visitor> {
        let sessions = self.sessions.lock().unwrap();
        let waiting = sessions.values().filter(|s| s.standing == Standing::Waiting);
        let mut waiting: Vec<_> = waiting.map(|s| s.visitor.clone()).collect();
        waiting.sort_by_key(|v| v.id);
        waiting
    }

    pub fn answer(&self, id: u64, allow: bool) {
        for session in self.sessions.lock().unwrap().values_mut() {
            if session.visitor.id == id && session.standing == Standing::Waiting {
                session.standing = if allow { Standing::Allowed } else { Standing::Denied };
            }
        }
    }
}

fn cookie(headers: &HeaderMap) -> Option<&str> {
    let all = headers.get(header::COOKIE)?.to_str().ok()?;
    all.split(';').find_map(|one| one.trim().strip_prefix("hopdrop="))
}

/// Such as "iPhone (192.168.1.20)". Browsers can claim anything, so the
/// address is always included.
pub(crate) fn describe(headers: &HeaderMap, from: IpAddr) -> String {
    let agent = headers.get(header::USER_AGENT).and_then(|a| a.to_str().ok()).unwrap_or_default();
    let kinds = ["iPhone", "iPad", "Android", "Windows", "Macintosh", "CrOS", "Linux"];
    let kind = match kinds.into_iter().find(|kind| agent.contains(kind)) {
        Some("Macintosh") => "Mac",
        Some("CrOS") => "Chromebook",
        Some(kind) => kind,
        None => "A browser",
    };
    clean_label(&format!("{kind} ({from})"))
}
