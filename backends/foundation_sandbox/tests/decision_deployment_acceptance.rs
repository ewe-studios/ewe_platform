//! Executable acceptance specification for Story 05: deploy decision models
//! across supported hosts with `ewe_sandbox`.
//!
//! User guide:
//! [Deploy decision models with `ewe_sandbox`](../docs/guides/how-to-deploy-decision-models.md).

#![cfg(all(feature = "artifacts", not(target_family = "wasm")))]

pub(crate) mod protocol {
    #[derive(Debug, Clone)]
    pub(crate) struct ManifestValidationObservation {
        pub accepted_count: usize,
        pub all_secrets_preserved: bool,
        pub all_rejected_with_typed_error: bool,
    }

    #[derive(Debug, Clone)]
    pub(crate) struct PlanObservation {
        pub plan_valid: bool,
        pub preserves_existing_bindings: bool,
        pub has_expected_ai_binding: bool,
        pub ai_binding_count: usize,
    }

    pub(crate) trait DecisionDeploymentProtocol {
        fn configure_valid_decision_manifests(&mut self);
        fn configure_invalid_decision_manifests(&mut self);
        fn validate_configured_manifests(&mut self) -> ManifestValidationObservation;
        fn configure_cloudflare_plan(&mut self, ai_binding: Option<&str>);
        fn generate_cloudflare_plan(&mut self) -> PlanObservation;
    }
}

pub(crate) mod dsl {
    use crate::protocol::{
        DecisionDeploymentProtocol, ManifestValidationObservation, PlanObservation,
    };

    pub(crate) struct DecisionDeploymentDsl<'a, D> {
        driver: &'a mut D,
        manifest_obs: Option<ManifestValidationObservation>,
        plan_obs: Option<PlanObservation>,
    }

    impl<'a, D: DecisionDeploymentProtocol> DecisionDeploymentDsl<'a, D> {
        pub(crate) fn new(driver: &'a mut D) -> Self {
            Self {
                driver,
                manifest_obs: None,
                plan_obs: None,
            }
        }

        pub(crate) fn given_an_agent_serve_manifest_declaring_jev_cloudflare_clef_http_cloudflare_clef_binding_qwen_http_and_local_qwen_llamacpp_decision_models(
            &mut self,
        ) {
            self.driver.configure_valid_decision_manifests();
        }

        pub(crate) fn given_an_agent_serve_manifest_with_an_unknown_model_kind_or_missing_required_path_or_secret_for_a_decision_model(
            &mut self,
        ) {
            self.driver.configure_invalid_decision_manifests();
        }

        pub(crate) fn when_preset_startup_reads_and_validates_the_manifest(&mut self) {
            let obs = self.driver.validate_configured_manifests();
            self.manifest_obs = Some(obs);
        }

        pub(crate) fn then_preset_startup_succeeds_and_preserves_every_declared_decision_model_and_required_secret_binding(
            &self,
        ) {
            let obs = self
                .manifest_obs
                .as_ref()
                .expect("manifest validation observation must be recorded");
            assert_eq!(obs.accepted_count, 5);
            assert!(obs.all_secrets_preserved);
        }

        pub(crate) fn then_preset_startup_fails_with_a_typed_validation_error(&self) {
            let obs = self
                .manifest_obs
                .as_ref()
                .expect("manifest validation observation must be recorded");
            assert_eq!(obs.accepted_count, 0);
            assert!(obs.all_rejected_with_typed_error);
        }

        pub(crate) fn given_a_cloudflare_agent_rpc_deployment_configuration_with_an_ai_binding_name_enabled(
            &mut self,
        ) {
            self.driver.configure_cloudflare_plan(Some("AI"));
        }

        pub(crate) fn given_a_cloudflare_agent_rpc_deployment_configuration_with_no_ai_binding_configured(
            &mut self,
        ) {
            self.driver.configure_cloudflare_plan(None);
        }

        pub(crate) fn when_the_deployment_planner_generates_the_cloudflare_worker_plan(&mut self) {
            let obs = self.driver.generate_cloudflare_plan();
            self.plan_obs = Some(obs);
        }

        pub(crate) fn then_the_plan_includes_the_configured_ai_binding_alongside_existing_bindings(
            &self,
        ) {
            let obs = self
                .plan_obs
                .as_ref()
                .expect("plan observation must be recorded");
            assert!(obs.plan_valid);
            assert!(obs.preserves_existing_bindings);
            assert!(obs.has_expected_ai_binding);
            assert_eq!(obs.ai_binding_count, 1);
        }

        pub(crate) fn then_the_plan_contains_no_ai_binding_and_preserves_existing_bindings(&self) {
            let obs = self
                .plan_obs
                .as_ref()
                .expect("plan observation must be recorded");
            assert!(obs.plan_valid);
            assert!(obs.preserves_existing_bindings);
            assert_eq!(obs.ai_binding_count, 0);
        }
    }
}

