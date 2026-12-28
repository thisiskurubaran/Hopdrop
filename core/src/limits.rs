//! Slows down strangers who guess PINs or keep sending invitations. A new device
//! ID costs nothing, so this counts by network address instead.

use std::{
    collections::HashMap,
    net::{IpAddr, Ipv4Addr},
    sync::Mutex,
    time::{Duration, Instant},
};

use iroh::{TransportAddr, endpoint::Connection};

const LONGEST: Duration = Duration::from_secs(60 * 60);
const FORGOTTEN_AFTER: Duration = Duration::from_secs(24 * 60 * 60);
const MAX_ORIGINS: usize = 1000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Origin {
    Address(IpAddr),
    /// Everyone who comes through a relay, which hides the address.
    Relay,
}

impl Origin {
    pub fn of(connection: &Connection) -> Self {
        let paths = connection.paths();
        let path = paths.iter().find(|p| p.is_selected()).or_else(|| paths.iter().next());
        match path.map(|p| p.remote_addr().clone()) {
            Some(TransportAddr::Ip(addr)) => Self::Address(network_of(addr.ip())),
            _ => Self::Relay,
        }
    }
}

/// One device can have any number of IPv6 addresses, but they share the first half.
fn network_of(ip: IpAddr) -> IpAddr {
    match ip.to_canonical() {
        IpAddr::V6(ip) => IpAddr::V6((u128::from(ip) >> 64 << 64).into()),
        v4 => v4,
    }
}

/// Whether this address can only be on a network we are on ourselves.
pub(crate) fn is_local(ip: IpAddr, own: impl Iterator<Item = IpAddr>) -> bool {
    let near = |ip: IpAddr| match network_of(ip) {
        IpAddr::V4(ip) => {
            let [a, b, c, _] = ip.octets();
            IpAddr::V4(Ipv4Addr::new(a, b, c, 0))
        }
        v6 => v6,
    };
    let private = match ip.to_canonical() {
        IpAddr::V4(ip) => {
            let [a, b, ..] = ip.octets();
            // The last one is what carriers and private networks such as Tailscale use.
            ip.is_private() || ip.is_link_local() || ip.is_loopback() || (a == 100 && (64..128).contains(&b))
        }
        IpAddr::V6(ip) => ip.is_loopback() || ip.is_unique_local() || ip.is_unicast_link_local(),
    };
    private || own.into_iter().any(|own| near(own) == near(ip))
}

struct Strike {
    count: u32,
    last: Instant,
    until: Option<Instant>,
}

/// Counts strikes. Every few of them bring a pause, each twice as long as the last.
pub(crate) struct Strikes {
    allowed: u32,
    pause: Duration,
    seen: Mutex<HashMap<Origin, Strike>>,
}

impl Strikes {
    pub fn new(allowed: u32, pause: Duration) -> Self {
        Self { allowed, pause, seen: Default::default() }
    }

    pub fn paused(&self, from: Origin) -> bool {
        let seen = self.seen.lock().unwrap();
        seen.get(&from).and_then(|s| s.until).is_some_and(|until| Instant::now() < until)
    }

    pub fn add(&self, from: Origin, strikes: u32) {
        let (now, mut seen) = (Instant::now(), self.seen.lock().unwrap());
        seen.retain(|_, s| s.last.elapsed() < FORGOTTEN_AFTER);
        if seen.len() >= MAX_ORIGINS && !seen.contains_key(&from) {
            let oldest = seen.iter().min_by_key(|(_, s)| s.last).map(|(origin, _)| *origin);
            oldest.map(|origin| seen.remove(&origin));
        }
        let strike = seen.entry(from).or_insert(Strike { count: 0, last: now, until: None });
        let before = strike.count / self.allowed;
        (strike.count, strike.last) = (strike.count.saturating_add(strikes), now);
        let pauses = strike.count / self.allowed;
        if pauses > before {
            strike.until = Some(now + (self.pause * 2u32.pow((pauses - 1).min(12))).min(LONGEST));
        }
    }

    pub fn forgive(&self, from: Origin) {
        self.seen.lock().unwrap().remove(&from);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pauses_grow_and_are_kept_apart() {
        let strikes = Strikes::new(5, Duration::from_secs(60));
        let (one, two) = (Origin::Address([192, 168, 1, 2].into()), Origin::Address([192, 168, 1, 3].into()));
        let wait = |from| strikes.seen.lock().unwrap()[&from].until.unwrap() - Instant::now();
        strikes.add(one, 4);
        assert!(!strikes.paused(one));
        strikes.add(one, 1);
        assert!(strikes.paused(one) && !strikes.paused(two) && !strikes.paused(Origin::Relay));
        assert!(wait(one) <= Duration::from_secs(60));
        strikes.add(one, 5);
        assert!(wait(one) > Duration::from_secs(60));
        strikes.add(one, 1000);
        assert!(wait(one) <= LONGEST);
        strikes.forgive(one);
        assert!(!strikes.paused(one));
    }

    #[test]
    fn knows_local_addresses() {
        let own = || ["203.0.113.9", "2001:db8:1:2::9"].map(|ip| ip.parse().unwrap()).into_iter();
        let local = |ip: &str| is_local(ip.parse().unwrap(), own());
        for ip in ["192.168.0.4", "10.1.1.1", "172.16.0.1", "169.254.3.3", "127.0.0.1", "100.100.1.1", "fe80::1",
            "fd00::1", "::1", "::ffff:192.168.0.4", "203.0.113.77", "2001:db8:1:2::77"] {
            assert!(local(ip), "{ip}");
        }
        for ip in ["8.8.8.8", "100.128.0.1", "203.0.114.9", "2001:db8:1:3::9", "::ffff:8.8.8.8"] {
            assert!(!local(ip), "{ip}");
        }
    }
}
