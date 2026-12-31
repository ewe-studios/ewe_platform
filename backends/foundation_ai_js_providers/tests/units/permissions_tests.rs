//! Unit and property tests for deny-by-default permissions, DNS IP checks, and snapshots (`permissions.rs`).

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use foundation_ai_js_providers::{
    is_disallowed_ip, AllowedHost, AuthModeKind, ErrorCategory, PermissionProfile,
    PermissionSnapshot, ProviderConfig, ProviderRegistry, RedactionConfig,
};
use proptest::prelude::*;

#[test]
fn allowed_host_normalizes_case_trailing_dot_and_idn_punycode() {
    let host = AllowedHost::https_default_port("API.Example.COM.").expect("valid host");
    assert_eq!(host.host, "api.example.com");
    assert_eq!(host.port, 443);

    let idn = AllowedHost::https("münchen.de", 8443).expect("valid IDN");
    assert_eq!(idn.host, "xn--mnchen-3ya.de");
    assert_eq!(idn.port, 8443);

    let public_ip = AllowedHost::https("1.1.1.1", 443).expect("public IP allowed");
    assert_eq!(public_ip.host, "1.1.1.1");
}

#[test]
fn allowed_host_rejects_wildcards_userinfo_zero_port_and_private_ips() {
    let invalid_hosts = [
        ("", 443),
        ("   ", 443),
        ("api.example.com", 0),
        ("*", 443),
        ("*.example.com", 443),
        ("api.*.example.com", 443),
        ("user@api.example.com", 443),
        ("user:pass@api.example.com", 443),
        ("https://api.example.com", 443),
        ("api.example.com/v1", 443),
        ("api.example.com:443", 443),
        ("127.0.0.1", 443),
        ("10.0.0.1", 443),
        ("172.16.0.1", 443),
        ("192.168.1.1", 443),
        ("169.254.169.254", 443),
        ("0.0.0.0", 443),
        ("::1", 443),
        ("[::1]", 443),
        ("::", 443),
        ("fe80::1", 443),
        ("fc00::1", 443),
        ("fd00::1", 443),
        ("::ffff:10.0.0.1", 443),
        ("::ffff:127.0.0.1", 443),
    ];

    for (raw, port) in invalid_hosts {
        let err = AllowedHost::https(raw, port).unwrap_err();
        assert_eq!(
            err.category,
            ErrorCategory::PermissionDenial,
            "expected PermissionDenial for ({raw}, {port})"
        );
    }
}

#[test]
fn url_validation_enforces_https_canonical_host_port_userinfo_and_loopback_opt_in() {
    let profile = PermissionProfile::new()
        .allow_https_default_port("münchen.de")
        .expect("allow IDN")
        .allow_https_host("api.example.com", 443)
        .expect("allow api")
        .with_env_var("API_REGION", "us-east-1");
    let snap = PermissionSnapshot::capture(profile);

    // Canonical case + IDN match.
    let ok_idn = snap
        .validate_url("https://MÜNCHEN.DE/v1/chat")
        .expect("IDN matches");
    assert_eq!(ok_idn.canonical_host, "xn--mnchen-3ya.de");
    assert_eq!(ok_idn.port, 443);
    assert!(!ok_idn.is_loopback_http);

    let ok_ascii = snap
        .validate_url("https://API.EXAMPLE.COM:443/v1/messages")
        .expect("default port explicit matches");
    assert_eq!(ok_ascii.origin, "https://api.example.com:443");

    // Reject wrong port, userinfo, wildcard, undeclared host, plain HTTP, non-HTTP scheme.
    for blocked_url in [
        "https://api.example.com:8443/v1",
        "https://user:pass@api.example.com/v1",
        "https://user@api.example.com/v1",
        "https://*.example.com/v1",
        "https://other.example.com/v1",
        "http://api.example.com/v1",
        "http://127.0.0.1:8080/v1",
        "http://localhost:8080/v1",
        "ftp://api.example.com/file",
        "file:///etc/passwd",
        "not a url",
    ] {
        let err = snap.validate_url(blocked_url).unwrap_err();
        assert_eq!(
            err.category,
            ErrorCategory::PermissionDenial,
            "URL must be blocked: {blocked_url}"
        );
    }

    // Explicit loopback HTTP opt-in allows only configured loopback ports.
    let loopback_profile = PermissionProfile::new().with_loopback_http(vec![18080, 0]);
    let loopback_snap = PermissionSnapshot::capture(loopback_profile);

    let ok_v4 = loopback_snap
        .validate_url("http://127.0.0.1:18080/stream")
        .expect("loopback IPv4 allowed");
    assert!(ok_v4.is_loopback_http);
    assert_eq!(ok_v4.origin, "http://127.0.0.1:18080");

    let ok_localhost = loopback_snap
        .validate_url("http://localhost:18080/stream")
        .expect("localhost allowed");
    assert!(ok_localhost.is_loopback_http);

    let ok_v6 = loopback_snap
        .validate_url("http://[::1]:18080/stream")
        .expect("loopback IPv6 allowed");
    assert!(ok_v6.is_loopback_http);

    // Unlisted loopback port and non-loopback HTTP stay blocked.
    assert_eq!(
        loopback_snap
            .validate_url("http://127.0.0.1:19999/stream")
            .unwrap_err()
            .category,
        ErrorCategory::PermissionDenial
    );
    assert_eq!(
        loopback_snap
            .validate_url("http://1.1.1.1:18080/stream")
            .unwrap_err()
            .category,
        ErrorCategory::PermissionDenial
    );
}