pub(crate) mod spec {
    use ewe_specs::{scenario, specification, Fixture};

    use crate::dsl::DecisionDeploymentDsl;
    use crate::protocol::DecisionDeploymentProtocol;

    pub(crate) struct DecisionDeploymentSpec<'a, F: Fixture> {
        dsl: DecisionDeploymentDsl<'a, F::ProtocolDriver>,
    }

    #[specification(tests = decision_deployment_cases, fixture)]
    impl<'a, F> DecisionDeploymentSpec<'a, F>
    where
        F: Fixture,
        F::ProtocolDriver: DecisionDeploymentProtocol,
    {
        pub(crate) fn new(fixture: &'a mut F) -> Self {
            Self {
                dsl: DecisionDeploymentDsl::new(fixture.protocol_driver()),
            }
        }

        #[scenario]
        pub fn preset_startup_accepts_jev_cloudflare_clef_qwen_http_and_local_qwen_llamacpp_decision_models(
            &mut self,
        ) {
            self.dsl
                .given_an_agent_serve_manifest_declaring_jev_cloudflare_clef_http_cloudflare_clef_binding_qwen_http_and_local_qwen_llamacpp_decision_models();
            self.dsl
                .when_preset_startup_reads_and_validates_the_manifest();
            self.dsl
                .then_preset_startup_succeeds_and_preserves_every_declared_decision_model_and_required_secret_binding();
        }

        #[scenario]
        pub fn preset_startup_rejects_unsupported_model_kinds_or_missing_required_decision_fields(
            &mut self,
        ) {
            self.dsl
                .given_an_agent_serve_manifest_with_an_unknown_model_kind_or_missing_required_path_or_secret_for_a_decision_model();
            self.dsl
                .when_preset_startup_reads_and_validates_the_manifest();
            self.dsl
                .then_preset_startup_fails_with_a_typed_validation_error();
        }

        #[scenario]
        pub fn cloudflare_agent_rpc_deployment_plan_includes_ai_binding_when_configured(&mut self) {
            self.dsl
                .given_a_cloudflare_agent_rpc_deployment_configuration_with_an_ai_binding_name_enabled();
            self.dsl
                .when_the_deployment_planner_generates_the_cloudflare_worker_plan();
            self.dsl
                .then_the_plan_includes_the_configured_ai_binding_alongside_existing_bindings();
        }

        #[scenario]
        pub fn cloudflare_agent_rpc_deployment_plan_omits_ai_binding_when_not_configured(
            &mut self,
        ) {
            self.dsl
                .given_a_cloudflare_agent_rpc_deployment_configuration_with_no_ai_binding_configured();
            self.dsl
                .when_the_deployment_planner_generates_the_cloudflare_worker_plan();
            self.dsl
                .then_the_plan_contains_no_ai_binding_and_preserves_existing_bindings();
        }
    }

    #[allow(clippy::single_component_path_imports)]
    pub(crate) use decision_deployment_cases;
}

