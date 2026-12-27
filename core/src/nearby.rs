//! Finding devices on the same network.
//!
//! Only device IDs and addresses are announced. Names are asked for directly,
//! because iroh would also publish an announced name to its public DNS.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::Duration,
};

use iroh::{Endpoint, EndpointAddr, EndpointId};
use iroh_mdns_address_lookup::{DiscoveryEvent, MdnsAddressLookup};
use n0_future::StreamExt;
use serde::Serialize;

use crate::{ALPN, Identity, QUICK_STEP, Request, SMALL_FRAME, clean_label, read_frame, write_frame};

const MAX_DEVICES: usize = 64;

#[derive(Debug, Clone, Serialize)]
pub struct NearbyDevice {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub model: String,
}

struct Seen {
    addr: EndpointAddr,
    /// Known once the device has answered and said that it is receiving.
    device: Option<NearbyDevice>,
}

impl NearbyDevice {
    fn new(id: EndpointId, me: Identity) -> Self {
        let model = if me.model.is_empty() { me.model } else { clean_label(&me.model) };
        Self { id: id.to_string(), name: clean_label(&me.device), kind: known_kind(&me.kind).into(), model }
    }
}

/// Anything else becomes "", which apps draw as some device.
pub(crate) fn known_kind(kind: &str) -> &str {
    let known = ["phone", "tablet", "laptop", "desktop", "terminal"];
    if known.contains(&kind) { kind } else { "" }
}

#[derive(Clone, Default)]
pub(crate) struct Nearby(Arc<Mutex<HashMap<EndpointId, Seen>>>);

impl Nearby {
    pub fn off() -> Self {
        Self::default()
    }

    /// Discovery is optional: without multicast, codes and paired devices still work.
    pub fn start(endpoint: &Endpoint) -> Self {
        let nearby = Self::default();
        let build = |advertise| {
            let builder = MdnsAddressLookup::builder().service_name("hopdrop");
            builder.advertise(advertise).build(endpoint.id())
        };
        if let (Ok(mdns), Ok(lookup)) = (build(true), endpoint.address_lookup()) {
            lookup.add(mdns);
        }
        // Browse separately: an instance that is used for connecting to a device
        // stops reporting that device, so we would miss it coming back.
        let Ok(mdns) = build(false) else { return nearby };
        let (seen, endpoint) = (nearby.clone(), endpoint.clone());
        tokio::spawn(async move {
            let mut events = mdns.subscribe().await;
            loop {
                let event = tokio::select! {
                    event = events.next() => event,
                    _ = endpoint.closed() => return,
                };
                match event {
                    Some(DiscoveryEvent::Discovered { endpoint_info, .. }) => {
                        seen.found(&endpoint, endpoint_info.to_endpoint_addr());
                    }
                    Some(DiscoveryEvent::Expired { endpoint_id }) => {
                        seen.0.lock().unwrap().remove(&endpoint_id);
                    }
                    Some(_) => {}
                    None => return,
                }
            }
        });
        nearby
    }

    /// Add a device found by address, once it has said who it is.
    pub async fn add(
        &self,
        endpoint: &Endpoint,
        addr: EndpointAddr,
    ) -> anyhow::Result<NearbyDevice> {
        let me = who(endpoint, addr.clone()).await?;
        anyhow::ensure!(me.listening, "That device is not receiving right now.");
        let (id, device) = (addr.id, NearbyDevice::new(addr.id, me));
        self.0.lock().unwrap().insert(id, Seen { addr, device: Some(device.clone()) });
        Ok(device)
    }

    /// Drop devices that no longer answer. The others stay listed meanwhile.
    pub fn recheck(&self, endpoint: &Endpoint) {
        let known: Vec<_> = self.0.lock().unwrap().values().map(|s| s.addr.clone()).collect();
        for addr in known {
            let (nearby, endpoint) = (self.clone(), endpoint.clone());
            tokio::spawn(async move {
                let answer = who(&endpoint, addr.clone()).await;
                let mut seen = nearby.0.lock().unwrap();
                let Some(entry) = seen.get_mut(&addr.id).filter(|s| s.addr == addr) else { return };
                match answer {
                    Ok(me) => entry.device = me.listening.then(|| NearbyDevice::new(addr.id, me)),
                    Err(_) => drop(seen.remove(&addr.id)),
                }
            });
        }
    }

    pub fn found(&self, endpoint: &Endpoint, addr: EndpointAddr) {
        let id = addr.id;
        {
            let mut seen = self.0.lock().unwrap();
            // A new address usually means a restart, so ask again whether it
            // is receiving. Until it answers, it is not listed.
            let known = seen.get(&id);
            // Being found by address adds nothing to a device we already list.
            let unchanged = known.is_some_and(|known| {
                known.addr == addr || (known.device.is_some() && addr.addrs.is_subset(&known.addr.addrs))
            });
            if unchanged || (known.is_none() && seen.len() >= MAX_DEVICES) {
                return;
            }
            seen.insert(id, Seen { addr: addr.clone(), device: None });
        }
        let (nearby, endpoint) = (self.clone(), endpoint.clone());
        tokio::spawn(async move {
            for attempt in 1..=3 {
                let answer = who(&endpoint, addr.clone()).await;
                {
                    let mut seen = nearby.0.lock().unwrap();
                    // Gone, or announced again and asked by a newer task.
                    let Some(entry) = seen.get_mut(&id).filter(|s| s.addr == addr) else { return };
                    match answer {
                        Ok(me) if me.listening => {
                            entry.device = Some(NearbyDevice::new(id, me));
                            return;
                        }
                        Ok(_) => return,
                        // Forget it, so that its next announcement starts over.
                        Err(_) if attempt == 3 => drop(seen.remove(&id)),
                        Err(_) => {}
                    }
                }
                tokio::time::sleep(Duration::from_secs(attempt)).await;
            }
        });
    }

    pub fn list(&self) -> Vec<NearbyDevice> {
        let seen = self.0.lock().unwrap();
        let mut list: Vec<_> = seen.values().filter_map(|s| s.device.clone()).collect();
        list.sort_by(|a, b| (&a.name, &a.id).cmp(&(&b.name, &b.id)));
        list
    }

    pub fn addr(&self, id: EndpointId) -> Option<EndpointAddr> {
        self.0.lock().unwrap().get(&id).map(|s| s.addr.clone())
    }
}

pub(crate) async fn who(endpoint: &Endpoint, addr: EndpointAddr) -> anyhow::Result<Identity> {
    let connection = tokio::time::timeout(QUICK_STEP, endpoint.connect(addr, ALPN)).await??;
    let (mut tx, mut rx) = connection.open_bi().await?;
    write_frame(&mut tx, &Request::Who).await?;
    let identity = read_frame(&mut rx, SMALL_FRAME, QUICK_STEP).await;
    connection.close(0u32.into(), b"finished");
    identity
}

impl crate::Node {
    /// Devices on this network that are ready to receive.
    pub fn nearby_devices(&self) -> Vec<NearbyDevice> {
        self.nearby.list()
    }
}
