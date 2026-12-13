use foundation_sandbox::shared::preset_startup::PresetStartup;
use serde_json::{json, Value};

fn manifest(reference: Value) -> Value {
    json!({
        "bind": "0.0.0.0:8080",
        "token_policy": "ingress_bearer",
        "ingress_token_secret": "INGRESS_KEY",
        "model": {
            "kind": "api",
            "provider": "openrouter",
            "api_key_secret": reference,
        },
    })
}

#[test]
fn startup_keeps_the_typed_reference_binding_name() {
    for reference in [
        json!({"kind": "worker_secret", "name": "MODEL_KEY"}),
        json!({"kind": "secrets_store", "binding": "MODEL_KEY"}),
    ] {
        let startup = PresetStartup::read(manifest(reference).to_string().as_bytes())
            .expect("the manifest declares a valid model reference");
        assert_eq!(startup.model.expect("API model").reference, "MODEL_KEY");
        assert_eq!(startup.ingress_secret.as_deref(), Some("INGRESS_KEY"));
    }
}

#[test]
fn startup_rejects_legacy_model_secret_references_without_the_input() {
    let input = manifest(json!("PRIVATE_SENTINEL")).to_string();
    let error = PresetStartup::read(input.as_bytes()).expect_err("legacy string reference");
    assert!(!error.to_string().contains("PRIVATE_SENTINEL"));
}