pub(crate) mod fixture {
    use ewe_specs::Fixture;
    use foundation_ai_agentrpc::cloudflare::plan::{agent_rpc_plan, AgentRpcConfig};
    use foundation_deployment_cloudflare::{validate, Binding};
    use foundation_sandbox::shared::error::SandboxError;
    use foundation_sandbox::shared::preset_startup::PresetStartup;
    use serde_json::{json, Value};

    use crate::protocol::{
        DecisionDeploymentProtocol, ManifestValidationObservation, PlanObservation,
    };

    struct ManifestCase {
        payload: Value,
        expected_provider: Option<&'static str>,
        expected_secret: Option<&'static str>,
        expected_extra_secrets: Vec<String>,
    }

    pub(crate) struct NativeDecisionDeploymentDriver {
        valid_cases: Vec<ManifestCase>,
        invalid_payloads: Vec<Value>,
        ai_binding: Option<String>,
    }

    impl NativeDecisionDeploymentDriver {
        pub(crate) fn new() -> Self {
            Self {
                valid_cases: Vec::new(),
                invalid_payloads: Vec::new(),
                ai_binding: None,
            }
        }
    }

    impl DecisionDeploymentProtocol for NativeDecisionDeploymentDriver {
        fn configure_valid_decision_manifests(&mut self) {
            self.invalid_payloads.clear();
            self.valid_cases = vec![
                ManifestCase {
                    payload: json!({
                        "bind": "0.0.0.0:7443",
                        "state_dir": "agent-state",
                        "token_policy": "ingress_bearer",
                        "ingress_token_secret": "INGRESS_KEY",
                        "model": {
                            "kind": "jev",
                            "id": "jev-mini",
                            "api_key_secret": "JEV_API_KEY"
                        }
                    }),
                    expected_provider: Some("jev"),
                    expected_secret: Some("JEV_API_KEY"),
                    expected_extra_secrets: Vec::new(),
                },
                ManifestCase {
                    payload: json!({
                        "bind": "0.0.0.0:7443",
                        "state_dir": "agent-state",
                        "token_policy": "ingress_bearer",
                        "ingress_token_secret": "INGRESS_KEY",
                        "model": {
                            "kind": "workers-ai-clef",
                            "id": "@cf/cloudflare/clef-flash",
                            "account_id_secret": "CF_ACCOUNT_ID",
                            "api_token_secret": "CF_API_TOKEN"
                        }
                    }),
                    expected_provider: Some("workers-ai-clef"),
                    expected_secret: Some("CF_API_TOKEN"),
                    expected_extra_secrets: vec!["CF_ACCOUNT_ID".into()],
                },
                ManifestCase {
                    payload: json!({
                        "bind": "0.0.0.0:7443",
                        "state_dir": "agent-state",
                        "token_policy": "ingress_bearer",
                        "ingress_token_secret": "INGRESS_KEY",
                        "model": {
                            "kind": "workers-ai-clef-binding",
                            "id": "@cf/cloudflare/clef-flash",
                            "binding": "AI"
                        }
                    }),
                    expected_provider: None,
                    expected_secret: None,
                    expected_extra_secrets: Vec::new(),
                },
                ManifestCase {
                    payload: json!({
                        "bind": "0.0.0.0:7443",
                        "state_dir": "agent-state",
                        "token_policy": "ingress_bearer",
                        "ingress_token_secret": "INGRESS_KEY",
                        "model": {
                            "kind": "qwen-jev",
                            "id": "qwen-decision-local",
                            "base_url": "http://127.0.0.1:8081",
                            "endpoint_path": "/v1/decisions",
                            "api_key_secret": "QWEN_API_KEY"
                        }
                    }),
                    expected_provider: Some("qwen-jev"),
                    expected_secret: Some("QWEN_API_KEY"),
                    expected_extra_secrets: Vec::new(),
                },
                ManifestCase {
                    payload: json!({
                        "bind": "0.0.0.0:7443",
                        "state_dir": "agent-state",
                        "token_policy": "ingress_bearer",
                        "ingress_token_secret": "INGRESS_KEY",
                        "model": {
                            "kind": "llamacpp-decision",
                            "id": "qwen-decision-gguf",
                            "path": "/models/qwen-decision.gguf",
                            "vision_enabled": false
                        }
                    }),
                    expected_provider: None,
                    expected_secret: None,
                    expected_extra_secrets: Vec::new(),
                },
            ];
        }

