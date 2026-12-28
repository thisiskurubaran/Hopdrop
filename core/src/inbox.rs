//! What people send us through a web page. Files land in a hidden folder and
//! move into place together, once everything in their batch has arrived.

use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use anyhow::{Context, Result, ensure};
use serde::Serialize;
use tokio::task::block_in_place;

use crate::{
    Item, Listed, Node, Progress, Shared, clean_label, new_secret,
    source::{self, MAX_FILES, MAX_TEXT},
    stage::{move_all, plan_paths},
    system::ensure_room,
};

/// Batches that nobody continues are thrown away after this.
const ABANDONED_AFTER: Duration = Duration::from_secs(600);
const MAX_BATCHES: usize = 20;
const STAGE: &str = ".hopdrop-web-";

/// Something that arrived through the page.
#[derive(Debug, Clone, Serialize)]
pub struct Arrived {
    pub title: String,
    pub peer: String,
    pub text: Option<String>,
}

/// What is arriving right now, all visitors together.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Incoming {
    pub title: String,
    pub bytes: u64,
    pub size: u64,
}

struct Slot {
    path: PathBuf,
    size: u64,
    bytes: u64,
    busy: bool,
    done: bool,
}

struct Batch {
    dir: PathBuf,
    peer: String,
    title: String,
    slots: Vec<Slot>,
    last_active: Instant,
}

impl Drop for Batch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

pub(crate) struct Inbox {
    node: Arc<Node>,
    folder: PathBuf,
    /// Its `saved` lists everything that arrived, for apps that move files on.
    progress: Shared,
    batches: Mutex<HashMap<String, Batch>>,
    arrived: Mutex<Vec<Arrived>>,
}

/// One file that is being written. Frees its place if the visitor goes away.
pub(crate) struct Writing<'a> {
    inbox: &'a Inbox,
    batch: String,
    index: usize,
    pub path: PathBuf,
    pub size: u64,
}

impl Drop for Writing<'_> {
    fn drop(&mut self) {
        self.slot(|slot| {
            slot.busy = false;
            if !slot.done {
                slot.bytes = 0;
            }
        });
    }
}

impl Writing<'_> {
    fn slot(&self, change: impl FnOnce(&mut Slot)) {
        if let Some(batch) = self.inbox.batches.lock().unwrap().get_mut(&self.batch) {
            batch.last_active = Instant::now();
            change(&mut batch.slots[self.index]);
        }
    }

    pub fn wrote(&self, bytes: u64) {
        self.slot(|slot| slot.bytes = bytes);
    }

    /// The file is complete. The last one of a batch moves all into place.
    pub fn finish(self) -> Result<()> {
        self.slot(|slot| slot.done = true);
        let complete = {
            let mut batches = self.inbox.batches.lock().unwrap();
            let all = batches.get(&self.batch).is_some_and(|b| b.slots.iter().all(|s| s.done));
            if all { batches.remove(&self.batch) } else { None }
        };
        complete.map_or(Ok(()), |batch| self.inbox.publish(&batch))
    }
}

/// What a crash left behind. Another Hopdrop may be using newer ones.
fn remove_leftovers(folder: &Path) {
    let day = Duration::from_secs(24 * 60 * 60);
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        let old = entry.metadata().and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|e| e > day));
        if old && entry.file_name().to_string_lossy().starts_with(STAGE) {
            let _ = fs::remove_dir_all(entry.path());
        }
    }
}

impl Inbox {
    pub fn new(node: Arc<Node>, folder: &Path, progress: Shared) -> Self {
        let folder = folder.to_owned();
        remove_leftovers(&folder);
        Self { node, folder, progress, batches: Default::default(), arrived: Default::default() }
    }

    pub fn name(&self) -> String {
        self.node.device_name()
    }

    pub fn arrived(&self) -> Vec<Arrived> {
        self.arrived.lock().unwrap().clone()
    }

