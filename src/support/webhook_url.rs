use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use url::{Host, Url};

/// A webhook URL that can't reach Kasway's own network, with the addresses it resolved to.
pub struct Target {
    pub url: Url,
    pub host: String,
    pub addresses: Vec<SocketAddr>,
}

/// Check a merchant's webhook URL, so nobody can point deliveries at internal services.
///
/// Deliveries check again and connect only to the returned addresses, because DNS can
/// change after the endpoint was saved.
pub async fn resolve(value: &str) -> Result<Target, &'static str> {
    let url = Url::parse(value).map_err(|_| "must be a valid URL")?;

    if !url.username().is_empty() || url.password().is_some() {
        return Err("must not contain embedded credentials");
    }

    let host = url.host().ok_or("must be a valid URL")?;
    let local = match &host {
        Host::Domain(domain) => {
            let domain = domain.trim_end_matches('.');
            domain == "localhost" || domain.ends_with(".localhost")
        }
        Host::Ipv4(ip) => ip.is_loopback(),
        Host::Ipv6(ip) => ip.is_loopback(),
    };
    let allows_local = !laravel::config().app.env.is_production();

    if url.scheme() != "https" && !(url.scheme() == "http" && local && allows_local) {
        return Err("must use HTTPS");
    }

    let host = host.to_string();
    let port = url.port_or_known_default().ok_or("must be a valid URL")?;
    let lookup = host.trim_start_matches('[').trim_end_matches(']').to_owned();
    let addresses: Vec<SocketAddr> = tokio::net::lookup_host((lookup, port))
        .await
        .map(Iterator::collect)
        .unwrap_or_default();

    let reachable = |address: &SocketAddr| is_public(address.ip()) || (local && allows_local);

    if (local && !allows_local) || !addresses.iter().all(reachable) {
        return Err("must not target a private, loopback, link-local, or reserved address");
    }

    Ok(Target { url, host, addresses })
}

fn is_public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => is_public_v4(ip),
        IpAddr::V6(ip) => match ip.to_ipv4_mapped() {
            Some(ip) => is_public_v4(ip),
            None => {
                !(ip.is_loopback()
                    || ip.is_unspecified()
                    || ip.is_multicast()
                    || ip.is_unique_local()
                    || ip.is_unicast_link_local())
            }
        },
    }
}

fn is_public_v4(ip: Ipv4Addr) -> bool {
    let shared = ip.octets()[0] == 100 && (64..128).contains(&ip.octets()[1]);

    !(ip.is_private()
        || ip.is_loopback()
        || ip.is_link_local()
        || ip.is_unspecified()
        || ip.is_broadcast()
        || ip.is_documentation()
        || ip.is_multicast()
        || shared)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_public_addresses_are_reachable() {
        for ip in [
            "127.0.0.1",
            "10.0.0.1",
            "169.254.169.254",
            "100.64.0.1",
            "::1",
            "::ffff:10.0.0.1",
            "fd00::1",
            "fe80::1",
        ] {
            assert!(!is_public(ip.parse().unwrap()), "{ip}");
        }

        for ip in ["1.1.1.1", "2606:4700:4700::1111"] {
            assert!(is_public(ip.parse().unwrap()), "{ip}");
        }
    }
}
