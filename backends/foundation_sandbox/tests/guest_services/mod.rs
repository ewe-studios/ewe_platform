//! Validate the public guest service manifest.
use std::time::Duration;

use foundation_sandbox::shared::services::{GuestServiceManifest, RestartPolicy};

const MANIFEST: &str = include_str!("../../../../examples/cf-sandbox-demo/guest-services.json");

#[test]
fn reads_the_demo_route_and_restart_policy() {
    let manifest = GuestServiceManifest::parse_json(MANIFEST).expect("valid demo manifest");
    assert_eq!(manifest.response_head_timeout(), Duration::from_secs(60));
    let services: Vec<_> = manifest.services().collect();
    assert_eq!(services.len(), 1);
    let service = services[0];
    assert_eq!(service.name(), "local-model");
    assert_eq!(service.endpoint().unwrap().to_string(), "127.0.0.1:7443");
    assert_eq!(service.restart(), RestartPolicy::OnFailure);
    assert_eq!(service.rpc_paths().len(), 3);
    assert!(service
        .rpc_paths()
        .iter()
        .any(|path| path == "/ewe.agent_rpc.v1.AgentService/ChatStream"));
}

#[test]
fn rejects_external_endpoints_and_ambiguous_routes() {
    for (original, replacement) in [
        ("127.0.0.1:7443", "0.0.0.0:7443"),
        ("127.0.0.1:7443", "127.0.0.1:0"),
        ("/usr/local/bin/ai_agentrpc", "./ai_agentrpc"),
        ("GetCapabilities", "ChatStream"),
        ("GetCapabilities", "GetCapabilities?test"),
    ] {
        assert!(
            GuestServiceManifest::parse_json(&MANIFEST.replace(original, replacement)).is_err()
        );
    }
}

#[test]
fn reads_the_configured_response_head_timeout() {
    let manifest = MANIFEST.replace(
        r#""manifest_version": 2,"#,
        r#""manifest_version": 2, "response_head_timeout_ms": 2000,"#,
    );
    let parsed = GuestServiceManifest::parse_json(&manifest).expect("valid timeout");
    assert_eq!(parsed.response_head_timeout(), Duration::from_secs(2));
    assert!(GuestServiceManifest::parse_json(&manifest.replace("2000", "0")).is_err());
}