#[test]
fn connect_time_ip_validation_blocks_all_private_loopback_metadata_and_mapped_addresses() {
    let blocked_ips = [
        IpAddr::V4(Ipv4Addr::new(10, 0, 0, 1)),
        IpAddr::V4(Ipv4Addr::new(10, 255, 255, 254)),
        IpAddr::V4(Ipv4Addr::new(172, 16, 0, 1)),
        IpAddr::V4(Ipv4Addr::new(172, 31, 255, 254)),
        IpAddr::V4(Ipv4Addr::new(192, 168, 0, 1)),
        IpAddr::V4(Ipv4Addr::new(192, 168, 255, 254)),
        IpAddr::V4(Ipv4Addr::LOCALHOST),
        IpAddr::V4(Ipv4Addr::new(127, 1, 2, 3)),
        IpAddr::V4(Ipv4Addr::new(169, 254, 169, 254)),
        IpAddr::V4(Ipv4Addr::new(100, 64, 0, 1)),
        IpAddr::V4(Ipv4Addr::UNSPECIFIED),
        IpAddr::V4(Ipv4Addr::new(224, 0, 0, 1)),
        IpAddr::V4(Ipv4Addr::BROADCAST),
        IpAddr::V6(Ipv6Addr::LOCALHOST),
        IpAddr::V6(Ipv6Addr::UNSPECIFIED),
        IpAddr::V6("fe80::1".parse().expect("fe80")),
        IpAddr::V6("fc00::1".parse().expect("fc00")),
        IpAddr::V6("fd12:3456:789a::1".parse().expect("fd12")),
        IpAddr::V6("::ffff:10.0.0.1".parse().expect("v4-mapped 10/8")),
        IpAddr::V6("::ffff:127.0.0.1".parse().expect("v4-mapped 127/8")),
        IpAddr::V6(
            "::ffff:169.254.169.254"
                .parse()
                .expect("v4-mapped metadata"),
        ),
        IpAddr::V6("::ffff:192.168.1.1".parse().expect("v4-mapped 192.168")),
    ];

    let profile = PermissionProfile::new()
        .allow_https_default_port("api.example.com")
        .expect("allow host");
    let snap = PermissionSnapshot::capture(profile);
    let target = snap
        .validate_url("https://api.example.com/v1")
        .expect("valid target");

    for ip in blocked_ips {
        assert!(is_disallowed_ip(ip, false), "IP should be disallowed: {ip}");
        let err = snap.validate_resolved_ips(&target, &[ip]).unwrap_err();
        assert_eq!(err.category, ErrorCategory::PermissionDenial);

        // Mixed public + private resolution must still reject.
        let mixed_err = snap
            .validate_resolved_ips(&target, &[IpAddr::V4(Ipv4Addr::new(1, 1, 1, 1)), ip])
            .unwrap_err();
        assert_eq!(mixed_err.category, ErrorCategory::PermissionDenial);
    }

    // Public IPs succeed.
    assert!(snap
        .validate_resolved_ips(
            &target,
            &[
                IpAddr::V4(Ipv4Addr::new(1, 1, 1, 1)),
                IpAddr::V6("2606:4700:4700::1111".parse().expect("public v6")),
            ],
        )
        .is_ok());

    // Empty DNS answer returns NetworkTransport.
    let empty_err = snap.validate_resolved_ips(&target, &[]).unwrap_err();
    assert_eq!(empty_err.category, ErrorCategory::NetworkTransport);

    // Loopback opt-in allows 127.0.0.1 and ::1 only on loopback target.
    assert!(!is_disallowed_ip(IpAddr::V4(Ipv4Addr::LOCALHOST), true));
    assert!(!is_disallowed_ip(IpAddr::V6(Ipv6Addr::LOCALHOST), true));
    assert!(is_disallowed_ip(
        IpAddr::V4(Ipv4Addr::new(10, 0, 0, 1)),
        true
    ));
}