        fn configure_invalid_decision_manifests(&mut self) {
            self.valid_cases.clear();
            self.invalid_payloads = vec![
                json!({
                    "bind": "0.0.0.0:7443",
                    "token_policy": "ingress_bearer",
                    "ingress_token_secret": "INGRESS_KEY",
                    "model": {
                        "kind": "unknown-decision-kind",
                        "id": "bad"
                    }
                }),
                json!({
                    "bind": "0.0.0.0:7443",
                    "token_policy": "ingress_bearer",
                    "ingress_token_secret": "INGRESS_KEY",
                    "model": {
                        "kind": "jev",
                        "id": "jev-mini"
                    }
                }),
                json!({
                    "bind": "0.0.0.0:7443",
                    "token_policy": "ingress_bearer",
                    "ingress_token_secret": "INGRESS_KEY",
                    "model": {
                        "kind": "workers-ai-clef",
                        "id": "@cf/qwen/qwen2.5-7b-instruct",
                        "account_id_secret": "CF_ACCOUNT_ID"
                    }
                }),
                json!({
                    "bind": "0.0.0.0:7443",
                    "token_policy": "ingress_bearer",
                    "ingress_token_secret": "INGRESS_KEY",
                    "model": {
                        "kind": "qwen-jev",
                        "id": "qwen-decision-local"
                    }
                }),
                json!({
                    "bind": "0.0.0.0:7443",
                    "token_policy": "ingress_bearer",
                    "ingress_token_secret": "INGRESS_KEY",
                    "model": {
                        "kind": "llamacpp-decision",
                        "id": "qwen-decision-gguf"
                    }
                }),
            ];
        }

        fn validate_configured_manifests(&mut self) -> ManifestValidationObservation {
            let mut accepted_count = 0usize;
            let mut all_secrets_preserved = !self.valid_cases.is_empty();
            for case in &self.valid_cases {
                let raw = case.payload.to_string();
                if let Ok(startup) = PresetStartup::read(raw.as_bytes()) {
                    accepted_count += 1;
                    let provider_matches =
                        startup.model.as_ref().map(|scope| scope.provider.as_str())
                            == case.expected_provider;
                    let secret_matches =
                        startup.model.as_ref().map(|scope| scope.reference.as_str())
                            == case.expected_secret;
                    let extra_matches = startup.extra_model_secrets == case.expected_extra_secrets;
                    let ingress_matches = startup.ingress_secret.as_deref() == Some("INGRESS_KEY");
                    if !(provider_matches && secret_matches && extra_matches && ingress_matches) {
                        all_secrets_preserved = false;
                    }
                } else {
                    all_secrets_preserved = false;
                }
            }

            let mut all_rejected_with_typed_error = !self.invalid_payloads.is_empty();
            for payload in &self.invalid_payloads {
                let raw = payload.to_string();
                match PresetStartup::read(raw.as_bytes()) {
                    Err(err) => {
                        if !matches!(err.current_context(), SandboxError::InvalidSpec { .. }) {
                            all_rejected_with_typed_error = false;
                        }
                    }
                    Ok(_) => {
                        all_rejected_with_typed_error = false;
                    }
                }
            }
            ManifestValidationObservation {
                accepted_count,
                all_secrets_preserved,
                all_rejected_with_typed_error,
            }
        }

        fn configure_cloudflare_plan(&mut self, ai_binding: Option<&str>) {
            self.ai_binding = ai_binding.map(str::to_owned);
        }

