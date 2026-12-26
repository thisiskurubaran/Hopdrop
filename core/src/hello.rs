//! Finding a device by its address, for networks that block multicast.
//!
//! Every listening device answers TCP connections on a well-known port with its
//! ID and QUIC port. That is no more than it announces by multicast, and it is
//! only a hint: the device must still prove its ID when we connect to it.

use std::{
    net::{IpAddr, Ipv4Addr, SocketAddr},
    ops::RangeInclusive,
    sync::Arc,
    time::Duration,
};

use anyhow::{Context, Result, ensure};
use iroh::{Endpoint, EndpointAddr, EndpointId};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    sync::Semaphore,
    task::JoinSet,
};

use crate::{NearbyDevice, Node, networks::local_ip};

/// The first free one is used, so that two apps can share a computer.
pub(crate) const PORTS: RangeInclusive<u16> = 53418..=53421;
/// How long an address may take to answer during a search.
pub(crate) const SEARCH_MS: u64 = 800;
const HELLO: &str = "HOPDROP/1";

/// Answer until the endpoint closes. Optional: without it, others can still
/// find us by multicast.
pub(crate) async fn answer(endpoint: Endpoint) {
    let Some(port) = endpoint.bound_sockets().iter().find(|a| a.is_ipv4()).map(|a| a.port())
    else {
        return;
    };
    let mut listener = None;
    for port in PORTS {
        listener = TcpListener::bind((Ipv4Addr::UNSPECIFIED, port)).await.ok();
        if listener.is_some() {
            break;
        }
    }
    let Some(listener) = listener else { return };
    let hello = format!("{HELLO} {} {port}\n", endpoint.id());
    let limit = Arc::new(Semaphore::new(16));
    loop {
        let accepted = tokio::select! {
            accepted = listener.accept() => accepted,
            _ = endpoint.closed() => return,
        };
        let Ok((mut stream, _)) = accepted else {
            tokio::time::sleep(Duration::from_millis(100)).await;
            continue;
        };
        let (hello, Ok(permit)) = (hello.clone(), limit.clone().try_acquire_owned()) else {
            continue;
        };
        tokio::spawn(async move {
            let write = stream.write_all(hello.as_bytes());
            let _ = tokio::time::timeout(Duration::from_secs(2), write).await;
            drop(permit);
        });
    }
}

/// Ask one address who it is.
async fn ask(at: SocketAddr, limit: Duration) -> Result<EndpointAddr> {
    let read = async {
        let stream = TcpStream::connect(at).await?;
        let mut line = String::new();
        stream.take(200).read_to_string(&mut line).await?;
        let mut words = line.split_whitespace();
        ensure!(words.next() == Some(HELLO), "that is not Hopdrop");
        let id: EndpointId = words.next().context("incomplete answer")?.parse()?;
        let port: u16 = words.next().context("incomplete answer")?.parse()?;
        Ok(EndpointAddr::new(id).with_ip_addr(SocketAddr::new(at.ip(), port)))
    };
    tokio::time::timeout(limit, read).await?
}

async fn ask_all(places: Vec<SocketAddr>) -> Vec<EndpointAddr> {
    let asking = places.into_iter().map(|at| ask(at, Duration::from_secs(3)));
    n0_future::join_all(asking).await.into_iter().flatten().collect()
}

/// Understands "192.168.1.20", "192.168.1.20:53418", a host name, and "20" or
/// "#20" as short for the device with that last number on this network.
async fn resolve(typed: &str, own: Option<IpAddr>) -> Result<Vec<SocketAddr>> {
    let typed = typed.trim();
    if let Ok(exact) = typed.parse::<SocketAddr>() {
        return Ok(vec![exact]);
    }
    let last = typed.strip_prefix('#').unwrap_or(typed).parse::<u8>();
    let ip = match (last, own) {
        (Ok(last), Some(IpAddr::V4(own))) => {
            let [a, b, c, _] = own.octets();
            IpAddr::from([a, b, c, last])
        }
        _ => match typed.parse() {
            Ok(ip) => ip,
            Err(_) => tokio::net::lookup_host((typed, 0))
                .await
                .ok()
                .and_then(|mut found| found.next())
                .with_context(|| format!("\"{typed}\" is not an address or a known device"))?
                .ip(),
        },
    };
    Ok(PORTS.map(|port| SocketAddr::new(ip, port)).collect())
}

