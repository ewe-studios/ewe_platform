use std::net::SocketAddr;

use foundation_netio::shared::client::{resolve_blocking, SystemDnsResolver};

#[test]
fn static_gnu_system_resolver_keeps_address_family_and_port() {
    let resolver = SystemDnsResolver::new();
    let addresses = resolve_blocking(&resolver, "localhost", 8443).unwrap();
    assert!(!addresses.is_empty());
    assert!(addresses.iter().all(|address| address.ip().is_loopback()));
    assert!(addresses.iter().all(|address| address.port() == 8443));
    let unique = addresses.iter().collect::<std::collections::BTreeSet<_>>();
    assert_eq!(addresses.len(), unique.len());
    assert_eq!(
        resolve_blocking(&resolver, "[::1]", 8443).unwrap(),
        ["[::1]:8443".parse::<SocketAddr>().unwrap()]
    );
    assert_eq!(
        resolve_blocking(&resolver, "[fe80::1%1]", 8443).unwrap(),
        ["[fe80::1%1]:8443".parse::<SocketAddr>().unwrap()]
    );
    let named_scope = resolve_blocking(&resolver, "fe80::1%lo", 8443).unwrap();
    let [SocketAddr::V6(address)] = named_scope.as_slice() else {
        panic!("Expected one IPv6 address for the loopback interface");
    };
    assert_ne!(address.scope_id(), 0);
    assert_eq!(address.port(), 8443);
}

#[test]
#[ignore = "run in a private mount namespace without /usr/bin/getent"]
fn static_gnu_system_resolver_reports_missing_getent() {
    use foundation_netio::shared::http::DnsError;

    let resolver = SystemDnsResolver::new();
    assert!(matches!(
        resolve_blocking(&resolver, "localhost", 8443),
        Err(DnsError::IoError(message)) if message.contains("cannot run the host getent tool")
    ));
    assert_eq!(
        resolve_blocking(&resolver, "127.0.0.1", 8443).unwrap(),
        ["127.0.0.1:8443".parse::<SocketAddr>().unwrap()]
    );
}
