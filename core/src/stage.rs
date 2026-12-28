//! Unfinished downloads. Everything lands in a hidden folder named after the
//! content, and moves into place only once every file has been verified.

use std::{
    collections::HashSet,
    fs::{self, File, OpenOptions},
    io::{ErrorKind, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
};

use anyhow::{Result, ensure};

use crate::{CHUNK, fatal, is_hidden, source::Item, system::{ensure_room, mark_received}};

struct Slot {
    path: PathBuf,
    size: u64,
    hash: [u8; 32],
    length: u64,
    hasher: blake3::Hasher,
    file: Option<File>,
}

pub(crate) struct Stage {
    pub id: blake3::Hash,
    folder: PathBuf,
    dir: PathBuf,
    slots: Vec<Slot>,
    /// Held so that two receivers cannot write the same partial files.
    _lock: File,
}

pub(crate) fn id(items: &[Item]) -> blake3::Hash {
    blake3::hash(&postcard::to_allocvec(items).expect("items always serialize"))
}

impl Stage {
    pub fn open(folder: &Path, items: &[Item]) -> Result<Self> {
        let id = id(items);
        let dir = folder.join(format!(".hopdrop-{}", &id.to_hex()[..32]));
        let files = dir.join("files");
        let cannot = |e: std::io::Error| fatal(format!("cannot write to {}: {e}", folder.display()));
        fs::create_dir_all(&files).map_err(cannot)?;
        let lock = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .open(dir.join("lock"))
            .map_err(cannot)?;
        match lock.try_lock() {
            Ok(()) => {}
            Err(fs::TryLockError::WouldBlock) => {
                return Err(fatal("these files are already being received"));
            }
            // Some file systems have no locks. The final hash check still protects us.
            Err(fs::TryLockError::Error(_)) => {}
        }
        let slots = plan_paths(items)?
            .into_iter()
            .zip(items)
            .map(|(path, item)| Slot::open(files.join(path), item))
            .collect::<Result<_>>()?;
        let stage = Self { id, folder: folder.to_owned(), dir, slots, _lock: lock };
        let missing = (0..items.len()).fold(0u64, |sum, index| sum.saturating_add(stage.remaining(index)));
        if let Err(error) = ensure_room(folder, missing) {
            if stage.received() == 0 {
                let _ = fs::remove_dir_all(&stage.dir);
            }
            return Err(error);
        }
        Ok(stage)
    }

    pub fn offsets(&self) -> Vec<u64> {
        self.slots.iter().map(|s| s.length).collect()
    }

    pub fn received(&self) -> u64 {
        self.slots.iter().map(|s| s.length).sum()
    }

    pub fn remaining(&self, index: usize) -> u64 {
        self.slots[index].size - self.slots[index].length
    }

    pub fn append(&mut self, index: usize, bytes: &[u8]) -> std::io::Result<()> {
        self.slots[index].append(bytes)
    }

    /// Check a complete file. A damaged one is emptied so it is fetched again.
    pub fn finish(&mut self, index: usize) -> Result<bool> {
        let slot = &mut self.slots[index];
        let ok = slot.hasher.finalize() == blake3::Hash::from_bytes(slot.hash);
        if !ok {
            slot.reset()?;
        } else if slot.size > CHUNK as u64
            && let Some(file) = &slot.file
        {
            file.sync_all()?;
        }
        slot.file = None;
        Ok(ok)
    }

    /// Move finished files into the folder without replacing anything there.
    pub fn publish(self) -> Result<Vec<PathBuf>> {
        let saved = move_all(&self.dir.join("files"), &self.folder)?;
        fs::remove_dir_all(&self.dir)?;
        Ok(saved)
    }
}

/// Move everything in one folder to another, without replacing anything there.
pub(crate) fn move_all(from: &Path, to: &Path) -> Result<Vec<PathBuf>> {
    let mut saved = vec![];
    let mut entries = fs::read_dir(from)?.collect::<Result<Vec<_>, _>>()?;
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let name = entry.file_name().to_string_lossy().into_owned();
        let is_dir = entry.file_type()?.is_dir();
        mark_received(&entry.path());
        let target = claim(to, &name, is_dir)?;
        fs::rename(entry.path(), &target)?;
        saved.push(target);
    }
    Ok(saved)
}

impl Slot {
    fn open(path: PathBuf, item: &Item) -> Result<Self> {
        let mut slot = Self {
            path,
            size: item.size,
            hash: item.hash,
            length: 0,
            hasher: blake3::Hasher::new(),
            file: None,
        };
        let mut file = match File::open(&slot.path) {
            Ok(file) => file,
            Err(e) if e.kind() == ErrorKind::NotFound => {
                if slot.size == 0 {
                    slot.reset().map_err(|e| fatal(format!("cannot save the file: {e}")))?;
                }
                return Ok(slot);
            }
            Err(e) => return Err(fatal(format!("cannot read a partial file: {e}"))),
        };
        let mut buffer = vec![0u8; CHUNK];
        loop {
            let read = file.read(&mut buffer)?;
            if read == 0 {
                break;
            }
            slot.hasher.update(&buffer[..read]);
            slot.length += read as u64;
        }
        let complete_but_wrong = slot.length == slot.size
            && slot.hasher.finalize() != blake3::Hash::from_bytes(slot.hash);
        if slot.length > slot.size || complete_but_wrong {
            slot.reset()?;
        }
        Ok(slot)
    }

