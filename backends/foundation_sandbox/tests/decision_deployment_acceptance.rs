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
    use std::path::PathBuf;

    use ewe_specs::Fixture;
    use foundation_deployment_cloudflare::{
        validate, Binding, DeploymentPlan, DoMigration, WorkerDeployment,
    };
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
                        "token_policy": "ingress_bearer",
                        "ingress_token_secret": "INGRESS_KEY",
                        "model": {
                            "kind": "workers-ai-clef",
                            "id": "@cf/qwen/qwen2.5-7b-instruct",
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
                        "token_policy": "ingress_bearer",
                        "ingress_token_secret": "INGRESS_KEY",
                        "model": {
                            "kind": "workers-ai-clef-binding",
                            "id": "@cf/qwen/qwen2.5-7b-instruct",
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
            let mut bindings = vec![
                Binding::DurableObject {
                    name: "AGENT_INSTANCES".into(),
                    class_name: "AgentInstance".into(),
                },
                Binding::D1 {
                    name: "AGENT_RPC_DB".into(),
                    database_id: "db-decision-01".into(),
                },
                Binding::R2 {
                    name: "AGENT_RPC_ARCHIVE".into(),
                    bucket_name: "decision-archive".into(),
                },
            ];
            if let Some(name) = self.ai_binding.clone() {
                bindings.push(Binding::Ai { name });
            }

            let plan = DeploymentPlan {
                worker: WorkerDeployment {
                    name: "cf-agent-rpc".into(),
                    main: PathBuf::from("build/worker/shim.mjs"),
                    compatibility_date: "2025-09-01".into(),
                    cpu_ms: None,
                },
                bindings,
                migrations: vec![DoMigration {
                    tag: "v1".into(),
                    new_sqlite_classes: vec!["AgentInstance".into()],
                    renamed_classes: Vec::new(),
                }],
                containers: Vec::new(),
                routes: Vec::new(),
                secrets: Vec::new(),
            };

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