        fn generate_cloudflare_plan(&mut self) -> PlanObservation {
            let mut config = AgentRpcConfig::new("cf-agent-rpc", "build/worker/shim.mjs");
            config.database_id = Some("db-decision-01".into());
            config.archive_bucket = Some("decision-archive".into());
            if let Some(name) = self.ai_binding.clone() {
                config = config.with_ai_binding(name);
            }
            let plan = agent_rpc_plan(&config).expect("valid Cloudflare agent_rpc deployment plan");

            let plan_valid = validate(&plan).is_ok();
            let has_durable_object_binding = plan
                .bindings
                .iter()
                .any(|binding| matches!(binding, Binding::DurableObject { .. }));
            let has_database_binding = plan
                .bindings
                .iter()
                .any(|binding| matches!(binding, Binding::D1 { .. }));
            let has_archive_binding = plan
                .bindings
                .iter()
                .any(|binding| matches!(binding, Binding::R2 { .. }));
            let preserves_existing_bindings =
                has_durable_object_binding && has_database_binding && has_archive_binding;
            let ai_binding_count = plan
                .bindings
                .iter()
                .filter(|binding| matches!(binding, Binding::Ai { .. }))
                .count();
            let ai_binding_name = plan.bindings.iter().find_map(|binding| match binding {
                Binding::Ai { name } => Some(name.clone()),
                _ => None,
            });
            let has_expected_ai_binding = ai_binding_name.as_deref() == Some("AI");

            PlanObservation {
                plan_valid,
                preserves_existing_bindings,
                has_expected_ai_binding,
                ai_binding_count,
            }
        }
    }

    pub(crate) struct NativeDecisionDeploymentFixture {
        driver: NativeDecisionDeploymentDriver,
    }

    impl Fixture for NativeDecisionDeploymentFixture {
        type ProtocolDriver = NativeDecisionDeploymentDriver;

        fn setup() -> Self {
            Self {
                driver: NativeDecisionDeploymentDriver::new(),
            }
        }

        fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
            &mut self.driver
        }

        fn shutdown(self) {}
    }
}

use ewe_specs::Fixture;
use fixture::NativeDecisionDeploymentFixture;
use spec::{decision_deployment_cases, DecisionDeploymentSpec};

decision_deployment_cases!(native, NativeDecisionDeploymentFixture);

#[test]
fn preset_startup_and_serve_manifest_accept_same_decision_manifests() {
    use foundation_ai_agentrpc::cli::serve::ServeManifest;
    use foundation_sandbox::shared::preset_startup::PresetStartup;
    use serde_json::json;

    let valid_manifests = [
        json!({
            "bind": "0.0.0.0:7443",
            "state_dir": "agent-state",
            "token_policy": "ingress_bearer",
            "ingress_token_secret": "INGRESS_KEY",
            "model": {
                "kind": "jev",
                "id": "jev-mini",
                "api_key_secret": "JEV_API_KEY"
            }
        }),
        json!({
            "bind": "0.0.0.0:7443",
            "state_dir": "agent-state",
            "token_policy": "ingress_bearer",
            "ingress_token_secret": "INGRESS_KEY",
            "model": {
                "kind": "workers-ai-clef",
                "id": "@cf/cloudflare/clef-flash",
                "account_id_secret": "CF_ACCOUNT_ID",
                "api_token_secret": "CF_API_TOKEN"
            }
        }),
        json!({
            "bind": "0.0.0.0:7443",
            "state_dir": "agent-state",
            "token_policy": "ingress_bearer",
            "ingress_token_secret": "INGRESS_KEY",
            "model": {
                "kind": "workers-ai-clef-binding",
                "id": "@cf/cloudflare/clef-flash",
                "binding": "AI"
            }
        }),
        json!({
            "bind": "0.0.0.0:7443",
            "state_dir": "agent-state",
            "token_policy": "ingress_bearer",
            "ingress_token_secret": "INGRESS_KEY",
            "model": {
                "kind": "qwen-jev",
                "id": "qwen-decision-local",
                "base_url": "http://127.0.0.1:8081",
                "endpoint_path": "/v1/decisions",
                "api_key_secret": "QWEN_API_KEY"
            }
        }),
        json!({
            "bind": "0.0.0.0:7443",
            "state_dir": "agent-state",
            "token_policy": "ingress_bearer",
            "ingress_token_secret": "INGRESS_KEY",
            "model": {
                "kind": "llamacpp-decision",
                "id": "qwen-decision-gguf",
                "path": "/models/qwen-decision.gguf",
                "vision_enabled": false
            }
        }),
    ];

    for manifest in &valid_manifests {
        let raw = manifest.to_string();
        assert!(
            PresetStartup::read(raw.as_bytes()).is_ok(),
            "PresetStartup must accept valid manifest: {raw}"
        );
        assert!(
            serde_json::from_str::<ServeManifest>(&raw).is_ok(),
            "ServeManifest must accept valid manifest: {raw}"
        );
    }
}