    fn writer(&mut self) -> std::io::Result<&mut File> {
        if self.file.is_none() {
            if let Some(parent) = self.path.parent() {
                fs::create_dir_all(parent)?;
            }
            let mut file =
                OpenOptions::new().write(true).create(true).truncate(false).open(&self.path)?;
            file.seek(SeekFrom::Start(self.length))?;
            self.file = Some(file);
        }
        Ok(self.file.as_mut().expect("just opened"))
    }

    fn append(&mut self, bytes: &[u8]) -> std::io::Result<()> {
        self.writer()?.write_all(bytes)?;
        self.hasher.update(bytes);
        self.length += bytes.len() as u64;
        Ok(())
    }

    fn reset(&mut self) -> std::io::Result<()> {
        (self.file, self.length) = (None, 0);
        self.hasher.reset();
        self.writer()?.set_len(0)?;
        self.file = None;
        Ok(())
    }
}

/// Find a free name and reserve it.
fn claim(folder: &Path, name: &str, is_dir: bool) -> Result<PathBuf> {
    for n in 0..10_000 {
        let candidate = folder.join(numbered(name, n, is_dir));
        let claimed = if is_dir {
            // Windows cannot rename a folder over an empty one, so free it again.
            fs::create_dir(&candidate).and_then(|()| fs::remove_dir(&candidate))
        } else {
            OpenOptions::new().write(true).create_new(true).open(&candidate).map(drop)
        };
        match claimed {
            Ok(()) => return Ok(candidate),
            Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(fatal(format!("cannot save as {name}: {e}"))),
        }
    }
    Err(fatal("too many files with the same name"))
}

fn numbered(name: &str, n: usize, is_dir: bool) -> String {
    match (n, name.rsplit_once('.')) {
        (0, _) => name.to_owned(),
        (n, Some((stem, ext))) if !stem.is_empty() && !is_dir => format!("{stem} ({n}).{ext}"),
        (n, _) => format!("{name} ({n})"),
    }
}

/// The same for all names that a system may take for one. Mac, Windows and Android
/// storage usually ignore case, and the Mac also how accents are written.
fn same(name: &str) -> String {
    let compose = icu_normalizer::ComposingNormalizerBorrowed::new_nfc();
    compose.normalize(&name.to_lowercase()).into_owned()
}

/// Turn the sender's paths into safe, distinct relative paths.
pub(crate) fn plan_paths(items: &[Item]) -> Result<Vec<PathBuf>> {
    let (mut files, mut folders) = (HashSet::new(), HashSet::new());
    let mut planned = vec![];
    for item in items {
        let mut parts: Vec<String> = item
            .path
            .split(['/', '\\'])
            .filter(|p| !p.is_empty())
            .enumerate()
            .map(|(depth, part)| safe_part(part, depth == 0))
            .collect();
        ensure!(parts.len() <= 64, fatal("a folder is nested too deeply"));
        let name = parts.pop().unwrap_or_else(|| "received file".into());
        let mut parent = String::new();
        for part in &parts {
            parent = format!("{parent}{}/", same(part));
            let taken = files.contains(parent.trim_end_matches('/'));
            ensure!(!taken, fatal("the sender listed one name as both a file and a folder"));
            folders.insert(parent.trim_end_matches('/').to_owned());
        }
        let name = (0..)
            .map(|n| numbered(&name, n, false))
            .find(|candidate| {
                let key = format!("{parent}{}", same(candidate));
                !folders.contains(&key) && files.insert(key)
            })
            .expect("some number is free");
        parts.push(name);
        planned.push(parts.iter().collect());
    }
    Ok(planned)
}

/// Reduce one path component to a harmless name.
fn safe_part(part: &str, top_level: bool) -> String {
    let mut cleaned: String = part
        .chars()
        .filter(|c| c.is_control() || !is_hidden(*c))
        .map(|c| if c.is_control() || r#":*?"<>|"#.contains(c) { '_' } else { c })
        .collect();
    // File systems limit names to 255 bytes; keep the end, with its extension.
    while cleaned.len() > 200 {
        cleaned.remove(0);
    }
    // Windows drops spaces and dots at the end, so "a .. ." would become "a".
    let cleaned = cleaned.trim_end_matches(|c: char| c == '.' || c.is_whitespace()).trim_start();
    // Do not let a sender drop hidden files into the folder.
    let hiding = |c: char| top_level && (c == '.' || c.is_whitespace());
    let cleaned = cleaned.trim_start_matches(hiding);
    let stem = cleaned.split('.').next().unwrap_or_default().trim_end().to_uppercase();
    let numbered = stem.strip_prefix("COM").or(stem.strip_prefix("LPT"));
    let device = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$" | "CLOCK$")
        || numbered.is_some_and(|n| n.chars().count() == 1 && n.contains(|c: char| c.is_ascii_digit() || "¹²³".contains(c)));
    if cleaned.is_empty() {
        "received file".into()
    } else if device {
        format!("_{cleaned}")
    } else {
        cleaned.to_owned()
    }
}
