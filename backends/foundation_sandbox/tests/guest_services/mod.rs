//! Validate the public guest service manifest.
use foundation_sandbox::shared::services::{GuestServiceManifest, RestartPolicy};

const MANIFEST: &str = include_str!("../../../../examples/cf-sandbox-demo/guest-services.json");

#[test]
fn reads_the_demo_route_and_restart_policy() {
    let manifest = GuestServiceManifest::parse_json(MANIFEST).expect("valid demo manifest");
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