#[test]
fn preset_startup_rejects_unknown_irrelevant_typed_and_duplicate_decision_fields() {
    use foundation_sandbox::shared::preset_startup::PresetStartup;
    use serde_json::json;

    let rejected_manifests = [
        // Unknown top-level field
        json!({
            "bind": "0.0.0.0:7443",
            "state_dir": "agent-state",
            "token_policy": "ingress_bearer",
            "ingress_token_secret": "INGRESS_KEY",
            "unexpected_top_level": true,
            "model": {
                "kind": "jev",
                "id": "jev-mini",
                "api_key_secret": "JEV_API_KEY"
            }
        }),
        // Typed SecretRef object on decision model (ServeManifest rejects this)
        json!({
            "bind": "0.0.0.0:7443",
            "state_dir": "agent-state",
            "token_policy": "ingress_bearer",
            "ingress_token_secret": "INGRESS_KEY",
            "model": {
                "kind": "jev",
                "id": "jev-mini",
                "api_key_secret": {"kind": "worker_secret", "name": "JEV_API_KEY"}
            }
        }),
        // Irrelevant field on workers-ai-clef-binding
        json!({
            "bind": "0.0.0.0:7443",
            "state_dir": "agent-state",
            "token_policy": "ingress_bearer",
            "ingress_token_secret": "INGRESS_KEY",
            "model": {
                "kind": "workers-ai-clef-binding",
                "id": "@cf/cloudflare/clef-flash",
                "binding": "AI",
                "base_url": "https://example.invalid"
            }
        }),
        // Irrelevant field on llamacpp-decision
        json!({
            "bind": "0.0.0.0:7443",
            "state_dir": "agent-state",
            "token_policy": "ingress_bearer",
            "ingress_token_secret": "INGRESS_KEY",
            "model": {
                "kind": "llamacpp-decision",
                "id": "qwen-decision-gguf",
                "path": "/models/qwen-decision.gguf",
                "binding": "AI"
            }
        }),
        // Irrelevant field on jev
        json!({
            "bind": "0.0.0.0:7443",
            "state_dir": "agent-state",
            "token_policy": "ingress_bearer",
            "ingress_token_secret": "INGRESS_KEY",
            "model": {
                "kind": "jev",
                "id": "jev-mini",
                "api_key_secret": "JEV_API_KEY",
                "vision_enabled": true
            }
        }),
        // Identical account_id_secret and api_token_secret on workers-ai-clef
        json!({
            "bind": "0.0.0.0:7443",
            "state_dir": "agent-state",
            "token_policy": "ingress_bearer",
            "ingress_token_secret": "INGRESS_KEY",
            "model": {
                "kind": "workers-ai-clef",
                "id": "@cf/cloudflare/clef-flash",
                "account_id_secret": "SAME_SECRET",
                "api_token_secret": "SAME_SECRET"
            }
        }),
    ];

    for manifest in &rejected_manifests {
        let raw = manifest.to_string();
        assert!(
            PresetStartup::read(raw.as_bytes()).is_err(),
            "PresetStartup must reject invalid manifest: {raw}"
        );
    }
}

