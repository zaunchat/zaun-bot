//! `local_network` addresses (`host:port` next to the host), as `zbot inspect` shows them.
//! The host's own rules check them (`hostcheck`).

/// Whether a `local_network` address is on the host's own machine (loopback).
#[must_use]
pub fn is_loopback(addr: &str) -> bool {
    let host = addr.rsplit_once(':').map_or(addr, |(h, _)| h);
    let host = host.trim_start_matches('[').trim_end_matches(']');
    host == "localhost"
        || host
            .parse::<std::net::IpAddr>()
            .is_ok_and(|ip| ip.is_loopback())
}

#[cfg(test)]
mod tests {
    use super::is_loopback;

    #[test]
    fn loopback() {
        assert!(is_loopback("127.0.0.1:8787"));
        assert!(is_loopback("[::1]:1"));
        assert!(is_loopback("localhost:80"));
        assert!(!is_loopback("10.0.0.5:80"));
    }
}
