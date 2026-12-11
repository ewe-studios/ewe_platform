//! Manifest view tests (spec 82 feature 01, T2).
//!
//! The canonical fixtures are the spec 78 copies in `tests/fixtures/manifest`;
//! `foundation-ci manifest-contract --check-copies` keeps them byte-identical.

mod support;

use foundation_registrar::manifest::ManifestView;
use foundation_registrar::RegistrarError;

fn fixture(relative: &str) -> String {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/manifest")
        .join(relative);
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

#[test]
fn the_complete_fixture_parses_the_proxy_and_probes() {
    let manifest = ManifestView::parse(&fixture("valid/complete.json")).expect("valid manifest");
    assert_eq!(manifest.manifest_version, 1);
    assert_eq!(manifest.entries.len(), 3);

    let agent = manifest.entry("agent-rpc").expect("agent-rpc");
    let proxy = agent.proxy.as_ref().expect("the proxy block");
    assert_eq!(proxy.service, "agents");
    assert_eq!(proxy.port, 7443);
    assert_eq!(proxy.protocol, "grpc");
    assert_eq!(proxy.route.host, "agents.example.com");
    assert_eq!(proxy.path_prefix(), "/");
    let probes = agent.probes.as_ref().expect("the probes block");
    assert_eq!(
        probes.startup.as_ref().expect("startup").period_secs,
        Some(2)
    );
    assert_eq!(
        probes.liveness.as_ref().expect("liveness").period_secs,
        Some(10)
    );
    assert_eq!(
        probes.readiness.as_ref().expect("readiness").check.kind(),
        "http"
    );

    // An entry without a proxy block is not registered.
    let ripgrep = manifest.entry("ripgrep").expect("ripgrep");
    assert!(ripgrep.proxy.is_none());
    assert_eq!(ripgrep.deploy.kind, "none");

    let vector = manifest.entry("vector-db").expect("vector-db");
    assert_eq!(vector.deploy.kind, "docker");
}

#[test]
fn the_marks_fixture_maps_a_unit_to_an_entry() {
    let manifest = ManifestView::parse(&fixture("valid/marks.json")).expect("marks");
    let agent = manifest.entry("agent-rpc").expect("agent-rpc");
    assert_eq!(agent.version, "0.4.0");
    assert_eq!(agent.proxy.as_ref().expect("proxy").port, 7443);
}

#[test]
fn an_unknown_field_is_ignored() {
    let manifest = ManifestView::parse(&fixture("valid/unknown-field.json"))
        .expect("an unknown field is ignored");
    assert_eq!(manifest.entries.len(), 1);
}

#[test]
fn an_empty_manifest_registers_nothing() {
    let manifest = ManifestView::parse(&fixture("valid/empty.json")).expect("empty");
    assert_eq!(manifest.entries.len(), 0);
    assert_eq!(manifest.watched(&[]).count(), 0);
}

#[test]
fn an_unsupported_version_is_refused() {
    let error = ManifestView::parse(r#"{"manifest_version":3,"entries":[]}"#)
        .expect_err("version 3 is refused");
    assert_eq!(
        error,
        RegistrarError::UnsupportedManifestVersion {
            found: 3,
            supported: 2
        }
    );
}

#[test]
fn a_duplicate_name_is_refused_at_its_path() {
    let error =
        ManifestView::parse(&fixture("invalid/v5-duplicate-name.json")).expect_err("duplicate");
    let text = error.to_string();
    assert!(
        text.contains("/entries/1/name"),
        "the error names the second name: {text}"
    );
}

#[test]
fn an_unknown_source_kind_is_refused_at_its_path() {
    let error =
        ManifestView::parse(&fixture("invalid/v6-unknown-kind.json")).expect_err("unknown kind");
    let text = error.to_string();
    assert!(
        text.contains("/entries/0/source/kind"),
        "the error names the source kind path: {text}"
    );
    assert!(
        text.contains("unknown kind"),
        "the error says unknown: {text}"
    );
}

#[test]
fn a_bad_probe_kind_fails_with_the_entry_named() {
    let text = serde_json::json!({
        "manifest_version": 1,
        "entries": [{
            "name": "agent-rpc",
            "version": "1",
            "source": { "kind": "url" },
            "deploy": { "kind": "systemd" },
            "probes": { "readiness": { "kind": "carrier-pigeon", "port": 1 } }
        }]
    })
    .to_string();
    let error = ManifestView::parse(&text).expect_err("unknown probe kind");
    let message = error.to_string();
    assert!(
        message.contains("entry agent-rpc"),
        "the entry name is in the error: {message}"
    );
    assert!(message.contains("carrier-pigeon"), "{message}");
}

#[test]
fn an_unknown_protocol_is_refused() {
    let text = serde_json::json!({
        "manifest_version": 1,
        "entries": [{
            "name": "agent-rpc",
            "version": "1",
            "source": { "kind": "url" },
            "deploy": { "kind": "systemd" },
            "proxy": {
                "service": "agents",
                "route": { "host": "agents.example.com" },
                "port": 7443,
                "protocol": "quic-ish"
            }
        }]
    })
    .to_string();
    let error = ManifestView::parse(&text).expect_err("unknown protocol");
    assert!(error.to_string().contains("/proxy/protocol"));
}

#[test]
fn service_manifest_loads_in_both_formats_and_prefers_toml() {
    use foundation_infracore::manifest::ManifestFormat;

    let json = r#"{
        "manifest_version": 2,
        "entries": [{
            "name": "agents",
            "version": "1.0",
            "source": {"kind": "url"},
            "deploy": {"kind": "none"},
            "services": [{
                "name": "models",
                "command": ["/usr/local/bin/ai_agentrpc", "serve"],
                "endpoints": [{"kind": "tcp", "address": "127.0.0.1:8080"}],
                "readiness": {"tcp": "127.0.0.1:8080", "every": "250ms"}
            }]
        }]
    }"#;
    let toml = r#"
        manifest_version = 2
        [[entries]]
        name = "agents"
        version = "1.0"
        source.kind = "url"
        deploy.kind = "none"
        [[entries.services]]
        name = "models"
        command = ["/usr/local/bin/ai_agentrpc", "serve"]
        endpoints = [{kind = "tcp", address = "127.0.0.1:8080"}]
        readiness = {tcp = "127.0.0.1:8080", every = "250ms"}
    "#;
    let expected = ManifestView::parse(json).expect("the JSON manifest parses");
    let actual = ManifestView::parse_with_format(toml, ManifestFormat::Toml)
        .expect("the TOML manifest parses");
    assert_eq!(actual, expected);

    let directory = tempfile::tempdir().expect("manifest directory");
    let preferred = directory.path().join("manifest.toml");
    let fallback = directory.path().join("manifest.json");
    std::fs::write(&fallback, json).expect("write the fallback");
    assert_eq!(
        ManifestView::parse_file(&preferred, 4096).expect("read JSON"),
        expected
    );
    std::fs::write(&fallback, "{}").expect("replace the fallback");
    std::fs::write(&preferred, toml).expect("write the preferred file");
    assert_eq!(
        ManifestView::parse_file(&preferred, 4096).expect("read TOML"),
        expected
    );
}

#[test]
fn service_manifest_reports_an_invalid_endpoint_at_its_path() {
    let manifest = r#"
        manifest_version = 2
        [[entries]]
        name = "agents"
        version = "1.0"
        source.kind = "url"
        deploy.kind = "none"
        [[entries.services]]
        name = "models"
        command = ["/usr/local/bin/ai_agentrpc", "serve"]
        endpoints = [{kind = "udp", address = "127.0.0.1:8080"}]
    "#;
    let error = ManifestView::parse_with_format(
        manifest,
        foundation_infracore::manifest::ManifestFormat::Toml,
    )
    .expect_err("unsupported endpoint");
    assert!(error
        .to_string()
        .contains("/entries/0/services/0/endpoints/0/kind"));
}

#[test]
fn service_manifest_refuses_missing_and_duplicate_service_fields() {
    let entry = |services| {
        serde_json::json!({
            "manifest_version": 2,
            "entries": [{
                "name": "agents",
                "version": "1.0.0",
                "source": {"kind": "cargo"},
                "deploy": {"kind": "none"},
                "services": services,
            }],
        })
    };
    let cases = [
        (
            entry(vec![serde_json::json!({"name": "model"})]),
            "/entries/0/services/0/command",
        ),
        (
            entry(vec![
                serde_json::json!({"name": "model", "command": ["serve"]}),
                serde_json::json!({"name": "model", "command": ["serve"]}),
            ]),
            "/entries/0/services/1/name",
        ),
    ];
    for (value, path) in cases {
        let error = ManifestView::parse(&value.to_string()).expect_err("invalid service");
        assert!(error.to_string().contains(path), "{error}");
    }
}

use proptest::prelude::*;

proptest! {
    #![proptest_config(ProptestConfig {
        rng_seed: proptest::test_runner::RngSeed::Fixed(
            include_str!("fixtures/supervisor-seed.txt").trim().parse().expect("test seed")
        ),
        ..ProptestConfig::default()
    })]

    #[test]
    fn generated_service_views_match_in_json_and_toml(
        port in 1_u16..=65_535,
        check_period in 1_u64..6000,
        failures in 1_u16..100,
    ) {
        use foundation_infracore::manifest::ManifestFormat;

        let address = format!("127.0.0.1:{port}");
        let every = format!("{check_period}ms");
        let toml = format!(r#"
            manifest_version = 2
            [[entries]]
            name = "agents"
            version = "1.0.0"
            source.kind = "cargo"
            deploy.kind = "none"
            [[entries.services]]
            name = "model"
            command = ["serve"]
            endpoints = [{{kind = "tcp", address = "{address}"}}]
            startup = {{tcp = "{address}", every = "{every}", failures = {failures}}}
        "#);
        let normalized = foundation_infracore::manifest::parse(&toml, ManifestFormat::Toml)
            .expect("the generated TOML parses");
        let actual = ManifestView::parse(&normalized.to_string()).expect("the generated JSON parses");
        let expected = ManifestView::parse_with_format(&toml, ManifestFormat::Toml)
            .expect("the generated TOML view parses");
        prop_assert_eq!(actual, expected);
    }
}
