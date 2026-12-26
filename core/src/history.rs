//! What was received, newest first, kept in its own file.

use std::{fs, path::PathBuf, sync::Mutex, time::SystemTime};

use anyhow::Result;
use serde::{Deserialize, Serialize};

use crate::{Progress, store::write_private};

const MAX_ENTRIES: usize = 100;
/// Longer texts are listed, but not kept.
const MAX_KEPT_TEXT: usize = 64 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entry {
    pub id: u64,
    /// Seconds since 1970.
    pub time: u64,
    pub peer: String,
    pub title: String,
    pub files: u64,
    pub size: u64,
    /// Where the files and folders went.
    pub saved: Vec<String>,
    pub text: Option<String>,
}

#[derive(Default)]
struct State {
    entries: Vec<Entry>,
    /// Grows with every change, so that apps know when to look again.
    revision: u64,
}

pub struct History {
    path: PathBuf,
    state: Mutex<State>,
}

impl History {
    pub(crate) fn open(path: PathBuf) -> Self {
        // A damaged history is not worth refusing to start for.
        let entries = fs::read(&path).ok().and_then(|raw| serde_json::from_slice(&raw).ok());
        let state = State { entries: entries.unwrap_or_default(), revision: 1 };
        Self { path, state: Mutex::new(state) }
    }

    pub fn list(&self) -> Vec<Entry> {
        self.state.lock().unwrap().entries.clone()
    }

    pub fn revision(&self) -> u64 {
        self.state.lock().unwrap().revision
    }

    pub(crate) fn add(&self, progress: Progress) -> Result<()> {
        let time = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH)?.as_secs();
        self.change(|entries| {
            let id = entries.first().map_or(1, |e| e.id + 1);
            let Progress { peer, title, files, size, saved, text, .. } = progress;
            let text = text.filter(|t| t.len() <= MAX_KEPT_TEXT);
            entries.insert(0, Entry { id, time, peer, title, files, size, saved, text });
            entries.truncate(MAX_ENTRIES);
        })
    }

    /// Forget one entry, or all of them. Files stay where they are.
    pub fn remove(&self, id: Option<u64>) -> Result<()> {
        self.change(|entries| entries.retain(|e| id.is_some_and(|id| e.id != id)))
    }

    /// An app moved a received file somewhere else.
    pub fn moved(&self, from: &str, to: &str) -> Result<()> {
        self.change(|entries| {
            let all = entries.iter_mut().flat_map(|e| &mut e.saved);
            all.filter(|saved| *saved == from).for_each(|saved| *saved = to.to_owned());
        })
    }

    fn change(&self, change: impl FnOnce(&mut Vec<Entry>)) -> Result<()> {
        let mut state = self.state.lock().unwrap();
        change(&mut state.entries);
        state.revision += 1;
        write_private(&self.path, &serde_json::to_vec(&state.entries)?)
    }
}
