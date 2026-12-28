//! What a sender offers: a list of files with sizes and hashes, or some text.

use std::{
    fs::File,
    path::{Path, PathBuf},
    sync::Arc,
    time::SystemTime,
};

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};

use crate::{CHUNK, INVITE_FRAME, Listed, Summary};

pub(crate) const MAX_FILES: usize = 100_000;
pub(crate) const MAX_LISTED: usize = 1000;
pub(crate) const MAX_TEXT: usize = 256 * 1024;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Item {
    /// Relative path with `/` separators. Never trusted by the receiver.
    pub path: String,
    pub size: u64,
    pub hash: [u8; 32],
}

/// Something to send. Android hands over open files instead of paths.
pub enum Input {
    Path(PathBuf),
    Open { path: String, file: File },
}

#[derive(Debug)]
pub(crate) enum Source {
    Path { path: PathBuf, modified: SystemTime },
    Open(Arc<File>),
}

impl Source {
    /// Open for reading, or explain that the content is no longer what we hashed.
    pub fn open(&self, size: u64) -> Result<Arc<File>> {
        let (file, same_time) = match self {
            Self::Path { path, modified } => {
                let file = File::open(path)
                    .with_context(|| format!("cannot open {}", path.display()))?;
                let same = file.metadata()?.modified()? == *modified;
                (Arc::new(file), same)
            }
            Self::Open(file) => (file.clone(), true),
        };
        let unchanged = same_time && file.metadata()?.len() == size;
        ensure!(unchanged, "a file changed after sending started; send it again");
        Ok(file)
    }
}

#[derive(Debug, Clone)]
pub struct Offered {
    pub items: Arc<Vec<Item>>,
    pub text: Option<String>,
    pub(crate) sources: Arc<Vec<Source>>,
    /// Test hook: cut the first connection after this many bytes.
    #[cfg(test)]
    pub(crate) cut_once_after: Arc<std::sync::Mutex<Option<u64>>>,
}

impl Offered {
    fn new(items: Vec<Item>, sources: Vec<Source>, text: Option<String>) -> Self {
        Self {
            items: Arc::new(items),
            sources: Arc::new(sources),
            text,
            #[cfg(test)]
            cut_once_after: Default::default(),
        }
    }

    pub fn text(text: String) -> Result<Self> {
        ensure!(!text.is_empty(), "there is no text to send");
        ensure!(text.len() <= MAX_TEXT, "that text is too long; send it as a file");
        Ok(Self::new(vec![], vec![], Some(text)))
    }

    /// Walk folders and hash everything.
    pub async fn prepare(inputs: Vec<Input>) -> Result<Self> {
        tokio::task::spawn_blocking(move || {
            let (mut items, mut sources) = (vec![], vec![]);
            for input in inputs {
                match input {
                    Input::Open { path, file } => add(&mut items, &mut sources, path, file, None)?,
                    Input::Path(path) => {
                        // Resolves "." and "..", so that every input has a name.
                        let path = std::fs::canonicalize(&path)
                            .with_context(|| format!("cannot open {}", path.display()))?;
                        let name = path.file_name().context("cannot send a whole disk")?;
                        let name = name.to_string_lossy().into_owned();
                        walk(&path, name, &mut items, &mut sources)?;
                    }
                }
            }
            ensure!(!items.is_empty(), "there are no files to send");
            Ok(Self::new(items, sources, None))
        })
        .await?
    }

    pub fn total(&self) -> u64 {
        self.items.iter().map(|i| i.size).sum()
    }

    /// The files to choose from, unless there are too many for an invitation.
    pub(crate) fn listed(&self) -> Vec<Listed> {
        let names: usize = self.items.iter().map(|i| i.path.len() + 16).sum();
        if self.items.len() > MAX_LISTED || names > INVITE_FRAME / 2 {
            return vec![];
        }
        self.items.iter().map(|i| Listed { path: i.path.clone(), size: i.size }).collect()
    }

    pub fn summary(&self) -> Summary {
        Summary {
            title: title(&self.items, self.text.is_some()),
            files: self.items.len() as u64,
            size: self.total(),
            is_text: self.text.is_some(),
        }
    }
}

pub(crate) fn title(items: &[Item], is_text: bool) -> String {
    if is_text {
        return "Text".into();
    }
    title_of(items.iter().map(|i| i.path.as_str()))
}

/// The one file or folder that holds all of these, or the first of several.
pub(crate) fn title_of<'a>(mut paths: impl Iterator<Item = &'a str>) -> String {
    let top = |path: &'a str| path.split('/').next().unwrap_or_default();
    let first = paths.next().map(top).unwrap_or_default();
    if paths.all(|path| top(path) == first) {
        first.to_owned()
    } else {
        format!("{first} and more")
    }
}

fn walk(path: &Path, name: String, items: &mut Vec<Item>, sources: &mut Vec<Source>) -> Result<()> {
    let meta = std::fs::symlink_metadata(path)?;
    if meta.is_dir() {
        let mut entries = std::fs::read_dir(path)
            .with_context(|| format!("cannot read {}", path.display()))?
            .collect::<Result<Vec<_>, _>>()?;
        entries.sort_by_key(|e| e.file_name());
        for entry in entries {
            let child = entry.file_name().to_string_lossy().into_owned();
            if child != ".DS_Store" {
                walk(&entry.path(), format!("{name}/{child}"), items, sources)?;
            }
        }
    } else if meta.is_file() {
        let file = File::open(path).with_context(|| format!("cannot open {}", path.display()))?;
        add(items, sources, name, file, Some(path.to_owned()))?;
    }
    // Links are skipped: following one could send files from outside the folder.
    Ok(())
}

fn add(
    items: &mut Vec<Item>,
    sources: &mut Vec<Source>,
    path: String,
    file: File,
    on_disk: Option<PathBuf>,
) -> Result<()> {
    ensure!(items.len() < MAX_FILES, "that is more than {MAX_FILES} files; send an archive");
    let meta = file.metadata()?;
    let mut hasher = blake3::Hasher::new();
    let mut buffer = vec![0u8; CHUNK];
    let mut size = 0;
    loop {
        let read = read_at(&file, &mut buffer, size)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
        size += read as u64;
    }
    ensure!(size == meta.len(), "{path} is still being written");
    items.push(Item { path, size, hash: *hasher.finalize().as_bytes() });
    sources.push(match on_disk {
        Some(path) => Source::Path { path, modified: meta.modified()? },
        None => Source::Open(Arc::new(file)),
    });
    Ok(())
}

/// Read without a shared cursor, so several readers can use one open file.
pub(crate) fn read_at(file: &File, buffer: &mut [u8], offset: u64) -> std::io::Result<usize> {
    #[cfg(unix)]
    return std::os::unix::fs::FileExt::read_at(file, buffer, offset);
    #[cfg(windows)]
    return std::os::windows::fs::FileExt::seek_read(file, buffer, offset);
}
