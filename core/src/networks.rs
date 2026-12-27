//! This device's own addresses.

use std::net::{IpAddr, UdpSocket};

use anyhow::{Context, Result};
use serde::Serialize;

/// A network that this device is connected to.
#[derive(Debug, Clone, Serialize)]
pub struct NetworkCard {
    /// The system's name for it, such as "en0".
    pub id: String,
    /// The same, or something friendlier such as "Wi-Fi".
    pub name: String,
    pub ip: String,
}

fn cards() -> impl Iterator<Item = (NetworkCard, IpAddr)> {
    let all = netdev::get_interfaces().into_iter();
    all.filter(|card| card.is_up() && !card.is_loopback()).filter_map(|card| {
        let ip = card.ipv4_addrs().into_iter().next()?;
        let name = card.friendly_name.filter(|n| !n.is_empty()).unwrap_or_else(|| friendly(&card.name));
        Some((NetworkCard { id: card.name, name, ip: ip.to_string() }, ip.into()))
    })
}

/// For systems that only have technical names.
fn friendly(name: &str) -> String {
    let known = [("wlan", "Wi-Fi"), ("rmnet", "Mobile data"), ("pdp_ip", "Mobile data"), ("tun", "VPN"), ("utun", "VPN")];
    let found = known.iter().find(|(start, _)| name.starts_with(start));
    let on_phone = cfg!(target_os = "ios") && name == "en0";
    if on_phone { "Wi-Fi".into() } else { found.map_or(name, |(_, friendly)| friendly).into() }
}

/// Every network with an IPv4 address.
pub fn networks() -> Vec<NetworkCard> {
    cards().map(|(card, _)| card).collect()
}

/// The address other devices reach us at: on the given network if it is
/// connected, and otherwise wherever the system would send things.
pub(crate) fn local_ip(network: Option<&str>) -> Result<IpAddr> {
    if let Some(wanted) = network
        && let Some((_, ip)) = cards().find(|(card, _)| card.id == wanted)
    {
        return Ok(ip);
    }
    let socket = UdpSocket::bind("0.0.0.0:0")?;
    // Connecting a UDP socket picks a route without sending anything.
    socket.connect("192.0.2.1:9").context("not connected to a network")?;
    Ok(socket.local_addr()?.ip())
}
