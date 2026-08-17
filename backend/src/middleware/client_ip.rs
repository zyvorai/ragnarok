// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Trusted-proxy-aware client IP resolution.
//!
//! Every shipped deployment path fronts the backend with a reverse proxy, so the raw TCP
//! peer address (`ConnectInfo<SocketAddr>`) is the proxy's IP, not the real client's — using
//! it directly for rate limiting collapses every real client into one shared bucket. This
//! module lets rate limiters recover the real client IP from `X-Forwarded-For`/`X-Real-IP`,
//! but only when the immediate connection comes from an operator-configured trusted proxy —
//! otherwise a client could simply set those headers itself to dodge or frame other clients.

use axum::http::HeaderMap;
use std::net::IpAddr;

/// A single trusted-proxy CIDR (or bare IP, treated as a /32 or /128).
#[derive(Clone, Debug)]
pub struct TrustedProxyCidr {
    network: IpAddr,
    prefix: u8,
}

impl TrustedProxyCidr {
    fn contains(&self, ip: IpAddr) -> bool {
        match (self.network, ip) {
            (IpAddr::V4(net), IpAddr::V4(addr)) => {
                let mask = if self.prefix == 0 {
                    0
                } else {
                    u32::MAX << (32 - self.prefix.min(32))
                };
                (u32::from(net) & mask) == (u32::from(addr) & mask)
            }
            (IpAddr::V6(net), IpAddr::V6(addr)) => {
                let mask = if self.prefix == 0 {
                    0
                } else {
                    u128::MAX << (128 - self.prefix.min(128))
                };
                (u128::from(net) & mask) == (u128::from(addr) & mask)
            }
            _ => false,
        }
    }
}

/// Parses a comma-separated list of CIDRs/bare IPs (e.g. `"10.0.0.0/8,192.168.1.1"`).
/// Invalid entries are skipped with a warning rather than failing startup.
pub fn parse_trusted_proxies(raw: &str) -> Vec<TrustedProxyCidr> {
    raw.split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .filter_map(|entry| match entry.split_once('/') {
            Some((addr, prefix)) => {
                let network: IpAddr = addr.parse().ok()?;
                let max_prefix = if network.is_ipv4() { 32 } else { 128 };
                let prefix: u8 = prefix.parse().ok().filter(|p| *p <= max_prefix)?;
                Some(TrustedProxyCidr { network, prefix })
            }
            None => {
                let network: IpAddr = entry.parse().ok()?;
                let prefix = if network.is_ipv4() { 32 } else { 128 };
                Some(TrustedProxyCidr { network, prefix })
            }
        })
        .collect()
}

fn is_trusted(peer: IpAddr, trusted: &[TrustedProxyCidr]) -> bool {
    trusted.iter().any(|c| c.contains(peer))
}

/// Resolves the real client IP for rate limiting / logging.
///
/// If `peer` isn't in `trusted`, returns `peer` unchanged — headers are never honored from an
/// untrusted connection. If it is trusted, walks `X-Forwarded-For` from right to left (the
/// order proxies append in) skipping entries that are themselves trusted proxies, and returns
/// the first non-trusted IP found (the original client, even behind a chain of trusted
/// proxies). Falls back to `X-Real-IP`, then to `peer`, if `X-Forwarded-For` yields nothing.
pub fn trusted_client_ip(
    peer: IpAddr,
    trusted: &[TrustedProxyCidr],
    headers: &HeaderMap,
) -> IpAddr {
    if trusted.is_empty() || !is_trusted(peer, trusted) {
        return peer;
    }

    if let Some(xff) = headers.get("x-forwarded-for").and_then(|v| v.to_str().ok()) {
        let hops: Vec<IpAddr> = xff
            .split(',')
            .filter_map(|s| s.trim().parse().ok())
            .collect();
        if let Some(client) = hops.iter().rev().find(|ip| !is_trusted(**ip, trusted)) {
            return *client;
        }
    }

    if let Some(real_ip) = headers
        .get("x-real-ip")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.trim().parse::<IpAddr>().ok())
    {
        return real_ip;
    }

    peer
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cidr_v4_matches_within_subnet() {
        let trusted = parse_trusted_proxies("10.0.0.0/8");
        assert!(trusted[0].contains("10.1.2.3".parse().unwrap()));
        assert!(!trusted[0].contains("11.0.0.1".parse().unwrap()));
    }

    #[test]
    fn bare_ip_is_exact_match_only() {
        let trusted = parse_trusted_proxies("192.168.1.1");
        assert!(trusted[0].contains("192.168.1.1".parse().unwrap()));
        assert!(!trusted[0].contains("192.168.1.2".parse().unwrap()));
    }

    #[test]
    fn untrusted_peer_headers_are_ignored() {
        let trusted = parse_trusted_proxies("10.0.0.1");
        let mut headers = HeaderMap::new();
        headers.insert("x-forwarded-for", "1.2.3.4".parse().unwrap());
        let resolved = trusted_client_ip("203.0.113.9".parse().unwrap(), &trusted, &headers);
        assert_eq!(resolved, "203.0.113.9".parse::<IpAddr>().unwrap());
    }

    #[test]
    fn trusted_peer_uses_rightmost_non_trusted_xff_hop() {
        let trusted = parse_trusted_proxies("10.0.0.1,10.0.0.2");
        let mut headers = HeaderMap::new();
        // client -> 10.0.0.2 -> 10.0.0.1 (peer): XFF = "client, 10.0.0.2"
        headers.insert("x-forwarded-for", "198.51.100.7, 10.0.0.2".parse().unwrap());
        let resolved = trusted_client_ip("10.0.0.1".parse().unwrap(), &trusted, &headers);
        assert_eq!(resolved, "198.51.100.7".parse::<IpAddr>().unwrap());
    }

    #[test]
    fn trusted_peer_falls_back_to_x_real_ip() {
        let trusted = parse_trusted_proxies("10.0.0.1");
        let mut headers = HeaderMap::new();
        headers.insert("x-real-ip", "198.51.100.9".parse().unwrap());
        let resolved = trusted_client_ip("10.0.0.1".parse().unwrap(), &trusted, &headers);
        assert_eq!(resolved, "198.51.100.9".parse::<IpAddr>().unwrap());
    }

    #[test]
    fn no_trusted_proxies_configured_always_uses_peer() {
        let mut headers = HeaderMap::new();
        headers.insert("x-forwarded-for", "1.2.3.4".parse().unwrap());
        let resolved = trusted_client_ip("10.0.0.1".parse().unwrap(), &[], &headers);
        assert_eq!(resolved, "10.0.0.1".parse::<IpAddr>().unwrap());
    }
}