#[test]
fn redirects_enforce_hop_limits_per_hop_validation_and_cross_origin_header_stripping() {
    let profile = PermissionProfile::new()
        .allow_https_default_port("first.example.com")
        .expect("first")
        .allow_https_default_port("second.example.com")
        .expect("second")
        .with_max_redirect_hops(2);
    let snap = PermissionSnapshot::capture(profile);
    let sensitive = RedactionConfig::default().sensitive_headers;

    let origin1 = snap
        .validate_url("https://first.example.com/start")
        .expect("origin1");

    // Same-origin redirect keeps sensitive headers.
    let mut same_headers = vec![
        ("Authorization".to_string(), "Bearer tok-1".to_string()),
        ("x-api-key".to_string(), "key-1".to_string()),
        ("x-trace-id".to_string(), "trace-1".to_string()),
    ];
    let same_next = snap
        .validate_redirect(&origin1, "/next", 0, &mut same_headers, &sensitive)
        .expect("same-origin redirect");
    assert_eq!(same_next.origin, origin1.origin);
    assert_eq!(same_headers.len(), 3);

    // Cross-origin redirect strips sensitive headers and preserves non-sensitive headers.
    let mut cross_headers = vec![
        ("Authorization".to_string(), "Bearer tok-2".to_string()),
        ("Proxy-Authorization".to_string(), "Basic abc".to_string()),
        ("Cookie".to_string(), "sid=xyz".to_string()),
        ("x-api-key".to_string(), "key-2".to_string()),
        ("api-key".to_string(), "key-3".to_string()),
        ("x-trace-id".to_string(), "trace-2".to_string()),
    ];
    let cross_next = snap
        .validate_redirect(
            &origin1,
            "https://second.example.com/finish",
            1,
            &mut cross_headers,
            &sensitive,
        )
        .expect("cross-origin allowed");
    assert_eq!(cross_next.origin, "https://second.example.com:443");
    assert_eq!(
        cross_headers,
        vec![("x-trace-id".to_string(), "trace-2".to_string())]
    );

    // Disallowed redirect target fails with PermissionDenial.
    let mut dummy_headers = Vec::new();
    let denied = snap
        .validate_redirect(
            &origin1,
            "https://evil.example.com/steal",
            0,
            &mut dummy_headers,
            &sensitive,
        )
        .unwrap_err();
    assert_eq!(denied.category, ErrorCategory::PermissionDenial);

    // Exceeding max_redirect_hops fails with NetworkTransport.
    let too_many = snap
        .validate_redirect(
            &origin1,
            "https://second.example.com/loop",
            2,
            &mut dummy_headers,
            &sensitive,
        )
        .unwrap_err();
    assert_eq!(too_many.category, ErrorCategory::NetworkTransport);
}

