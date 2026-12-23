//! Which peers are believed about whom they speak for, read as uvicorn reads it.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::str::FromStr;

use ipnet::IpNet;

/// `FORWARDED_ALLOW_IPS`: comma-separated addresses and networks, or `*` for every peer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrustedProxies {
    /// Lets callers choose their own address, so only for a service no one else can reach.
    Everyone,
    Networks(Vec<IpNet>),
}

/// Only a proxy on this machine.
impl Default for TrustedProxies {
    fn default() -> Self {
        Self::Networks(vec![IpAddr::from(Ipv4Addr::LOCALHOST).into()])
    }
}

impl FromStr for TrustedProxies {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, String> {
        if text.trim() == "*" {
            return Ok(Self::Everyone);
        }
        let entries = text.split(',').map(str::trim);
        let networks = entries.filter(|entry| !entry.is_empty()).map(network);
        networks.collect::<Result<_, _>>().map(Self::Networks)
    }
}

fn network(entry: &str) -> Result<IpNet, String> {
    let address = entry.parse::<IpAddr>().map(IpNet::from);
    address
        .or_else(|_| entry.parse())
        .map_err(|_| format!("{entry:?} is neither an address nor a network"))
}

impl TrustedProxies {
    fn trusts(&self, address: IpAddr) -> bool {
        match self {
            Self::Everyone => true,
            Self::Networks(networks) => networks.iter().any(|net| net.contains(&address)),
        }
    }

    /// The client behind `peer`, given its `X-Forwarded-For`.
    pub fn client(&self, peer: IpAddr, forwarded: Option<&str>) -> String {
        let peer = peer.to_canonical();
        let forwarded = forwarded.filter(|hops| !hops.trim().is_empty());
        let Some(forwarded) = forwarded.filter(|_| self.trusts(peer)) else {
            return peer.to_string();
        };
        let mut hops: Vec<&str> = forwarded.split(',').map(|hop| host(hop.trim())).collect();
        if *self == Self::Everyone {
            hops.truncate(1);
        }
        // Each proxy appends the address it saw, so the nearest hop is the last one.
        let is_proxy = |hop: &str| hop.parse().is_ok_and(|address| self.trusts(address));
        let client = hops
            .iter()
            .rev()
            .find(|hop| !is_proxy(hop))
            .or(hops.first());
        client.map_or_else(|| peer.to_string(), |client| (*client).to_owned())
    }
}

/// Leaves out the port, which some proxies add. Anything unreadable is kept as it is.
fn host(hop: &str) -> &str {
    if hop.parse::<SocketAddr>().is_err() {
        return hop;
    }
    let host = hop.rsplit_once(':').map_or(hop, |(host, _)| host);
    host.trim_start_matches('[').trim_end_matches(']')
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

    use super::*;

    const COMPOSE: &str = "10.0.0.0/8,172.16.0.0/12,192.168.0.0/16,127.0.0.1";

    fn client(trusted: &str, peer: &str, forwarded: &str) -> String {
        let proxies: TrustedProxies = trusted.parse().unwrap();
        proxies.client(peer.parse().unwrap(), Some(forwarded))
    }

    #[test]
    fn a_trusted_proxy_tells_who_the_client_is() {
        for (peer, forwarded, expected) in [
            ("172.18.0.5", "203.0.113.9", "203.0.113.9"),
            // What the client itself claims comes first, and is ignored.
            ("172.18.0.5", "1.1.1.1, 203.0.113.9", "203.0.113.9"),
            ("172.18.0.5", "203.0.113.9, 10.0.0.2", "203.0.113.9"),
            ("::ffff:172.18.0.5", "203.0.113.9", "203.0.113.9"),
            ("127.0.0.1", "203.0.113.9:4711", "203.0.113.9"),
            ("127.0.0.1", "[2001:db8::1]:4711", "2001:db8::1"),
            ("127.0.0.1", "2001:db8::1", "2001:db8::1"),
            ("127.0.0.1", "10.0.0.9, 10.0.0.2", "10.0.0.9"),
            ("127.0.0.1", "", "127.0.0.1"),
            ("198.51.100.7", "1.1.1.1", "198.51.100.7"),
        ] {
            assert_eq!(
                client(COMPOSE, peer, forwarded),
                expected,
                "{peer} {forwarded}"
            );
        }
    }

    #[test]
    fn by_default_only_a_local_proxy_is_believed() {
        let proxies = TrustedProxies::default();
        let from = |peer: &str| proxies.client(peer.parse().unwrap(), Some("9.9.9.9, 1.2.3.4"));
        assert_eq!(from("127.0.0.1"), "1.2.3.4");
        assert_eq!(from("10.0.0.7"), "10.0.0.7");
        assert_eq!(
            proxies.client("127.0.0.1".parse().unwrap(), None),
            "127.0.0.1"
        );
    }

    #[test]
    fn a_star_believes_everyone_and_nothing_believes_no_one() {
        assert_eq!(client("*", "198.51.100.7", "1.1.1.1, 2.2.2.2"), "1.1.1.1");
        assert_eq!(client("", "127.0.0.1", "1.1.1.1"), "127.0.0.1");
    }

    #[test]
    fn a_typo_is_an_error() {
        assert!("10.0.0.0/8, proxy".parse::<TrustedProxies>().is_err());
    }
}