impl Node {
    /// Where other devices on this network reach us.
    pub fn local_ip(&self) -> Result<IpAddr> {
        local_ip(self.store.settings().network.as_deref())
    }

    /// Find the device at an address that the user typed.
    pub async fn find_at(&self, typed: &str) -> Result<NearbyDevice> {
        let answers = ask_all(resolve(typed, self.local_ip().ok()).await?).await;
        let other = answers.into_iter().find(|addr| addr.id != self.endpoint.id());
        let addr = other
            .with_context(|| format!("No device with Hopdrop open answered at {typed}."))?;
        self.nearby.add(&self.endpoint, addr).await
    }

    /// Resolve an ID, a name or an address.
    pub async fn find(&self, wanted: &str) -> Result<EndpointAddr> {
        match self.find_device(wanted) {
            Ok(found) if found.is_empty() => Ok(self.find_favorite(found.id).await.unwrap_or(found)),
            Ok(found) => Ok(found),
            // Only fall back for what looks like an address, to keep the clearer error.
            Err(error) if !wanted.contains(['.', ':', '#']) => Err(error),
            Err(_) => self.find_device(&self.find_at(wanted).await?.id),
        }
    }

    /// Look for a favorite where it last was. Its QUIC port changes with every
    /// start, so ask for the current one.
    async fn find_favorite(&self, id: EndpointId) -> Option<EndpointAddr> {
        let favorites = self.store.favorites();
        let (_, favorite) = favorites.into_iter().find(|(known, _)| *known == id.to_string())?;
        let addr = favorite.addr?;
        let places = addr.ip_addrs().map(|a| a.ip()).filter(|ip| ip.is_ipv4());
        let places = places.flat_map(|ip| PORTS.map(move |port| SocketAddr::new(ip, port)));
        ask_all(places.collect()).await.into_iter().find(|found| found.id == id)
    }

    /// Check known devices again, and try every address on this network.
    pub async fn rescan(&self) {
        self.nearby.recheck(&self.endpoint);
        let Ok(IpAddr::V4(own)) = self.local_ip() else { return };
        // Never probe the internet, only home and office networks.
        if !own.is_private() && !own.is_link_local() {
            return;
        }
        let [a, b, c, _] = own.octets();
        let limit = Arc::new(Semaphore::new(64));
        let patience = Duration::from_millis(self.store.settings().search_ms.unwrap_or(SEARCH_MS));
        let mut asking = JoinSet::new();
        for last in 1..=254 {
            let limit = limit.clone();
            asking.spawn(async move {
                let _permit = limit.acquire_owned().await;
                let at = SocketAddr::from(([a, b, c, last], *PORTS.start()));
                ask(at, patience).await.ok()
            });
        }
        while let Some(found) = asking.join_next().await {
            if let Ok(Some(addr)) = found
                && addr.id != self.endpoint.id()
            {
                self.nearby.found(&self.endpoint, addr);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn understands_typed_addresses() {
        let own = Some(IpAddr::from([192, 168, 7, 3]));
        let first = async |typed: &str| resolve(typed, own).await.map(|all| all[0].to_string());
        assert_eq!(first(" 10.0.0.9 ").await.unwrap(), "10.0.0.9:53418");
        assert_eq!(first("10.0.0.9:99").await.unwrap(), "10.0.0.9:99");
        assert_eq!(first("#42").await.unwrap(), "192.168.7.42:53418");
        assert_eq!(first("42").await.unwrap(), "192.168.7.42:53418");
        assert!(first("not a host").await.is_err());
    }
}
