//! `local_network` addresses (`host:port` next to the host), checked by `zbot pack` and shown
//! by `zbot inspect`.

/// One `local_network` entry: `host:port` exactly, where host is `localhost`, an IP literal
/// (IPv6 in brackets) or a DNS name, with no scheme, path or wildcard.
pub fn check(addr: &str) -> Result<(), String> {
    let bad = || format!("local_network `{addr}` must be host:port, like 127.0.0.1:8787");
    let (host, port) = addr.rsplit_once(':').ok_or_else(bad)?;
    let port_ok = port.parse::<u16>().is_ok_and(|p| p != 0) && !port.starts_with('0');
    let ipv6 = host
        .strip_prefix('[')
        .and_then(|h| h.strip_suffix(']'))
        .is_some_and(|h| h.parse::<std::net::Ipv6Addr>().is_ok());
    let name = !host.is_empty()
        && host.len() <= 253
        && host.split('.').all(|l| {
            !l.is_empty()
                && l.len() <= 63
                && l.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        });
    if port_ok && (ipv6 || name) {
        Ok(())
    } else {
        Err(bad())
    }
}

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
    use super::{check, is_loopback};

    #[test]
    fn local_addresses() {
        for ok in [
            "127.0.0.1:8787",
            "localhost:80",
            "[::1]:8787",
            "media-server:8080",
            "10.0.0.5:1",
        ] {
            assert!(check(ok).is_ok(), "{ok}");
        }
        for bad in [
            "127.0.0.1",
            "http://127.0.0.1:8787",
            "127.0.0.1:0",
            "127.0.0.1:65536",
            "127.0.0.1:08787",
            "*.lan:80",
            "Media:80",
            "::1:8787",
            "127.0.0.1:8787/x",
        ] {
            assert!(check(bad).is_err(), "{bad}");
        }
        assert!(is_loopback("127.0.0.1:8787"));
        assert!(is_loopback("[::1]:1"));
        assert!(is_loopback("localhost:80"));
        assert!(!is_loopback("10.0.0.5:80"));
    }
}