    pub fn incoming(&self) -> Option<Incoming> {
        let batches = self.batches.lock().unwrap();
        let active: Vec<_> = batches.values().filter(|b| b.slots.iter().any(|s| s.busy)).collect();
        let title = match active[..] {
            [] => return None,
            [one] => one.title.clone(),
            _ => format!("{} deliveries", active.len()),
        };
        let slots = || active.iter().flat_map(|b| &b.slots);
        Some(Incoming { title, bytes: slots().map(|s| s.bytes).sum(), size: slots().map(|s| s.size).sum() })
    }

    /// Announce files, and get a key to deliver them with.
    pub fn begin(&self, files: Vec<Listed>, peer: String) -> Result<String> {
        ensure!(!files.is_empty() && files.len() <= MAX_FILES, "that is not a possible number of files");
        ensure!(files.iter().try_fold(0u64, |sum, f| sum.checked_add(f.size)).is_some(), "impossible sizes");
        let items: Vec<_> =
            files.into_iter().map(|f| Item { path: f.path, size: f.size, hash: [0; 32] }).collect();
        let key = data_encoding::HEXLOWER.encode(&new_secret());
        let dir = self.folder.join(format!("{STAGE}{key}"));
        let paths = plan_paths(&items)?;
        let slots = paths.into_iter().zip(&items).map(|(path, item)| Slot {
            path: dir.join(path),
            size: item.size,
            bytes: 0,
            busy: false,
            done: false,
        });
        let batch = Batch {
            slots: slots.collect(),
            dir: dir.clone(),
            peer,
            title: clean_label(&source::title(&items, false)),
            last_active: Instant::now(),
        };
        let mut batches = self.batches.lock().unwrap();
        batches.retain(|_, b| b.slots.iter().any(|s| s.busy) || b.last_active.elapsed() < ABANDONED_AFTER);
        ensure!(batches.len() < MAX_BATCHES, "too many deliveries at once");
        // The others have announced files that are still to come.
        let slots = batches.values().flat_map(|b| &b.slots).chain(&batch.slots);
        ensure_room(&self.folder, slots.fold(0, |sum, s| sum.saturating_add(s.size.saturating_sub(s.bytes))))?;
        fs::create_dir_all(&dir).with_context(|| format!("cannot write to {}", self.folder.display()))?;
        batches.insert(key.clone(), batch);
        Ok(key)
    }

    /// Start writing one announced file. `None` if it is unknown, done or under way.
    pub fn write(&self, batch: &str, index: usize) -> Option<Writing<'_>> {
        let mut batches = self.batches.lock().unwrap();
        let found = batches.get_mut(batch)?;
        let slot = found.slots.get_mut(index).filter(|s| !s.busy && !s.done)?;
        slot.busy = true;
        Some(Writing { inbox: self, batch: batch.into(), index, path: slot.path.clone(), size: slot.size })
    }

    fn publish(&self, batch: &Batch) -> Result<()> {
        let saved = block_in_place(|| move_all(&batch.dir, &self.folder))?;
        let saved: Vec<_> = saved.iter().map(|p| p.display().to_string()).collect();
        self.add(Progress {
            peer: batch.peer.clone(),
            title: batch.title.clone(),
            files: batch.slots.len() as u64,
            size: batch.slots.iter().map(|s| s.size).sum(),
            saved: saved.clone(),
            ..Progress::default()
        });
        self.progress.update(|p| p.saved.extend(saved));
        Ok(())
    }

    pub fn take_text(&self, text: String, peer: String) -> Result<()> {
        ensure!(!text.trim().is_empty() && text.len() <= MAX_TEXT, "that text is empty or too long");
        self.add(Progress { peer, title: "Text".into(), text: Some(text), ..Progress::default() });
        Ok(())
    }

    fn add(&self, what: Progress) {
        let arrived = Arrived { title: what.title.clone(), peer: what.peer.clone(), text: what.text.clone() };
        if self.node.store.keeps_history() {
            // It has arrived, whether or not this works.
            let _ = self.node.store.history.add(what);
        }
        let mut all = self.arrived.lock().unwrap();
        all.insert(0, arrived);
        all.truncate(50);
    }
}