#[cfg(all(unix, feature = "workload-delivery"))]
#[foundation_core::valtron::valtron_test]
async fn workers_ai_clef_two_secret_injection_and_grant_verification_work_end_to_end() {
    use std::os::unix::fs::PermissionsExt;

    use foundation_context::Ctx;
    use foundation_nativeapis::native::vfs::NativeFs;
    use foundation_sandbox::native::workload_receive::{
        resolve_preset_environment, WorkloadStartupSecrets,
    };
    use foundation_sandbox::shared::error::SandboxError;
    use foundation_sandbox::shared::ids::SlaveName;
    use foundation_sandbox::shared::preset_startup::PresetStartup;
    use serde_json::json;

    let manifest = json!({
        "bind": "0.0.0.0:7443",
        "state_dir": "agent-state",
        "token_policy": "ingress_bearer",
        "ingress_token_secret": "INGRESS_KEY",
        "model": {
            "kind": "workers-ai-clef",
            "id": "@cf/cloudflare/clef-flash",
            "account_id_secret": "CF_ACCOUNT_ID",
            "api_token_secret": "CF_API_TOKEN"
        }
    });
    let startup = PresetStartup::read(manifest.to_string().as_bytes())
        .expect("workers-ai-clef manifest parses");
    assert_eq!(startup.extra_model_secrets, vec!["CF_ACCOUNT_ID"]);

    let temp = tempfile::tempdir().expect("tempdir");
    let presets_dir = temp.path().join("workload-presets");
    let secrets_dir = presets_dir.join("secrets");
    std::fs::create_dir_all(&secrets_dir).expect("create secrets dir");
    std::fs::set_permissions(&presets_dir, std::fs::Permissions::from_mode(0o700))
        .expect("chmod presets dir");
    std::fs::set_permissions(&secrets_dir, std::fs::Permissions::from_mode(0o700))
        .expect("chmod secrets dir");

    for (name, value) in [
        ("CF_ACCOUNT_ID", "acct-clef-01"),
        ("CF_API_TOKEN", "tok-clef-secret"),
        ("INGRESS_KEY", "ingress-bearer-01"),
    ] {
        let path = secrets_dir.join(name);
        std::fs::write(&path, value).expect("write secret file");
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))
            .expect("chmod secret file");
    }

    let grants = json!([{
        "name": "clef-agent",
        "model": {
            "provider": "workers-ai-clef",
            "base_url": null,
            "reference": "CF_API_TOKEN"
        },
        "extra_model_secrets": ["CF_ACCOUNT_ID"],
        "ingress_secret": "INGRESS_KEY"
    }]);
    let grants_path = presets_dir.join("grants.json");
    std::fs::write(&grants_path, grants.to_string()).expect("write grants.json");
    std::fs::set_permissions(&grants_path, std::fs::Permissions::from_mode(0o600))
        .expect("chmod grants.json");

    let ctx = Ctx::host();
    ctx.store(WorkloadStartupSecrets::project_files(
        NativeFs::for_host(temp.path()).expect("host fs"),
        temp.path().to_path_buf(),
        4096,
    ));

    let workload: SlaveName = "clef-agent".parse().expect("valid slave name");
    let env_vars = resolve_preset_environment(&ctx, workload.clone(), Some(&startup))
        .await
        .expect("two-secret workers-ai-clef environment resolves");
    assert_eq!(
        env_vars,
        vec![
            ("CF_API_TOKEN".to_string(), "tok-clef-secret".to_string()),
            ("CF_ACCOUNT_ID".to_string(), "acct-clef-01".to_string()),
            ("INGRESS_KEY".to_string(), "ingress-bearer-01".to_string()),
        ]
    );

    // Tamper with grants.json by dropping extra_model_secrets and verify rejection.
    let bad_grants = json!([{
        "name": "clef-agent",
        "model": {
            "provider": "workers-ai-clef",
            "base_url": null,
            "reference": "CF_API_TOKEN"
        },
        "extra_model_secrets": [],
        "ingress_secret": "INGRESS_KEY"
    }]);
    std::fs::write(&grants_path, bad_grants.to_string()).expect("write tampered grants.json");
    let err = resolve_preset_environment(&ctx, workload, Some(&startup))
        .await
        .expect_err("mismatched extra_model_secrets grant must be rejected");
    assert!(matches!(err.current_context(), SandboxError::Unauthorized));
}