#[test]
fn snapshot_is_isolated_from_post_start_registry_updates_and_ambient_env() {
    let registry = ProviderRegistry::new();

    // Invalid registrations fail cleanly.
    let empty_id = ProviderConfig::new("", [AuthModeKind::ApiKey], PermissionProfile::new());
    assert_eq!(
        registry.register(empty_id).unwrap_err().category,
        ErrorCategory::InvalidRequest
    );
    let empty_modes = ProviderConfig::new("p1", [], PermissionProfile::new());
    assert_eq!(
        registry.register(empty_modes).unwrap_err().category,
        ErrorCategory::InvalidRequest
    );

    let initial_profile = PermissionProfile::new()
        .allow_https_default_port("original.example.com")
        .expect("original")
        .with_env_var("DECLARED_KEY", "secret-val");
    registry
        .register(ProviderConfig::new(
            "provider-a",
            [AuthModeKind::ApiKey],
            initial_profile,
        ))
        .expect("register provider-a");

    let (_modes, snapshot_before, _adapter) =
        registry.snapshot("provider-a").expect("capture snapshot");

    // Mutate registry after snapshot capture.
    let updated_profile = PermissionProfile::new()
        .allow_https_default_port("updated.example.com")
        .expect("updated")
        .with_env_var("NEW_KEY", "new-val");
    registry
        .update(ProviderConfig::new(
            "provider-a",
            [AuthModeKind::BearerToken],
            updated_profile,
        ))
        .expect("update provider-a");

    // Active snapshot keeps original allowlist and env bindings.
    assert!(snapshot_before
        .validate_url("https://original.example.com/v1")
        .is_ok());
    assert_eq!(
        snapshot_before
            .validate_url("https://updated.example.com/v1")
            .unwrap_err()
            .category,
        ErrorCategory::PermissionDenial
    );
    assert_eq!(
        snapshot_before.get_env("DECLARED_KEY").unwrap(),
        "secret-val"
    );
    assert_eq!(
        snapshot_before.get_env("NEW_KEY").unwrap_err().category,
        ErrorCategory::PermissionDenial
    );
    // Ambient OS variables are never exposed.
    assert_eq!(
        snapshot_before.get_env("PATH").unwrap_err().category,
        ErrorCategory::PermissionDenial
    );

    // Updating unknown provider fails with UnknownProvider.
    let unknown_upd = registry
        .update(ProviderConfig::new(
            "missing",
            [AuthModeKind::ApiKey],
            PermissionProfile::new(),
        ))
        .unwrap_err();
    assert_eq!(unknown_upd.category, ErrorCategory::UnknownProvider);

    // Unregistering does not alter active snapshot.
    assert!(registry.unregister("provider-a"));
    assert!(!registry.unregister("provider-a"));
    assert!(snapshot_before
        .validate_url("https://original.example.com/v1")
        .is_ok());
}

proptest! {
    #[test]
    fn prop_private_and_special_ipv4_ranges_always_blocked_including_v4_mapped_v6(
        a in any::<u8>(),
        b in any::<u8>(),
        c in any::<u8>(),
        selector in 0u8..7,
    ) {
        let v4 = match selector {
            0 => Ipv4Addr::new(10, a, b, c),
            1 => Ipv4Addr::new(172, 16 + (a % 16), b, c),
            2 => Ipv4Addr::new(192, 168, b, c),
            3 => Ipv4Addr::new(127, a, b, c),
            4 => Ipv4Addr::new(169, 254, b, c),
            5 => Ipv4Addr::new(100, 64 + (a % 64), b, c),
            _ => Ipv4Addr::new(0, a, b, c),
        };
        prop_assert!(is_disallowed_ip(IpAddr::V4(v4), false));
        prop_assert!(is_disallowed_ip(IpAddr::V6(v4.to_ipv6_mapped()), false));
    }

    #[test]
    fn prop_ipv6_ula_and_link_local_always_blocked(
        is_ula in any::<bool>(),
        low_bits in 0u16..=0x01ff,
        s1 in any::<u16>(),
        s2 in any::<u16>(),
        s3 in any::<u16>(),
        s4 in any::<u16>(),
        s5 in any::<u16>(),
        s6 in any::<u16>(),
        s7 in any::<u16>(),
    ) {
        let s0 = if is_ula {
            0xfc00 | low_bits
        } else {
            0xfe80 | (low_bits & 0x003f)
        };
        let v6 = Ipv6Addr::new(s0, s1, s2, s3, s4, s5, s6, s7);
        prop_assert!(is_disallowed_ip(IpAddr::V6(v6), false));
    }

    #[test]
    fn prop_case_variations_of_ascii_domain_normalize_identically(
        label1 in "[a-zA-Z]{2,10}",
        label2 in "[a-zA-Z]{2,10}",
        port in 1u16..=65_535,
    ) {
        let mixed = format!("{label1}.{label2}.example");
        let lower = mixed.to_ascii_lowercase();
        let allowed = AllowedHost::https(&mixed, port).expect("valid domain");
        prop_assert_eq!(&allowed.host, &lower);

        let profile = PermissionProfile::new()
            .allow_https_host(&lower, port)
            .expect("profile host");
        let snap = PermissionSnapshot::capture(profile);
        let url = format!("https://{}:{port}/v1/test", mixed.to_ascii_uppercase());
        let validated = snap.validate_url(&url).expect("case-insensitive match");
        prop_assert_eq!(validated.canonical_host, lower);
        prop_assert_eq!(validated.port, port);
    }
}
