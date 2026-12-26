//! Device identity and the list of paired devices, kept as one JSON file.

use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::Mutex,
    time::{SystemTime, UNIX_EPOCH},
};

use anyhow::{Context, Result};
use iroh::{EndpointAddr, EndpointId, SecretKey};
use serde::{Deserialize, Serialize};

use crate::History;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Peer {
    pub name: String,
    /// Last address we saw. Only a hint: iroh can look peers up by ID.
    pub addr: Option<EndpointAddr>,
    pub last_seen: u64,
}

/// A device the user wants to keep at hand. Unlike pairing, this grants nothing.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Favorite {
    pub name: String,
    /// Where it was last nearby, for networks without multicast.
    pub addr: Option<EndpointAddr>,
}

/// What the user can change about this device. `None` leaves it to the app.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub name: Option<String>,
    /// "phone", "tablet", "laptop", "desktop" or "terminal".
    pub kind: Option<String>,
    pub model: Option<String>,
    /// Receive from anyone without asking.
    pub accept_all: bool,
    /// New devices must know this before they may send something.
    pub pin: Option<String>,
    /// Do not take part in receiving at all.
    pub hidden: bool,
    /// For connections and web links. Otherwise the system chooses.
    pub port: Option<u16>,
    /// The network card for web links and searching.
    pub network: Option<String>,
    /// How long each address may take to answer during a search.
    pub search_ms: Option<u64>,
}

#[derive(Serialize, Deserialize)]
struct Data {
    secret_key: String,
    peers: BTreeMap<String, Peer>,
    #[serde(default)]
    local_only: bool,
    /// Receive from paired devices and favorites without asking.
    #[serde(default)]
    auto_accept: bool,
    #[serde(default)]
    no_history: bool,
    /// Where to save, if the user chose a folder.
    #[serde(default)]
    folder: Option<PathBuf>,
    #[serde(default)]
    favorites: BTreeMap<String, Favorite>,
    #[serde(default)]
    settings: Settings,
}

pub struct Store {
    path: PathBuf,
    data: Mutex<Data>,
    pub history: History,
}

impl Store {
    pub fn open(dir: &Path) -> Result<Self> {
        fs::create_dir_all(dir).with_context(|| format!("cannot create {}", dir.display()))?;
        let path = dir.join("device.json");
        let history = History::open(dir.join("history.json"));
        let store = if path.exists() {
            let data = serde_json::from_slice(&fs::read(&path)?)
                .with_context(|| format!("{} is damaged", path.display()))?;
            Self { path, data: Mutex::new(data), history }
        } else {
            let data = Data {
                secret_key: data_encoding::HEXLOWER.encode(&SecretKey::generate().to_bytes()),
                peers: BTreeMap::new(),
                local_only: false,
                auto_accept: false,
                no_history: false,
                folder: None,
                favorites: BTreeMap::new(),
                settings: Settings::default(),
            };
            let store = Self { path, data: Mutex::new(data), history };
            store.save(&store.data.lock().unwrap())?;
            store
        };
        Ok(store)
    }

    pub fn secret_key(&self) -> Result<SecretKey> {
        let raw = data_encoding::HEXLOWER
            .decode(self.data.lock().unwrap().secret_key.as_bytes())
            .context("stored key is damaged")?;
        let raw: [u8; 32] = raw.as_slice().try_into().context("stored key is damaged")?;
        Ok(SecretKey::from_bytes(&raw))
    }

    /// The apps' setting to contact no outside server.
    pub fn local_only(&self) -> bool {
        self.data.lock().unwrap().local_only
    }

    pub fn set_local_only(&self, on: bool) -> Result<()> {
        let mut data = self.data.lock().unwrap();
        data.local_only = on;
        self.save(&data)
    }

    pub fn settings(&self) -> Settings {
        self.data.lock().unwrap().settings.clone()
    }

    pub fn change_settings(&self, change: impl FnOnce(&mut Settings)) -> Result<()> {
        let mut data = self.data.lock().unwrap();
        change(&mut data.settings);
        self.save(&data)
    }

    pub fn auto_accept(&self) -> bool {
        self.data.lock().unwrap().auto_accept
    }

    pub fn set_auto_accept(&self, on: bool) -> Result<()> {
        let mut data = self.data.lock().unwrap();
        data.auto_accept = on;
        self.save(&data)
    }

    pub fn keeps_history(&self) -> bool {
        !self.data.lock().unwrap().no_history
    }

    pub fn set_keeps_history(&self, on: bool) -> Result<()> {
        let mut data = self.data.lock().unwrap();
        data.no_history = !on;
        self.save(&data)
    }

    pub fn folder(&self) -> Option<PathBuf> {
        self.data.lock().unwrap().folder.clone()
    }

    pub fn set_folder(&self, folder: Option<PathBuf>) -> Result<()> {
        let mut data = self.data.lock().unwrap();
        data.folder = folder;
        self.save(&data)
    }

    /// Whether the user picked this device, by pairing or as a favorite. Both
    /// are tied to its key, so nobody else can pass for it.
    pub fn is_known(&self, id: EndpointId) -> bool {
        self.is_trusted(id) || self.data.lock().unwrap().favorites.contains_key(&id.to_string())
    }

    pub fn favorites(&self) -> Vec<(String, Favorite)> {
        let data = self.data.lock().unwrap();
        let mut all: Vec<_> =
            data.favorites.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
        all.sort_by(|a, b| a.1.name.cmp(&b.1.name));
        all
    }

    /// Add or replace a favorite, or remove it with `None`.
    pub fn set_favorite(&self, id: &str, favorite: Option<Favorite>) -> Result<()> {
        let mut data = self.data.lock().unwrap();
        match favorite {
            Some(favorite) => drop(data.favorites.insert(id.to_owned(), favorite)),
            None => drop(data.favorites.remove(id)),
        }
        self.save(&data)
    }

    pub fn is_trusted(&self, id: EndpointId) -> bool {
        self.data.lock().unwrap().peers.contains_key(&id.to_string())
    }

    pub fn trust(&self, id: EndpointId, name: &str, addr: Option<EndpointAddr>) -> Result<()> {
        let mut data = self.data.lock().unwrap();
        let addr = addr.or_else(|| data.peers.get(&id.to_string()).and_then(|p| p.addr.clone()));
        let last_seen = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
        let peer = Peer { name: crate::clean_label(name), addr, last_seen };
        data.peers.insert(id.to_string(), peer);
        self.save(&data)
    }

    pub fn forget(&self, id: &str) -> Result<bool> {
        let mut data = self.data.lock().unwrap();
        let removed = data.peers.remove(id).is_some();
        self.save(&data)?;
        Ok(removed)
    }

    pub fn peers(&self) -> Vec<(String, Peer)> {
        let data = self.data.lock().unwrap();
        let mut peers: Vec<_> = data.peers.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
        peers.sort_by_key(|(_, p)| std::cmp::Reverse(p.last_seen));
        peers
    }

    fn save(&self, data: &Data) -> Result<()> {
        write_private(&self.path, &serde_json::to_vec_pretty(data)?)
    }
}

/// Write to a temporary file, then rename, so a crash cannot lose the key.
pub(crate) fn write_private(path: &Path, content: &[u8]) -> Result<()> {
    let tmp = path.with_extension("tmp");
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options.open(&tmp)?;
    file.write_all(content)?;
    file.sync_all()?;
    fs::rename(&tmp, path)?;
    Ok(())
}
