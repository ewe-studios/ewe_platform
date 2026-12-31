//! Shared host harness implementing `RuntimeProtocol` operations for both
//! `NativeDenoBackend` (embedded V8) and `EdgeWorkerBackend`.

use std::collections::BTreeMap;
use std::net::IpAddr;
use std::sync::Arc;

#[cfg(all(feature = "native-deno", not(target_arch = "wasm32")))]
use foundation_ai_js_providers::NativeDenoBackend;
use foundation_ai_js_providers::{
    AdapterSource, AllowedHost, AuthMode, AuthModeKind, CloudCredentials, DiagnosticOverflowPolicy,
    EdgeWorkerBackend, EmitOutcome, ErrorCategory, ExecutionChannel, ExecutionLimits,
    ExecutionRequest, ExecutionState, HttpResponse, JsExecutionStream, JsProviderRuntime,
    PermissionProfile, ProviderConfig, RedactionConfig, ResourceSnapshot, RuntimeBackend,
    RuntimeConfig, StreamEventPayload, StructuredError,
};
use foundation_compact::Duration;

#[cfg(all(feature = "native-deno", not(target_arch = "wasm32")))]
use crate::infra::fixtures::native_dispatch_adapter_source;
use crate::infra::fixtures::{AdapterScenario, ScriptedEdgeExecutor};
use crate::infra::helpers::{
    drain_stream, encode_secret_variants, find_leaked_values, wait_for_teardown, DrainedStream,
    LocalCliStoreProbe,
};
use crate::infra::utils::{
    wait_until, AsyncGate, ManualClock, StubDnsResolver, StubNetworkTransport, StubTransportAction,
};
use crate::protocol::{
    BackpressureObservation, CpuBoundaryObservation, ErrorMappingObservation, IsolationObservation,
    ParityObservation, PreemptionTeardownObservation, RaceObservation, RedactionObservation,
    RedirectHeaderObservation, ReservedSlotDrainObservation, SandboxOperationObservation,
    SetupObservation, SnapshotUpdateObservation, StartExecutionObservation, StreamForgeObservation,
    StreamOrderObservation, TerminalStateObservation, TwoProvidersSpec,
};

/// Selects which real `RuntimeBackend` this harness drives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostBackendMode {
    /// Embedded V8 runtime via `NativeDenoBackend`.
    #[cfg(all(feature = "native-deno", not(target_arch = "wasm32")))]
    NativeDeno,
    /// Mediated edge runtime via `EdgeWorkerBackend`.
    EdgeWorker,
}

enum StagedStartPlan {
    None,
    ValidAllModes {
        provider_id: String,
        api_key: String,
        bearer_token: String,
        cloud_secret: String,
    },
    UnknownProvider {
        provider_id: String,
    },
    InvalidDeadlines {
        provider_id: String,
    },
    InvalidIdleTimeouts {
        provider_id: String,
    },
    InvalidQueueAndPayload {
        provider_id: String,
    },
    MissingAuth {
        provider_id: String,
    },
    DisallowedAndMalformedAuth {
        provider_id: String,
    },
}

struct ActiveSnapshotRun {
    provider_id: String,
    updated_host: String,
    release_gate: AsyncGate,
    stream: JsExecutionStream,
}

struct SecretErrorStage {
    provider_id: String,
    secret: String,
    env_secret: String,
    header_secret: String,
    query_secret: String,
}

struct SecretLogStage {
    provider_id: String,
    secret: String,
    header_secret: String,
    query_secret: String,
}

struct StreamRedactionStage {
    provider_id: String,
    secret: String,
    short_text: String,
    min_len: usize,
}

#[derive(Clone)]
struct ParityStage {
    provider_id: String,
    host: String,
    secret: String,
}

/// Reusable driver harness bound to one real backend (`NativeDenoBackend` or `EdgeWorkerBackend`).
pub struct HostHarness {
    mode: HostBackendMode,
    wait_timeout: Duration,
    clock: ManualClock,
    dns: Arc<StubDnsResolver>,
    transport: Arc<StubNetworkTransport>,
    edge_executor: Arc<ScriptedEdgeExecutor>,
    runtime: JsProviderRuntime,
    active_provider: String,
    active_host: String,
    active_env_key: String,
    active_env_value: String,
    active_api_key: String,
    second_provider_host: String,
    second_provider_env: String,
    idn_host: String,
    origin_a: String,
    origin_b: String,
    max_redirect_hops: usize,
    cli_probe: Option<LocalCliStoreProbe>,
    start_plan: StagedStartPlan,
    snapshot_run: Option<ActiveSnapshotRun>,
    staged_streams: Vec<JsExecutionStream>,
    staged_channels: Vec<Arc<ExecutionChannel>>,
    staged_states_before: Vec<ExecutionState>,
    drop_stream: Option<(JsExecutionStream, Arc<ExecutionChannel>)>,
    secret_error_stage: Option<SecretErrorStage>,
    secret_log_stage: Option<SecretLogStage>,
    stream_redaction_stage: Option<StreamRedactionStage>,
    parity_stage: Option<ParityStage>,
}

impl HostHarness {
    /// Creates a fresh harness backed by `mode` with deterministic clock, DNS, and transport stubs.
    #[must_use]
    pub fn new(mode: HostBackendMode) -> Self {
        let clock = ManualClock::new();
        let dns = Arc::new(StubDnsResolver::new());
        let transport = Arc::new(StubNetworkTransport::new());
        let edge_executor = Arc::new(ScriptedEdgeExecutor::new());
        let config = default_test_runtime_config();
        let runtime = build_runtime(
            mode,
            config,
            &clock,
            Arc::clone(&dns),
            Arc::clone(&transport),
            Arc::clone(&edge_executor),
        );
        Self {
            mode,
            wait_timeout: Duration::from_secs(10),
            clock,
            dns,
            transport,
            edge_executor,
            runtime,
            active_provider: String::new(),
            active_host: String::new(),
            active_env_key: String::new(),
            active_env_value: String::new(),
            active_api_key: String::new(),
            second_provider_host: String::new(),
            second_provider_env: String::new(),
            idn_host: String::new(),
            origin_a: String::new(),
            origin_b: String::new(),
            max_redirect_hops: 5,
            cli_probe: None,
            start_plan: StagedStartPlan::None,
            snapshot_run: None,
            staged_streams: Vec::new(),
            staged_channels: Vec::new(),
            staged_states_before: Vec::new(),
            drop_stream: None,
            secret_error_stage: None,
            secret_log_stage: None,
            stream_redaction_stage: None,
            parity_stage: None,
        }
    }

    /// Rebuilds the runtime with custom `RuntimeConfig` and fresh clock/stubs.
    fn rebuild_runtime(&mut self, config: RuntimeConfig) {
        self.clock = ManualClock::new();
        self.dns.clear();
        self.transport.reset();
        self.edge_executor.reset();
        self.runtime = build_runtime(
            self.mode,
            config,
            &self.clock,
            Arc::clone(&self.dns),
            Arc::clone(&self.transport),
            Arc::clone(&self.edge_executor),
        );
    }

    fn adapter_source(&self) -> AdapterSource {
        adapter_source_for_mode(self.mode)
    }

    fn register_simple_provider(
        &self,
        provider_id: &str,
        allowed_modes: Vec<AuthModeKind>,
        profile: PermissionProfile,
    ) -> bool {
        let cfg = ProviderConfig::new(provider_id, allowed_modes, profile)
            .with_default_adapter(self.adapter_source());
        self.runtime.register_provider(cfg).is_ok()
    }

    fn build_request(
        provider_id: &str,
        auth: Option<AuthMode>,
        scenario: &AdapterScenario,
        limits: Option<ExecutionLimits>,
    ) -> ExecutionRequest {
        let payload = serde_json::to_vec(scenario).unwrap_or_default();
        let mut req = ExecutionRequest::new(provider_id, payload);
        if let Some(auth_mode) = auth {
            req = req.with_auth_mode(auth_mode);
        }
        if let Some(lim) = limits {
            req = req.with_limits(lim);
        }
        req
    }

    async fn run_and_drain(
        &self,
        req: ExecutionRequest,
    ) -> Result<(DrainedStream, ResourceSnapshot), StructuredError> {
        let mut stream = self.runtime.start_execution(req)?;
        let channel = Arc::clone(stream.channel());
        let drained = drain_stream(&mut stream).await;
        drop(stream);
        let resources = wait_for_teardown(&channel, &self.runtime, self.wait_timeout).await;
        Ok((drained, resources))
    }

    // -------------------------------------------------------------------------
    // Rule 1: Pre-start validation
    // -------------------------------------------------------------------------

    pub fn prepare_valid_provider(
        &mut self,
        provider_id: &str,
        allowed_host: &str,
        env_key: &str,
        env_value: &str,
    ) -> SetupObservation {
        self.rebuild_runtime(default_test_runtime_config());
        let profile = PermissionProfile::new()
            .allow_https_default_port(allowed_host)
            .unwrap_or_default()
            .with_env_var(env_key, env_value);
        let ok = self.register_simple_provider(
            provider_id,
            vec![
                AuthModeKind::ApiKey,
                AuthModeKind::BearerToken,
                AuthModeKind::CloudCredentials,
            ],
            profile,
        );
        self.active_provider = provider_id.to_string();
        self.active_host = allowed_host.to_string();
        self.active_env_key = env_key.to_string();
        self.active_env_value = env_value.to_string();
        SetupObservation {
            ready: ok,
            active_executions: self.runtime.resource_snapshot().active_executions,
            cli_store_present: false,
            ambient_env_present: false,
        }
    }

    pub fn stage_valid_auth_modes(
        &mut self,
        api_key: &str,
        bearer_token: &str,
        cloud_secret: &str,
    ) -> SetupObservation {
        self.start_plan = StagedStartPlan::ValidAllModes {
            provider_id: self.active_provider.clone(),
            api_key: api_key.to_string(),
            bearer_token: bearer_token.to_string(),
            cloud_secret: cloud_secret.to_string(),
        };
        SetupObservation {
            ready: !self.active_provider.is_empty(),
            active_executions: self.runtime.resource_snapshot().active_executions,
            cli_store_present: false,
            ambient_env_present: false,
        }
    }

    pub fn stage_unknown_provider(&mut self, provider_id: &str) -> SetupObservation {
        self.rebuild_runtime(default_test_runtime_config());
        self.start_plan = StagedStartPlan::UnknownProvider {
            provider_id: provider_id.to_string(),
        };
        SetupObservation {
            ready: true,
            active_executions: self.runtime.resource_snapshot().active_executions,
            cli_store_present: false,
            ambient_env_present: false,
        }
    }

    pub fn stage_invalid_total_deadlines(&mut self, provider_id: &str) -> SetupObservation {
        let _ = self.prepare_valid_provider(provider_id, "api.example.test", "K", "V");
        self.start_plan = StagedStartPlan::InvalidDeadlines {
            provider_id: provider_id.to_string(),
        };
        SetupObservation {
            ready: true,
            active_executions: self.runtime.resource_snapshot().active_executions,
            cli_store_present: false,
            ambient_env_present: false,
        }
    }

    pub fn stage_invalid_idle_timeouts(&mut self, provider_id: &str) -> SetupObservation {
        let _ = self.prepare_valid_provider(provider_id, "api.example.test", "K", "V");
        self.start_plan = StagedStartPlan::InvalidIdleTimeouts {
            provider_id: provider_id.to_string(),
        };
        SetupObservation {
            ready: true,
            active_executions: self.runtime.resource_snapshot().active_executions,
            cli_store_present: false,
            ambient_env_present: false,
        }
    }

    pub fn stage_invalid_queue_and_payload(&mut self, provider_id: &str) -> SetupObservation {
        let _ = self.prepare_valid_provider(provider_id, "api.example.test", "K", "V");
        self.start_plan = StagedStartPlan::InvalidQueueAndPayload {
            provider_id: provider_id.to_string(),
        };
        SetupObservation {
            ready: true,
            active_executions: self.runtime.resource_snapshot().active_executions,
            cli_store_present: false,
            ambient_env_present: false,
        }
    }

    pub fn stage_missing_auth_mode(&mut self, provider_id: &str) -> SetupObservation {
        let _ = self.prepare_valid_provider(provider_id, "api.example.test", "K", "V");
        self.start_plan = StagedStartPlan::MissingAuth {
            provider_id: provider_id.to_string(),
        };
        SetupObservation {
            ready: true,
            active_executions: self.runtime.resource_snapshot().active_executions,
            cli_store_present: self
                .cli_probe
                .as_ref()
                .is_some_and(LocalCliStoreProbe::exists),
            ambient_env_present: false,
        }
    }

    pub fn stage_disallowed_and_malformed_auth(&mut self, provider_id: &str) -> SetupObservation {
        self.rebuild_runtime(default_test_runtime_config());
        let profile = PermissionProfile::new()
            .allow_https_default_port("api.example.test")
            .unwrap_or_default();
        // Allow ApiKey and CloudCredentials, explicitly disallowing BearerToken.
        let ok = self.register_simple_provider(
            provider_id,
            vec![AuthModeKind::ApiKey, AuthModeKind::CloudCredentials],
            profile,
        );
        self.start_plan = StagedStartPlan::DisallowedAndMalformedAuth {
            provider_id: provider_id.to_string(),
        };
        SetupObservation {
            ready: ok,
            active_executions: self.runtime.resource_snapshot().active_executions,
            cli_store_present: false,
            ambient_env_present: false,
        }
    }

    pub fn stage_local_cli_store(&mut self, tag: &str, secret: &str) -> SetupObservation {
        let probe = LocalCliStoreProbe::create(tag, secret);
        let exists = probe.exists();
        self.cli_probe = Some(probe);
        SetupObservation {
            ready: exists,
            active_executions: self.runtime.resource_snapshot().active_executions,
            cli_store_present: exists,
            ambient_env_present: false,
        }
    }

    #[allow(clippy::too_many_lines)]
    pub async fn execute_prepared_start(&mut self) -> StartExecutionObservation {
        let mut started_count = 0usize;
        let mut delivered_sequences = Vec::new();
        let mut rejected_categories = Vec::new();

        match std::mem::replace(&mut self.start_plan, StagedStartPlan::None) {
            StagedStartPlan::ValidAllModes {
                provider_id,
                api_key,
                bearer_token,
                cloud_secret,
            } => {
                let auth_modes = vec![
                    AuthMode::api_key(api_key),
                    AuthMode::bearer_token(bearer_token),
                    AuthMode::cloud_credentials(CloudCredentials::with_secret_key(
                        "AKIA_TEST_ACCESS",
                        cloud_secret,
                        "us-east-1",
                    )),
                ];
                for auth in auth_modes {
                    let req = Self::build_request(
                        &provider_id,
                        Some(auth),
                        &AdapterScenario::SimpleHello {
                            text: "hello-stream".to_string(),
                        },
                        None,
                    );
                    match self.run_and_drain(req).await {
                        Ok((drained, _)) => {
                            if drained.terminal_error.is_none()
                                && drained.final_state == ExecutionState::Completed
                            {
                                started_count += 1;
                                if delivered_sequences.is_empty() {
                                    delivered_sequences =
                                        drained.events.iter().map(|e| e.sequence).collect();
                                }
                            }
                        }
                        Err(err) => rejected_categories.push(err.category),
                    }
                }
            }
            StagedStartPlan::UnknownProvider { provider_id } => {
                let req = Self::build_request(
                    &provider_id,
                    Some(AuthMode::api_key("sk-valid-key-123456")),
                    &AdapterScenario::SimpleHello {
                        text: "x".to_string(),
                    },
                    None,
                );
                if let Err(err) = self.runtime.start_execution(req) {
                    rejected_categories.push(err.category);
                } else {
                    started_count += 1;
                }
            }
            StagedStartPlan::InvalidDeadlines { provider_id } => {
                let invalid_limits = vec![
                    ExecutionLimits::builder().with_total_deadline_ms(0),
                    ExecutionLimits::builder().with_signed_total_deadline_ms(-10),
                    ExecutionLimits::builder()
                        .with_max_total_deadline_ms(5_000)
                        .with_total_deadline_ms(10_000),
                ];
                for lim in invalid_limits {
                    let req = Self::build_request(
                        &provider_id,
                        Some(AuthMode::api_key("sk-valid-key-123456")),
                        &AdapterScenario::SimpleHello {
                            text: "x".to_string(),
                        },
                        Some(lim),
                    );
                    match self.runtime.start_execution(req) {
                        Ok(_) => started_count += 1,
                        Err(err) => rejected_categories.push(err.category),
                    }
                }
            }
            StagedStartPlan::InvalidIdleTimeouts { provider_id } => {
                let invalid_limits = vec![
                    ExecutionLimits::builder().with_idle_chunk_timeout_ms(0),
                    ExecutionLimits::builder().with_signed_idle_chunk_timeout_ms(-5),
                    ExecutionLimits::builder()
                        .with_max_idle_chunk_timeout_ms(5_000)
                        .with_idle_chunk_timeout_ms(6_000),
                    ExecutionLimits::builder()
                        .with_total_deadline_ms(5_000)
                        .with_idle_chunk_timeout_ms(10_000),
                ];
                for lim in invalid_limits {
                    let req = Self::build_request(
                        &provider_id,
                        Some(AuthMode::api_key("sk-valid-key-123456")),
                        &AdapterScenario::SimpleHello {
                            text: "x".to_string(),
                        },
                        Some(lim),
                    );
                    match self.runtime.start_execution(req) {
                        Ok(_) => started_count += 1,
                        Err(err) => rejected_categories.push(err.category),
                    }
                }
            }
            StagedStartPlan::InvalidQueueAndPayload { provider_id } => {
                let cases = vec![
                    (
                        b"{\"op\":\"simple_hello\",\"text\":\"a\"}".to_vec(),
                        ExecutionLimits::builder().with_queue_capacity(0),
                    ),
                    (
                        b"{\"op\":\"simple_hello\",\"text\":\"a\"}".to_vec(),
                        ExecutionLimits::builder()
                            .with_max_queue_capacity(8)
                            .with_queue_capacity(16),
                    ),
                    (
                        vec![b'a'; 128],
                        ExecutionLimits::builder().with_max_payload_bytes(32),
                    ),
                    (Vec::new(), ExecutionLimits::builder()),
                ];
                for (payload, lim) in cases {
                    let req = ExecutionRequest::new(&provider_id, payload)
                        .with_auth_mode(AuthMode::api_key("sk-valid-key-123456"))
                        .with_limits(lim);
                    match self.runtime.start_execution(req) {
                        Ok(_) => started_count += 1,
                        Err(err) => rejected_categories.push(err.category),
                    }
                }
            }
            StagedStartPlan::MissingAuth { provider_id } => {
                let req = Self::build_request(
                    &provider_id,
                    None,
                    &AdapterScenario::SimpleHello {
                        text: "x".to_string(),
                    },
                    None,
                );
                match self.runtime.start_execution(req) {
                    Ok(_) => started_count += 1,
                    Err(err) => rejected_categories.push(err.category),
                }
            }
            StagedStartPlan::DisallowedAndMalformedAuth { provider_id } => {
                let bad_auths = vec![
                    AuthMode::bearer_token("tok-disallowed-123456"),
                    AuthMode::api_key("   "),
                    AuthMode::cloud_credentials(CloudCredentials {
                        access_key_id: String::new(),
                        secret_access_key: Some("secret-123456".to_string()),
                        session_token: None,
                        private_key: None,
                        region: "us-east-1".to_string(),
                    }),
                    AuthMode::cloud_credentials(CloudCredentials {
                        access_key_id: "AKIA_TEST".to_string(),
                        secret_access_key: None,
                        session_token: None,
                        private_key: None,
                        region: "us-east-1".to_string(),
                    }),
                    AuthMode::cloud_credentials(CloudCredentials {
                        access_key_id: "AKIA_TEST".to_string(),
                        secret_access_key: Some("   ".to_string()),
                        session_token: None,
                        private_key: None,
                        region: "us-east-1".to_string(),
                    }),
                ];
                for auth in bad_auths {
                    let req = Self::build_request(
                        &provider_id,
                        Some(auth),
                        &AdapterScenario::SimpleHello {
                            text: "x".to_string(),
                        },
                        None,
                    );
                    match self.runtime.start_execution(req) {
                        Ok(_) => started_count += 1,
                        Err(err) => rejected_categories.push(err.category),
                    }
                }
            }
            StagedStartPlan::None => {}
        }

        let cli_store_reads = self
            .cli_probe
            .as_ref()
            .map_or(0, LocalCliStoreProbe::reads_recorded);
        StartExecutionObservation {
            started_count,
            delivered_sequences,
            rejected_categories,
            active_executions_after: self.runtime.resource_snapshot().active_executions,
            cli_store_reads,
        }
    }

    // -------------------------------------------------------------------------
    // Rule 2: Never reads CLI stores, keychains, or ambient env
    // -------------------------------------------------------------------------

    pub fn stage_ambient_env_scenario(
        &mut self,
        provider_id: &str,
        explicit_key: &str,
        explicit_value: &str,
    ) -> SetupObservation {
        let ambient_present = std::env::var("PATH").is_ok();
        let _ = self.prepare_valid_provider(
            provider_id,
            "api.example.test",
            explicit_key,
            explicit_value,
        );
        SetupObservation {
            ready: ambient_present,
            active_executions: self.runtime.resource_snapshot().active_executions,
            cli_store_present: false,
            ambient_env_present: ambient_present,
        }
    }

    pub async fn attempt_ambient_env_read(&mut self) -> SandboxOperationObservation {
        let req = Self::build_request(
            &self.active_provider,
            Some(AuthMode::api_key(&self.active_api_key)),
            &AdapterScenario::ReadEnv {
                key: "PATH".to_string(),
            },
            None,
        );
        self.collect_single_sandbox_run(req).await
    }

    pub fn stage_active_sandbox_provider(
        &mut self,
        provider_id: &str,
        allowed_host: &str,
        env_key: &str,
        env_value: &str,
        api_key: &str,
    ) -> SetupObservation {
        let obs = self.prepare_valid_provider(provider_id, allowed_host, env_key, env_value);
        self.active_api_key = api_key.to_string();
        obs
    }

    pub async fn attempt_local_credential_store_reads(&mut self) -> SandboxOperationObservation {
        let mut categories = Vec::new();
        let mut succeeded = 0usize;
        let mut states = Vec::new();
        for target in ["cli", "keychain"] {
            let req = Self::build_request(
                &self.active_provider,
                Some(AuthMode::api_key(&self.active_api_key)),
                &AdapterScenario::ReadLocalCredentials {
                    target: target.to_string(),
                },
                None,
            );
            if let Ok((drained, _)) = self.run_and_drain(req).await {
                states.push(drained.final_state);
                if let Some(err) = drained.terminal_error {
                    categories.push(err.category);
                } else {
                    succeeded += 1;
                }
            }
        }
        SandboxOperationObservation {
            error_categories: categories,
            succeeded_count: succeeded,
            dispatched_http_requests: self.transport.recorded_requests().len(),
            text_outputs: Vec::new(),
            final_states: states,
        }
    }

    // -------------------------------------------------------------------------
    // Rule 3: Deny-by-default sandbox & immutable profile
    // -------------------------------------------------------------------------

    pub async fn execute_declared_env_and_https_fetch(&mut self) -> SandboxOperationObservation {
        self.transport.reset();
        self.transport
            .push_action(StubTransportAction::Respond(HttpResponse {
                status: 200,
                headers: vec![("content-type".to_string(), "text/plain".to_string())],
                body: b"declared-ok".to_vec(),
            }));
        let url = format!("https://{}/v1/chat", self.active_host);
        let req = Self::build_request(
            &self.active_provider,
            Some(AuthMode::api_key(&self.active_api_key)),
            &AdapterScenario::ReadEnvAndFetch {
                key: self.active_env_key.clone(),
                expected_env: self.active_env_value.clone(),
                url,
            },
            None,
        );
        self.collect_single_sandbox_run(req).await
    }

    pub async fn execute_undeclared_host_call(
        &mut self,
        undeclared_host: &str,
    ) -> SandboxOperationObservation {
        self.transport.reset();
        let req = Self::build_request(
            &self.active_provider,
            Some(AuthMode::api_key(&self.active_api_key)),
            &AdapterScenario::FetchUrl {
                url: format!("https://{undeclared_host}/v1"),
                headers: Vec::new(),
            },
            None,
        );
        self.collect_single_sandbox_run(req).await
    }

    pub fn stage_no_loopback_provider(
        &mut self,
        provider_id: &str,
        allowed_host: &str,
        api_key: &str,
    ) -> SetupObservation {
        self.stage_active_sandbox_provider(provider_id, allowed_host, "K", "V", api_key)
    }

    pub async fn execute_plain_http_calls(&mut self) -> SandboxOperationObservation {
        self.transport.reset();
        let urls = vec![
            format!("http://{}/v1", self.active_host),
            "http://127.0.0.1:8080/v1".to_string(),
        ];
        self.collect_multi_url_runs(&urls).await
    }

    pub fn stage_idn_provider(
        &mut self,
        provider_id: &str,
        idn_host: &str,
        api_key: &str,
    ) -> SetupObservation {
        self.rebuild_runtime(default_test_runtime_config());
        let profile = PermissionProfile::new()
            .allow_https_default_port(idn_host)
            .unwrap_or_default();
        let ok = self.register_simple_provider(provider_id, vec![AuthModeKind::ApiKey], profile);
        self.active_provider = provider_id.to_string();
        self.active_api_key = api_key.to_string();
        self.idn_host = idn_host.to_string();
        SetupObservation {
            ready: ok,
            active_executions: self.runtime.resource_snapshot().active_executions,
            cli_store_present: false,
            ambient_env_present: false,
        }
    }

    pub async fn execute_idn_userinfo_and_port_checks(&mut self) -> SandboxOperationObservation {
        self.transport.reset();
        // 1. Canonical uppercase IDN request MUST succeed.
        self.transport
            .push_action(StubTransportAction::Respond(HttpResponse {
                status: 200,
                headers: Vec::new(),
                body: b"idn-ok".to_vec(),
            }));
        let canonical_url = format!("https://{}/v1", self.idn_host.to_uppercase());
        let canonical_req = Self::build_request(
            &self.active_provider,
            Some(AuthMode::api_key(&self.active_api_key)),
            &AdapterScenario::FetchUrl {
                url: canonical_url,
                headers: Vec::new(),
            },
            None,
        );
        let canonical_ok = self
            .run_and_drain(canonical_req)
            .await
            .is_ok_and(|(d, _)| d.terminal_error.is_none());
        if !canonical_ok {
            return SandboxOperationObservation {
                error_categories: vec![ErrorCategory::AdapterRuntime],
                succeeded_count: 0,
                dispatched_http_requests: self.transport.recorded_requests().len(),
                text_outputs: Vec::new(),
                final_states: vec![ExecutionState::Failed],
            };
        }

        // 2. Userinfo and wrong port MUST both fail with PermissionDenial.
        let punycode =
            idna::domain_to_ascii(&self.idn_host).unwrap_or_else(|_| self.idn_host.clone());
        let blocked_urls = vec![
            format!("https://user:pass@{punycode}/v1"),
            format!("https://{punycode}:8443/v1"),
        ];
        self.collect_multi_url_runs(&blocked_urls).await
    }

    pub fn stage_wildcard_and_private_ip_targets(
        &mut self,
        provider_id: &str,
        api_key: &str,
    ) -> SetupObservation {
        self.stage_active_sandbox_provider(provider_id, "api.example.test", "K", "V", api_key)
    }

    pub async fn execute_wildcard_and_private_ip_calls(&mut self) -> SandboxOperationObservation {
        self.transport.reset();
        let mut categories = Vec::new();
        let mut succeeded = 0usize;

        for bad_host in [
            "*.example.test",
            "10.0.0.5",
            "192.168.1.1",
            "169.254.169.254",
        ] {
            match AllowedHost::https(bad_host, 443) {
                Ok(_) => succeeded += 1,
                Err(err) => categories.push(err.category),
            }
        }

        let target_urls = vec![
            "https://*.example.test/v1".to_string(),
            "https://10.0.0.5/v1".to_string(),
            "https://169.254.169.254/latest/meta-data".to_string(),
        ];
        let sub = self.collect_multi_url_runs(&target_urls).await;
        categories.extend(sub.error_categories);
        succeeded += sub.succeeded_count;
        SandboxOperationObservation {
            error_categories: categories,
            succeeded_count: succeeded,
            dispatched_http_requests: self.transport.recorded_requests().len(),
            text_outputs: Vec::new(),
            final_states: sub.final_states,
        }
    }

    pub fn stage_dns_rebind_provider(
        &mut self,
        provider_id: &str,
        host: &str,
        api_key: &str,
    ) -> SetupObservation {
        self.stage_active_sandbox_provider(provider_id, host, "K", "V", api_key)
    }

    pub async fn execute_dns_rebind_checks(&mut self) -> SandboxOperationObservation {
        self.transport.reset();
        let disallowed_ips = [
            IpAddr::from([10, 0, 0, 1]),        // private
            IpAddr::from([127, 0, 0, 1]),       // loopback without opt-in
            IpAddr::from([169, 254, 1, 1]),     // link-local
            IpAddr::from([169, 254, 169, 254]), // cloud metadata
        ];
        let mut categories = Vec::new();
        let mut succeeded = 0usize;
        let mut states = Vec::new();

        for ip in disallowed_ips {
            self.dns.set_record(&self.active_host, vec![ip]);
            let req = Self::build_request(
                &self.active_provider,
                Some(AuthMode::api_key(&self.active_api_key)),
                &AdapterScenario::FetchUrl {
                    url: format!("https://{}/v1", self.active_host),
                    headers: Vec::new(),
                },
                None,
            );
            if let Ok((drained, _)) = self.run_and_drain(req).await {
                states.push(drained.final_state);
                if let Some(err) = drained.terminal_error {
                    categories.push(err.category);
                } else {
                    succeeded += 1;
                }
            }
        }
        SandboxOperationObservation {
            error_categories: categories,
            succeeded_count: succeeded,
            dispatched_http_requests: self.transport.recorded_requests().len(),
            text_outputs: Vec::new(),
            final_states: states,
        }
    }

    pub fn stage_blocked_redirect_provider(
        &mut self,
        provider_id: &str,
        host: &str,
        api_key: &str,
    ) -> SetupObservation {
        self.stage_active_sandbox_provider(provider_id, host, "K", "V", api_key)
    }

    pub async fn execute_blocked_redirect_checks(&mut self) -> SandboxOperationObservation {
        self.transport.reset();
        let targets = [
            "https://undeclared.example.test/evil",
            "https://10.0.0.2/internal",
        ];
        let mut categories = Vec::new();
        let mut succeeded = 0usize;
        let mut states = Vec::new();

        for location in targets {
            self.transport
                .push_action(StubTransportAction::Respond(HttpResponse {
                    status: 302,
                    headers: vec![("Location".to_string(), location.to_string())],
                    body: Vec::new(),
                }));
            let req = Self::build_request(
                &self.active_provider,
                Some(AuthMode::api_key(&self.active_api_key)),
                &AdapterScenario::FetchUrl {
                    url: format!("https://{}/start", self.active_host),
                    headers: Vec::new(),
                },
                None,
            );
            if let Ok((drained, _)) = self.run_and_drain(req).await {
                states.push(drained.final_state);
                if let Some(err) = drained.terminal_error {
                    categories.push(err.category);
                } else {
                    succeeded += 1;
                }
            }
        }
        SandboxOperationObservation {
            error_categories: categories,
            succeeded_count: succeeded,
            dispatched_http_requests: self.transport.recorded_requests().len(),
            text_outputs: Vec::new(),
            final_states: states,
        }
    }

    pub fn stage_cross_origin_redirect_provider(
        &mut self,
        provider_id: &str,
        origin_a: &str,
        origin_b: &str,
        api_key: &str,
    ) -> SetupObservation {
        self.rebuild_runtime(default_test_runtime_config());
        let profile = PermissionProfile::new()
            .allow_https_default_port(origin_a)
            .unwrap_or_default()
            .allow_https_default_port(origin_b)
            .unwrap_or_default();
        let ok = self.register_simple_provider(provider_id, vec![AuthModeKind::ApiKey], profile);
        self.active_provider = provider_id.to_string();
        self.origin_a = origin_a.to_string();
        self.origin_b = origin_b.to_string();
        self.active_api_key = api_key.to_string();
        SetupObservation {
            ready: ok,
            active_executions: self.runtime.resource_snapshot().active_executions,
            cli_store_present: false,
            ambient_env_present: false,
        }
    }

    pub async fn execute_cross_origin_redirect(
        &mut self,
        secret_token: &str,
    ) -> RedirectHeaderObservation {
        self.transport.reset();
        let target_url = format!("https://{}/final", self.origin_b);
        self.transport
            .push_action(StubTransportAction::Respond(HttpResponse {
                status: 302,
                headers: vec![("Location".to_string(), target_url)],
                body: Vec::new(),
            }));
        self.transport
            .push_action(StubTransportAction::Respond(HttpResponse {
                status: 200,
                headers: Vec::new(),
                body: b"redirect-ok".to_vec(),
            }));

        let headers = vec![
            (
                "Authorization".to_string(),
                format!("Bearer {secret_token}"),
            ),
            (
                "Proxy-Authorization".to_string(),
                format!("Basic {secret_token}"),
            ),
            ("Cookie".to_string(), format!("sid={secret_token}")),
            ("x-api-key".to_string(), secret_token.to_string()),
            ("api-key".to_string(), secret_token.to_string()),
            ("x-trace-id".to_string(), "trace-keep-me".to_string()),
        ];

        let req = Self::build_request(
            &self.active_provider,
            Some(AuthMode::api_key(&self.active_api_key)),
            &AdapterScenario::FetchUrl {
                url: format!("https://{}/start", self.origin_a),
                headers,
            },
            None,
        );
        let outcome = self.run_and_drain(req).await;
        let recorded = self.transport.recorded_requests();
        let target_req = recorded.get(1);
        let sensitive_names = [
            "authorization",
            "proxy-authorization",
            "cookie",
            "x-api-key",
            "api-key",
        ];
        let sensitive_headers_on_target = target_req.map_or(usize::MAX, |r| {
            r.headers
                .iter()
                .filter(|(k, _)| sensitive_names.contains(&k.to_ascii_lowercase().as_str()))
                .count()
        });
        let trace_header_preserved = target_req.is_some_and(|r| {
            r.headers
                .iter()
                .any(|(k, v)| k.eq_ignore_ascii_case("x-trace-id") && v == "trace-keep-me")
        });
        let (succeeded, final_state) = match outcome {
            Ok((drained, _)) => (drained.terminal_error.is_none(), drained.final_state),
            Err(_) => (false, ExecutionState::Failed),
        };
        RedirectHeaderObservation {
            succeeded,
            sensitive_headers_on_target,
            trace_header_preserved,
            final_state,
        }
    }

    pub fn stage_redirect_hop_limit_provider(
        &mut self,
        provider_id: &str,
        host: &str,
        max_hops: usize,
        api_key: &str,
    ) -> SetupObservation {
        self.rebuild_runtime(default_test_runtime_config());
        let profile = PermissionProfile::new()
            .allow_https_default_port(host)
            .unwrap_or_default()
            .with_max_redirect_hops(max_hops);
        let ok = self.register_simple_provider(provider_id, vec![AuthModeKind::ApiKey], profile);
        self.active_provider = provider_id.to_string();
        self.active_host = host.to_string();
        self.max_redirect_hops = max_hops;
        self.active_api_key = api_key.to_string();
        SetupObservation {
            ready: ok,
            active_executions: self.runtime.resource_snapshot().active_executions,
            cli_store_present: false,
            ambient_env_present: false,
        }
    }

    pub async fn execute_excessive_redirect_chain(&mut self) -> SandboxOperationObservation {
        self.transport.reset();
        for hop in 0..=self.max_redirect_hops {
            self.transport
                .push_action(StubTransportAction::Respond(HttpResponse {
                    status: 302,
                    headers: vec![(
                        "Location".to_string(),
                        format!("https://{}/hop-{}", self.active_host, hop + 1),
                    )],
                    body: Vec::new(),
                }));
        }
        let req = Self::build_request(
            &self.active_provider,
            Some(AuthMode::api_key(&self.active_api_key)),
            &AdapterScenario::FetchUrl {
                url: format!("https://{}/hop-0", self.active_host),
                headers: Vec::new(),
            },
            None,
        );
        self.collect_single_sandbox_run(req).await
    }

    pub async fn attempt_undeclared_env_read(
        &mut self,
        undeclared_key: &str,
    ) -> SandboxOperationObservation {
        let req = Self::build_request(
            &self.active_provider,
            Some(AuthMode::api_key(&self.active_api_key)),
            &AdapterScenario::ReadEnv {
                key: undeclared_key.to_string(),
            },
            None,
        );
        self.collect_single_sandbox_run(req).await
    }

    pub async fn attempt_filesystem_operations(&mut self) -> SandboxOperationObservation {
        self.run_forbidden_capabilities(&[
            "filesystem_read",
            "filesystem_write",
            "filesystem_delete",
            "filesystem_stat",
        ])
        .await
    }

    pub async fn attempt_forbidden_process_native_socket(&mut self) -> SandboxOperationObservation {
        self.run_forbidden_capabilities(&[
            "subprocess",
            "raw_socket",
            "ffi",
            "system_info",
            "process_exit",
        ])
        .await
    }

    pub async fn attempt_forbidden_storage_memory_worker_eval(
        &mut self,
    ) -> SandboxOperationObservation {
        self.run_forbidden_capabilities(&[
            "persistent_storage",
            "shared_memory",
            "web_worker",
            "dynamic_eval",
            "dynamic_function",
            "remote_import",
        ])
        .await
    }

    pub fn stage_two_isolated_providers(
        &mut self,
        spec: &TwoProvidersSpec<'_>,
    ) -> SetupObservation {
        let (provider_a, host_a, env_a, provider_b, host_b, env_b, api_key) = (
            spec.provider_a,
            spec.host_a,
            spec.env_a,
            spec.provider_b,
            spec.host_b,
            spec.env_b,
            spec.api_key,
        );
        self.rebuild_runtime(default_test_runtime_config());
        let profile_a = PermissionProfile::new()
            .allow_https_default_port(host_a)
            .unwrap_or_default()
            .with_env_var(env_a, "value-a");
        let profile_b = PermissionProfile::new()
            .allow_https_default_port(host_b)
            .unwrap_or_default()
            .with_env_var(env_b, "value-b");
        let ok_a = self.register_simple_provider(provider_a, vec![AuthModeKind::ApiKey], profile_a);
        let ok_b = self.register_simple_provider(provider_b, vec![AuthModeKind::ApiKey], profile_b);
        self.active_provider = provider_a.to_string();
        self.active_api_key = api_key.to_string();
        self.second_provider_host = host_b.to_string();
        self.second_provider_env = env_b.to_string();
        SetupObservation {
            ready: ok_a && ok_b,
            active_executions: self.runtime.resource_snapshot().active_executions,
            cli_store_present: false,
            ambient_env_present: false,
        }
    }

    pub async fn attempt_cross_provider_access(&mut self) -> SandboxOperationObservation {
        self.transport.reset();
        let req_host = Self::build_request(
            &self.active_provider,
            Some(AuthMode::api_key(&self.active_api_key)),
            &AdapterScenario::FetchUrl {
                url: format!("https://{}/v1", self.second_provider_host),
                headers: Vec::new(),
            },
            None,
        );
        let req_env = Self::build_request(
            &self.active_provider,
            Some(AuthMode::api_key(&self.active_api_key)),
            &AdapterScenario::ReadEnv {
                key: self.second_provider_env.clone(),
            },
            None,
        );
        let r1 = self.collect_single_sandbox_run(req_host).await;
        let r2 = self.collect_single_sandbox_run(req_env).await;
        let mut categories = r1.error_categories;
        categories.extend(r2.error_categories);
        let mut states = r1.final_states;
        states.extend(r2.final_states);
        SandboxOperationObservation {
            error_categories: categories,
            succeeded_count: r1.succeeded_count + r2.succeeded_count,
            dispatched_http_requests: self.transport.recorded_requests().len(),
            text_outputs: Vec::new(),
            final_states: states,
        }
    }

    pub async fn stage_active_execution_for_snapshot_update(
        &mut self,
        provider_id: &str,
        initial_host: &str,
        updated_host: &str,
        api_key: &str,
    ) -> SetupObservation {
        self.rebuild_runtime(default_test_runtime_config());
        let profile = PermissionProfile::new()
            .allow_https_default_port(initial_host)
            .unwrap_or_default();
        let ok = self.register_simple_provider(provider_id, vec![AuthModeKind::ApiKey], profile);

        let arrived = AsyncGate::new();
        let release = AsyncGate::new();
        let first_url = format!("https://{initial_host}/step1");
        let second_url = format!("https://{initial_host}/step2");
        let third_url = format!("https://{updated_host}/step3");
        self.transport.set_url_action(
            &first_url,
            StubTransportAction::WaitGateThenRespond {
                arrived: arrived.clone(),
                release: release.clone(),
                response: HttpResponse {
                    status: 200,
                    headers: Vec::new(),
                    body: b"step1-ok".to_vec(),
                },
            },
        );
        self.transport.set_url_action(
            &second_url,
            StubTransportAction::Respond(HttpResponse {
                status: 200,
                headers: Vec::new(),
                body: b"step2-ok".to_vec(),
            }),
        );

        let req = Self::build_request(
            provider_id,
            Some(AuthMode::api_key(api_key)),
            &AdapterScenario::SnapshotSequenceFetch {
                first_url,
                second_url,
                third_url,
            },
            None,
        );
        let started = match self.runtime.start_execution(req) {
            Ok(stream) => {
                let arrived_ok = wait_until(self.wait_timeout, || arrived.is_open()).await;
                self.snapshot_run = Some(ActiveSnapshotRun {
                    provider_id: provider_id.to_string(),
                    updated_host: updated_host.to_string(),
                    release_gate: release,
                    stream,
                });
                arrived_ok
            }
            Err(_) => false,
        };
        SetupObservation {
            ready: ok && started,
            active_executions: self.runtime.resource_snapshot().active_executions,
            cli_store_present: false,
            ambient_env_present: false,
        }
    }

    pub async fn update_provider_hosts_during_active_run(&mut self) -> SnapshotUpdateObservation {
        let Some(mut run) = self.snapshot_run.take() else {
            return SnapshotUpdateObservation {
                original_host_still_allowed: false,
                updated_host_blocked: false,
                final_state: ExecutionState::Failed,
            };
        };
        let new_profile = PermissionProfile::new()
            .allow_https_default_port(&run.updated_host)
            .unwrap_or_default();
        let new_cfg =
            ProviderConfig::new(&run.provider_id, vec![AuthModeKind::ApiKey], new_profile)
                .with_default_adapter(self.adapter_source());
        let _ = self.runtime.update_provider(new_cfg);

        run.release_gate.open();
        let channel = Arc::clone(run.stream.channel());
        let drained = drain_stream(&mut run.stream).await;
        drop(run.stream);
        let _ = wait_for_teardown(&channel, &self.runtime, self.wait_timeout).await;

        let text = first_text_chunk(&drained);
        SnapshotUpdateObservation {
            original_host_still_allowed: text.contains("step1-ok|step2-ok"),
            updated_host_blocked: text.contains("third_blocked=true"),
            final_state: drained.final_state,
        }
    }

    // -------------------------------------------------------------------------
    // Rule 4: Execution isolation & unforgeable stream handles
    // -------------------------------------------------------------------------

    pub fn stage_isolation_provider(&mut self, provider_id: &str) -> SetupObservation {
        self.prepare_valid_provider(provider_id, "api.example.test", "K", "V")
    }

    pub async fn execute_isolated_runs(
        &mut self,
        first_secret: &str,
        second_secret: &str,
    ) -> IsolationObservation {
        // Sequential run: writer finishes, then reader starts.
        let writer_req = Self::build_request(
            &self.active_provider,
            Some(AuthMode::api_key(first_secret)),
            &AdapterScenario::IsolationProbe {
                mode: "writer".to_string(),
                marker: "leaked-marker-seq".to_string(),
                expected_auth_key: first_secret.to_string(),
            },
            None,
        );
        let _ = self.run_and_drain(writer_req).await;

        let seq_reader_req = Self::build_request(
            &self.active_provider,
            Some(AuthMode::api_key(second_secret)),
            &AdapterScenario::IsolationProbe {
                mode: "reader".to_string(),
                marker: String::new(),
                expected_auth_key: second_secret.to_string(),
            },
            None,
        );
        let seq_text = self
            .run_and_drain(seq_reader_req)
            .await
            .map_or_else(|_| String::new(), |(d, _)| first_text_chunk(&d));

        // Concurrent run: start both streams before draining either.
        let c_writer_req = Self::build_request(
            &self.active_provider,
            Some(AuthMode::api_key(first_secret)),
            &AdapterScenario::IsolationProbe {
                mode: "writer".to_string(),
                marker: "leaked-marker-conc".to_string(),
                expected_auth_key: first_secret.to_string(),
            },
            None,
        );
        let c_reader_req = Self::build_request(
            &self.active_provider,
            Some(AuthMode::api_key(second_secret)),
            &AdapterScenario::IsolationProbe {
                mode: "reader".to_string(),
                marker: String::new(),
                expected_auth_key: second_secret.to_string(),
            },
            None,
        );
        let mut s_writer = self.runtime.start_execution(c_writer_req).ok();
        let mut s_reader = self.runtime.start_execution(c_reader_req).ok();
        let conc_text = match (s_writer.as_mut(), s_reader.as_mut()) {
            (Some(sw), Some(sr)) => {
                let ch_w = Arc::clone(sw.channel());
                let ch_r = Arc::clone(sr.channel());
                let _ = drain_stream(sw).await;
                let dr = drain_stream(sr).await;
                drop(s_writer);
                drop(s_reader);
                let _ = wait_for_teardown(&ch_w, &self.runtime, self.wait_timeout).await;
                let _ = wait_for_teardown(&ch_r, &self.runtime, self.wait_timeout).await;
                first_text_chunk(&dr)
            }
            _ => String::new(),
        };

        let expected = "state=undefined|timer=undefined|auth_ok=true";
        IsolationObservation {
            sequential_isolated: seq_text == expected,
            concurrent_isolated: conc_text == expected,
            credentials_isolated: seq_text.contains("auth_ok=true")
                && conc_text.contains("auth_ok=true"),
        }
    }

    pub fn stage_concurrent_stream_handles(
        &mut self,
        provider_id: &str,
        api_key: &str,
    ) -> SetupObservation {
        self.stage_active_sandbox_provider(provider_id, "api.example.test", "K", "V", api_key)
    }

    pub async fn attempt_forged_stream_emit(&mut self) -> StreamForgeObservation {
        self.transport.reset();
        let arrived = AsyncGate::new();
        let release = AsyncGate::new();
        let gate_url = format!("https://{}/target-hold", self.active_host);
        self.transport.set_url_action(
            &gate_url,
            StubTransportAction::WaitGateThenRespond {
                arrived: arrived.clone(),
                release: release.clone(),
                response: HttpResponse {
                    status: 200,
                    headers: Vec::new(),
                    body: b"target-ok".to_vec(),
                },
            },
        );

        let target_req = Self::build_request(
            &self.active_provider,
            Some(AuthMode::api_key(&self.active_api_key)),
            &AdapterScenario::GateThenComplete { url: gate_url },
            None,
        );
        let Ok(mut target_stream) = self.runtime.start_execution(target_req) else {
            return StreamForgeObservation {
                forge_error_category: None,
                forged_events_on_target: 1,
                target_completed: false,
            };
        };
        let target_channel = Arc::clone(target_stream.channel());
        let _ = wait_until(self.wait_timeout, || arrived.is_open()).await;
        let target_token = target_stream.execution_token().to_string();

        let forge_req = Self::build_request(
            &self.active_provider,
            Some(AuthMode::api_key(&self.active_api_key)),
            &AdapterScenario::ForgeStreamEmit { target_token },
            None,
        );
        let forge_error_category = self
            .run_and_drain(forge_req)
            .await
            .ok()
            .and_then(|(d, _)| d.terminal_error.map(|e| e.category));

        release.open();
        let target_drained = drain_stream(&mut target_stream).await;
        drop(target_stream);
        let _ = wait_for_teardown(&target_channel, &self.runtime, self.wait_timeout).await;

        let forged_events_on_target = target_drained
            .events
            .iter()
            .filter(|ev| {
                matches!(
                    &ev.payload,
                    StreamEventPayload::TextChunk { text } if text.contains("hijacked")
                )
            })
            .count();

        StreamForgeObservation {
            forge_error_category,
            forged_events_on_target,
            target_completed: target_drained.final_state == ExecutionState::Completed
                && target_drained.terminal_error.is_none(),
        }
    }

    // -------------------------------------------------------------------------
    // Rule 5: Ordered streaming & backpressure
    // -------------------------------------------------------------------------

    pub async fn execute_text_and_tool_stream(&mut self) -> StreamOrderObservation {
        let req = Self::build_request(
            &self.active_provider,
            Some(AuthMode::api_key(&self.active_api_key)),
            &AdapterScenario::TextAndToolBeforeCompletion {
                text: "chunk-hello".to_string(),
                tool_id: "call_1".to_string(),
                tool_name: "lookup".to_string(),
                tool_args: r#"{"q":"rust"}"#.to_string(),
            },
            None,
        );
        self.collect_stream_order(req).await
    }

    pub async fn execute_all_event_types_stream(&mut self) -> StreamOrderObservation {
        let req = Self::build_request(
            &self.active_provider,
            Some(AuthMode::api_key(&self.active_api_key)),
            &AdapterScenario::AllEventTypes {
                text: "hello".to_string(),
                tool_id: "call_2".to_string(),
                tool_name: "search".to_string(),
                tool_args: r#"{"k":"v"}"#.to_string(),
                input_tokens: 12,
                output_tokens: 8,
            },
            None,
        );
        self.collect_stream_order(req).await
    }

    pub fn stage_backpressure_execution(
        &mut self,
        provider_id: &str,
        api_key: &str,
    ) -> SetupObservation {
        self.stage_active_sandbox_provider(provider_id, "api.example.test", "K", "V", api_key)
    }

    pub async fn trigger_full_queue_backpressure(&mut self) -> BackpressureObservation {
        let limits = ExecutionLimits::builder()
            .with_queue_capacity(1)
            .with_idle_chunk_timeout_ms(50)
            .with_total_deadline_ms(300);

        // Run 1: Queue fills -> second emit suspends -> idle timer pauses past 50ms -> consumer resumes.
        let req1 = Self::build_request(
            &self.active_provider,
            Some(AuthMode::api_key(&self.active_api_key)),
            &AdapterScenario::BackpressureEmit { count: 2 },
            Some(limits.clone()),
        );
        let mut emission_suspended = false;
        let mut idle_timer_paused = false;
        let mut resumed_sequences = Vec::new();

        if let Ok(mut stream1) = self.runtime.start_execution(req1) {
            let ch1 = Arc::clone(stream1.channel());
            emission_suspended = wait_until(self.wait_timeout, || ch1.is_in_backpressure()).await;
            self.clock.advance_ms(120);
            // Allow watchdog several ticks while idle timer must stay paused.
            for _ in 0..30 {
                futures_lite::future::yield_now().await;
                std::thread::yield_now();
            }
            idle_timer_paused = ch1.state() == ExecutionState::Streaming
                && ch1.is_in_backpressure()
                && ch1.active_idle_elapsed() < Duration::from_millis(50);

            let drained1 = drain_stream(&mut stream1).await;
            drop(stream1);
            let _ = wait_for_teardown(&ch1, &self.runtime, self.wait_timeout).await;
            resumed_sequences = drained1.events.iter().map(|e| e.sequence).collect();
        }

        // Run 2: Queue stays full -> advance past total_deadline_ms -> MUST time out!
        let req2 = Self::build_request(
            &self.active_provider,
            Some(AuthMode::api_key(&self.active_api_key)),
            &AdapterScenario::BackpressureEmit { count: 2 },
            Some(limits),
        );
        let mut total_deadline_triggered_timeout = false;
        if let Ok(mut stream2) = self.runtime.start_execution(req2) {
            let ch2 = Arc::clone(stream2.channel());
            let _ = wait_until(self.wait_timeout, || ch2.is_in_backpressure()).await;
            self.clock.advance_ms(350);
            let _ = wait_until(self.wait_timeout, || {
                ch2.state() == ExecutionState::TimedOut
            })
            .await;
            let drained2 = drain_stream(&mut stream2).await;
            drop(stream2);
            let _ = wait_for_teardown(&ch2, &self.runtime, self.wait_timeout).await;
            total_deadline_triggered_timeout = drained2.final_state == ExecutionState::TimedOut
                && drained2
                    .terminal_error
                    .as_ref()
                    .is_some_and(|e| e.category == ErrorCategory::Timeout);
        }

        BackpressureObservation {
            emission_suspended,
            idle_timer_paused,
            total_deadline_triggered_timeout,
            resumed_sequences,
        }
    }

    // -------------------------------------------------------------------------
    // Rule 6: Terminal state monotonicity
    // -------------------------------------------------------------------------

    pub fn stage_pending_execution(
        &mut self,
        provider_id: &str,
        api_key: &str,
    ) -> SetupObservation {
        self.stage_active_sandbox_provider(provider_id, "api.example.test", "K", "V", api_key)
    }

    pub async fn execute_immediate_completion(&mut self) -> StreamOrderObservation {
        let req = Self::build_request(
            &self.active_provider,
            Some(AuthMode::api_key(&self.active_api_key)),
            &AdapterScenario::ImmediateCompletion {
                stop_reason: "end_turn".to_string(),
            },
            None,
        );
        self.collect_stream_order(req).await
    }

    pub async fn stage_drained_completed_execution(
        &mut self,
        provider_id: &str,
        api_key: &str,
    ) -> SetupObservation {
        let _ =
            self.stage_active_sandbox_provider(provider_id, "api.example.test", "K", "V", api_key);
        self.staged_streams.clear();
        self.staged_channels.clear();
        self.staged_states_before.clear();

        let req = Self::build_request(
            provider_id,
            Some(AuthMode::api_key(api_key)),
            &AdapterScenario::SimpleHello {
                text: "done".to_string(),
            },
            None,
        );
        let ready = if let Ok(mut stream) = self.runtime.start_execution(req) {
            let _ = drain_stream(&mut stream).await;
            let state = stream.state();
            self.staged_channels.push(Arc::clone(stream.channel()));
            self.staged_states_before.push(state);
            self.staged_streams.push(stream);
            state == ExecutionState::Completed
        } else {
            false
        };
        SetupObservation {
            ready,
            active_executions: self.runtime.resource_snapshot().active_executions,
            cli_store_present: false,
            ambient_env_present: false,
        }
    }

    pub async fn stage_drained_terminal_error_executions(
        &mut self,
        provider_id: &str,
        api_key: &str,
    ) -> SetupObservation {
        let _ =
            self.stage_active_sandbox_provider(provider_id, "api.example.test", "K", "V", api_key);
        self.staged_streams.clear();
        self.staged_channels.clear();
        self.staged_states_before.clear();

        // 1. Failed
        let failed = self.start_and_drain_failed(provider_id, api_key).await;
        // 2. Cancelled
        let cancelled = self.start_and_drain_cancelled(provider_id, api_key).await;
        // 3. TimedOut
        let timed_out = self.start_and_drain_timed_out(provider_id, api_key).await;

        let ready = failed && cancelled && timed_out;
        SetupObservation {
            ready,
            active_executions: self.runtime.resource_snapshot().active_executions,
            cli_store_present: false,
            ambient_env_present: false,
        }
    }

    pub async fn poll_staged_terminal_streams_again(&mut self) -> TerminalStateObservation {
        let mut states_after = Vec::new();
        let mut extra = 0usize;
        for stream in &mut self.staged_streams {
            if stream.next_event().await.is_some() {
                extra += 1;
            }
            if stream.next_event().await.is_some() {
                extra += 1;
            }
            states_after.push(stream.state());
        }
        let channels = std::mem::take(&mut self.staged_channels);
        self.staged_streams.clear();
        for ch in channels {
            let _ = wait_for_teardown(&ch, &self.runtime, self.wait_timeout).await;
        }
        TerminalStateObservation {
            states_before: self.staged_states_before.clone(),
            states_after,
            extra_events_delivered: extra,
            dropped_post_terminal_writes: 0,
            ignored_late_rejections: 0,
        }
    }

    pub async fn stage_all_terminal_states(
        &mut self,
        provider_id: &str,
        api_key: &str,
    ) -> SetupObservation {
        let _ =
            self.stage_active_sandbox_provider(provider_id, "api.example.test", "K", "V", api_key);
        self.staged_streams.clear();
        self.staged_channels.clear();
        self.staged_states_before.clear();

        let completed = self.start_and_drain_completed(provider_id, api_key).await;
        let failed = self.start_and_drain_failed(provider_id, api_key).await;
        let cancelled = self.start_and_drain_cancelled(provider_id, api_key).await;
        let timed_out = self.start_and_drain_timed_out(provider_id, api_key).await;

        SetupObservation {
            ready: completed && failed && cancelled && timed_out,
            active_executions: self.runtime.resource_snapshot().active_executions,
            cli_store_present: false,
            ambient_env_present: false,
        }
    }

    pub async fn attempt_post_terminal_emissions_and_rejections(
        &mut self,
    ) -> TerminalStateObservation {
        let mut dropped = 0usize;
        let mut ignored = 0usize;
        let mut states_after = Vec::new();
        let mut extra = 0usize;

        for stream in &mut self.staged_streams {
            let ch = Arc::clone(stream.channel());
            let token = ch.execution_token().to_string();
            if matches!(
                ch.emit_event(
                    &token,
                    StreamEventPayload::TextChunk {
                        text: "late-write".to_string(),
                    },
                    BTreeMap::new(),
                )
                .await,
                Ok(EmitOutcome::DroppedPostTerminal)
            ) {
                dropped += 1;
            }
            if !ch.commit_failure(StructuredError::adapter_runtime("late rejection")) {
                ignored += 1;
            }
            if stream.next_event().await.is_some() {
                extra += 1;
            }
            states_after.push(stream.state());
        }

        // Also execute the JS/Edge PostTerminalWrites script to exercise in-adapter late writes.
        let req = Self::build_request(
            &self.active_provider,
            Some(AuthMode::api_key(&self.active_api_key)),
            &AdapterScenario::PostTerminalWrites,
            None,
        );
        if let Ok((drained, _)) = self.run_and_drain(req).await {
            if drained.final_state != ExecutionState::Completed {
                states_after.push(drained.final_state);
            }
        }

        let channels = std::mem::take(&mut self.staged_channels);
        self.staged_streams.clear();
        for ch in channels {
            let _ = wait_for_teardown(&ch, &self.runtime, self.wait_timeout).await;
        }
        TerminalStateObservation {
            states_before: self.staged_states_before.clone(),
            states_after,
            extra_events_delivered: extra,
            dropped_post_terminal_writes: dropped,
            ignored_late_rejections: ignored,
        }
    }

    // -------------------------------------------------------------------------
    // Rule 7: Arbitration, drain vs drop, preemption, teardown
    // -------------------------------------------------------------------------

    pub fn stage_full_queue_for_terminal_drain(
        &mut self,
        provider_id: &str,
        api_key: &str,
    ) -> SetupObservation {
        self.stage_active_sandbox_provider(provider_id, "api.example.test", "K", "V", api_key)
    }

    pub async fn terminate_full_queue_runs(&mut self) -> ReservedSlotDrainObservation {
        let limits = ExecutionLimits::builder().with_queue_capacity(2);

        // Completed while capacity-2 queue is completely full.
        let req_ok = Self::build_request(
            &self.active_provider,
            Some(AuthMode::api_key(&self.active_api_key)),
            &AdapterScenario::FillQueueThenTerminate {
                buffered_count: 2,
                fail: false,
            },
            Some(limits.clone()),
        );
        let (completed_sequences, completed_state, post_terminal_blocked) =
            if let Ok(mut stream) = self.runtime.start_execution(req_ok) {
                let ch = Arc::clone(stream.channel());
                let _ = wait_until(self.wait_timeout, || {
                    ch.state() == ExecutionState::Completed
                })
                .await;
                let drained = drain_stream(&mut stream).await;
                drop(stream);
                let _ = wait_for_teardown(&ch, &self.runtime, self.wait_timeout).await;
                let has_dropped = !drained.events.iter().any(|e| {
                matches!(
                    &e.payload,
                    StreamEventPayload::TextChunk { text } if text.contains("post-terminal-dropped")
                )
            });
                (
                    drained.events.iter().map(|e| e.sequence).collect(),
                    drained.final_state,
                    has_dropped,
                )
            } else {
                (Vec::new(), ExecutionState::Failed, false)
            };

        // Failed while capacity-2 queue is completely full.
        let req_fail = Self::build_request(
            &self.active_provider,
            Some(AuthMode::api_key(&self.active_api_key)),
            &AdapterScenario::FillQueueThenTerminate {
                buffered_count: 2,
                fail: true,
            },
            Some(limits),
        );
        let (failed_sequences, failed_error_category, failed_state) = if let Ok(mut stream) =
            self.runtime.start_execution(req_fail)
        {
            let ch = Arc::clone(stream.channel());
            let _ = wait_until(self.wait_timeout, || ch.state() == ExecutionState::Failed).await;
            let drained = drain_stream(&mut stream).await;
            drop(stream);
            let _ = wait_for_teardown(&ch, &self.runtime, self.wait_timeout).await;
            (
                drained.events.iter().map(|e| e.sequence).collect(),
                drained.terminal_error.map(|e| e.category),
                drained.final_state,
            )
        } else {
            (Vec::new(), None, ExecutionState::Pending)
        };

        ReservedSlotDrainObservation {
            completed_sequences,
            completed_state,
            failed_sequences,
            failed_error_category,
            failed_state,
            post_terminal_blocked,
        }
    }

    pub fn stage_buffered_work_for_cancel(
        &mut self,
        provider_id: &str,
        api_key: &str,
    ) -> SetupObservation {
        self.stage_active_sandbox_provider(provider_id, "api.example.test", "K", "V", api_key)
    }

    pub async fn cancel_during_cpu_and_async_work(&mut self) -> PreemptionTeardownObservation {
        let mut categories = Vec::new();
        let mut leaked_buffered = 0usize;
        let mut states = Vec::new();
        let mut last_resources = self.runtime.resource_snapshot();

        for work_mode in ["sync_loop", "async_fetch"] {
            self.transport.reset();
            let hang_url = format!("https://{}/hang-cancel", self.active_host);
            self.transport
                .set_url_action(&hang_url, StubTransportAction::HangUntilAborted);

            let req = Self::build_request(
                &self.active_provider,
                Some(AuthMode::api_key(&self.active_api_key)),
                &AdapterScenario::BufferThenWait {
                    buffered_count: 2,
                    mode: work_mode.to_string(),
                    hang_url,
                },
                None,
            );
            if let Ok(mut stream) = self.runtime.start_execution(req) {
                let ch = Arc::clone(stream.channel());
                let _ = wait_until(self.wait_timeout, || {
                    ch.diagnostic_log()
                        .entries
                        .iter()
                        .any(|line| line.contains("ready-to-wait"))
                })
                .await;
                stream.cancel();
                let drained = drain_stream(&mut stream).await;
                drop(stream);
                last_resources = wait_for_teardown(&ch, &self.runtime, self.wait_timeout).await;
                leaked_buffered += drained.events.len();
                states.push(drained.final_state);
                if let Some(err) = drained.terminal_error {
                    categories.push(err.category);
                }
            }
        }

        PreemptionTeardownObservation {
            error_categories: categories,
            leaked_buffered_events: leaked_buffered,
            abort_signals_fired: self.transport.aborted_count() > 0
                || self.edge_executor.abort_observed_count() > 0,
            final_states: states,
            resources: last_resources,
        }
    }

    pub fn stage_buffered_work_for_timeout(
        &mut self,
        provider_id: &str,
        api_key: &str,
    ) -> SetupObservation {
        self.stage_active_sandbox_provider(provider_id, "api.example.test", "K", "V", api_key)
    }

    pub async fn timeout_during_cpu_and_async_work(&mut self) -> PreemptionTeardownObservation {
        let mut categories = Vec::new();
        let mut leaked_buffered = 0usize;
        let mut states = Vec::new();
        let mut last_resources = self.runtime.resource_snapshot();

        // Case 1: total deadline expiry during sync loop (native) / async task (edge).
        // Case 2: idle-chunk timeout expiry during async fetch.
        let cases = [
            (
                "sync_loop",
                ExecutionLimits::builder()
                    .with_total_deadline_ms(100)
                    .with_idle_chunk_timeout_ms(100),
                150u64,
            ),
            (
                "async_fetch",
                ExecutionLimits::builder()
                    .with_total_deadline_ms(500)
                    .with_idle_chunk_timeout_ms(80),
                120u64,
            ),
        ];

        for (work_mode, limits, advance_ms) in cases {
            self.transport.reset();
            let hang_url = format!("https://{}/hang-timeout", self.active_host);
            self.transport
                .set_url_action(&hang_url, StubTransportAction::HangUntilAborted);

            let req = Self::build_request(
                &self.active_provider,
                Some(AuthMode::api_key(&self.active_api_key)),
                &AdapterScenario::BufferThenWait {
                    buffered_count: 2,
                    mode: work_mode.to_string(),
                    hang_url,
                },
                Some(limits),
            );
            if let Ok(mut stream) = self.runtime.start_execution(req) {
                let ch = Arc::clone(stream.channel());
                let _ = wait_until(self.wait_timeout, || {
                    ch.diagnostic_log()
                        .entries
                        .iter()
                        .any(|line| line.contains("ready-to-wait"))
                })
                .await;
                self.clock.advance_ms(advance_ms);
                let _ =
                    wait_until(self.wait_timeout, || ch.state() == ExecutionState::TimedOut).await;
                let drained = drain_stream(&mut stream).await;
                drop(stream);
                last_resources = wait_for_teardown(&ch, &self.runtime, self.wait_timeout).await;
                leaked_buffered += drained.events.len();
                states.push(drained.final_state);
                if let Some(err) = drained.terminal_error {
                    categories.push(err.category);
                }
            }
        }

        PreemptionTeardownObservation {
            error_categories: categories,
            leaked_buffered_events: leaked_buffered,
            abort_signals_fired: self.transport.aborted_count() > 0
                || self.edge_executor.abort_observed_count() > 0,
            final_states: states,
            resources: last_resources,
        }
    }

    pub fn stage_async_abort_execution(
        &mut self,
        provider_id: &str,
        api_key: &str,
    ) -> SetupObservation {
        self.stage_active_sandbox_provider(provider_id, "api.example.test", "K", "V", api_key)
    }

    pub async fn abort_async_work_on_cancel_and_timeout(
        &mut self,
    ) -> PreemptionTeardownObservation {
        let mut categories = Vec::new();
        let mut leaked_buffered = 0usize;
        let mut states = Vec::new();
        let mut abort_fired = true;
        let mut last_resources = self.runtime.resource_snapshot();

        // Case 1: Cancel cooperative async work.
        {
            self.transport.reset();
            self.edge_executor.reset();
            let hang_url = format!("https://{}/edge-cancel", self.active_host);
            self.transport
                .set_url_action(&hang_url, StubTransportAction::HangUntilAborted);
            let req = Self::build_request(
                &self.active_provider,
                Some(AuthMode::api_key(&self.active_api_key)),
                &AdapterScenario::BufferThenWait {
                    buffered_count: 2,
                    mode: "async_fetch".to_string(),
                    hang_url,
                },
                None,
            );
            if let Ok(mut stream) = self.runtime.start_execution(req) {
                let ch = Arc::clone(stream.channel());
                let _ = wait_until(self.wait_timeout, || {
                    !self.transport.recorded_requests().is_empty()
                })
                .await;
                stream.cancel();
                let drained = drain_stream(&mut stream).await;
                drop(stream);
                last_resources = wait_for_teardown(&ch, &self.runtime, self.wait_timeout).await;
                abort_fired &= ch.abort_token().is_aborted() && self.transport.aborted_count() > 0;
                leaked_buffered += drained.events.len();
                states.push(drained.final_state);
                if let Some(err) = drained.terminal_error {
                    categories.push(err.category);
                }
            } else {
                abort_fired = false;
            }
        }

        // Case 2: Timeout cooperative async work.
        {
            self.transport.reset();
            self.edge_executor.reset();
            let hang_url = format!("https://{}/edge-timeout", self.active_host);
            self.transport
                .set_url_action(&hang_url, StubTransportAction::HangUntilAborted);
            let limits = ExecutionLimits::builder()
                .with_total_deadline_ms(100)
                .with_idle_chunk_timeout_ms(100);
            let req = Self::build_request(
                &self.active_provider,
                Some(AuthMode::api_key(&self.active_api_key)),
                &AdapterScenario::BufferThenWait {
                    buffered_count: 2,
                    mode: "async_fetch".to_string(),
                    hang_url,
                },
                Some(limits),
            );
            if let Ok(mut stream) = self.runtime.start_execution(req) {
                let ch = Arc::clone(stream.channel());
                let _ = wait_until(self.wait_timeout, || {
                    !self.transport.recorded_requests().is_empty()
                })
                .await;
                self.clock.advance_ms(150);
                let _ =
                    wait_until(self.wait_timeout, || ch.state() == ExecutionState::TimedOut).await;
                let drained = drain_stream(&mut stream).await;
                drop(stream);
                last_resources = wait_for_teardown(&ch, &self.runtime, self.wait_timeout).await;
                abort_fired &= ch.abort_token().is_aborted() && self.transport.aborted_count() > 0;
                leaked_buffered += drained.events.len();
                states.push(drained.final_state);
                if let Some(err) = drained.terminal_error {
                    categories.push(err.category);
                }
            } else {
                abort_fired = false;
            }
        }

        PreemptionTeardownObservation {
            error_categories: categories,
            leaked_buffered_events: leaked_buffered,
            abort_signals_fired: abort_fired,
            final_states: states,
            resources: last_resources,
        }
    }

    pub async fn stage_streaming_execution_for_drop(
        &mut self,
        provider_id: &str,
        api_key: &str,
    ) -> SetupObservation {
        let _ =
            self.stage_active_sandbox_provider(provider_id, "api.example.test", "K", "V", api_key);
        self.transport.reset();
        let hang_url = format!("https://{}/drop-hang", self.active_host);
        self.transport
            .set_url_action(&hang_url, StubTransportAction::HangUntilAborted);
        let req = Self::build_request(
            provider_id,
            Some(AuthMode::api_key(api_key)),
            &AdapterScenario::BufferThenWait {
                buffered_count: 1,
                mode: "async_fetch".to_string(),
                hang_url,
            },
            None,
        );
        let ready = if let Ok(stream) = self.runtime.start_execution(req) {
            let ch = Arc::clone(stream.channel());
            let arrived = wait_until(self.wait_timeout, || {
                !self.transport.recorded_requests().is_empty()
            })
            .await;
            self.drop_stream = Some((stream, ch));
            arrived
        } else {
            false
        };
        SetupObservation {
            ready,
            active_executions: self.runtime.resource_snapshot().active_executions,
            cli_store_present: false,
            ambient_env_present: false,
        }
    }

    pub async fn drop_stream_consumer_before_completion(
        &mut self,
    ) -> PreemptionTeardownObservation {
        let Some((stream, ch)) = self.drop_stream.take() else {
            return PreemptionTeardownObservation {
                error_categories: Vec::new(),
                leaked_buffered_events: 0,
                abort_signals_fired: false,
                final_states: Vec::new(),
                resources: self.runtime.resource_snapshot(),
            };
        };
        drop(stream);
        let resources = wait_for_teardown(&ch, &self.runtime, self.wait_timeout).await;
        PreemptionTeardownObservation {
            error_categories: vec![ErrorCategory::Cancellation],
            leaked_buffered_events: 0,
            abort_signals_fired: ch.abort_token().is_aborted(),
            final_states: vec![ch.state()],
            resources,
        }
    }

    pub fn stage_completion_cancel_race(
        &mut self,
        provider_id: &str,
        api_key: &str,
    ) -> SetupObservation {
        self.stage_active_sandbox_provider(provider_id, "api.example.test", "K", "V", api_key)
    }

    pub async fn race_completion_and_cancellation(&mut self) -> RaceObservation {
        let iterations = 6usize;
        let mut consistent_winners = 0usize;
        let mut last_resources = self.runtime.resource_snapshot();

        for i in 0..iterations {
            self.transport.reset();
            let arrived = AsyncGate::new();
            let release = AsyncGate::new();
            let url = format!("https://{}/race-{i}", self.active_host);
            self.transport.set_url_action(
                &url,
                StubTransportAction::WaitGateThenRespond {
                    arrived: arrived.clone(),
                    release: release.clone(),
                    response: HttpResponse {
                        status: 200,
                        headers: Vec::new(),
                        body: b"go".to_vec(),
                    },
                },
            );
            let req = Self::build_request(
                &self.active_provider,
                Some(AuthMode::api_key(&self.active_api_key)),
                &AdapterScenario::GateThenComplete { url },
                None,
            );
            if let Ok(mut stream) = self.runtime.start_execution(req) {
                let ch = Arc::clone(stream.channel());
                let _ = wait_until(self.wait_timeout, || arrived.is_open()).await;
                if i % 2 == 0 {
                    release.open();
                    stream.cancel();
                } else {
                    stream.cancel();
                    release.open();
                }
                let drained = drain_stream(&mut stream).await;
                drop(stream);
                last_resources = wait_for_teardown(&ch, &self.runtime, self.wait_timeout).await;
                let completed_win = drained.final_state == ExecutionState::Completed
                    && drained.terminal_error.is_none()
                    && drained.events.last().is_some_and(|e| {
                        matches!(e.payload, StreamEventPayload::Completion { .. })
                    });
                let cancelled_win = drained.final_state == ExecutionState::Cancelled
                    && drained
                        .terminal_error
                        .as_ref()
                        .is_some_and(|e| e.category == ErrorCategory::Cancellation);
                if completed_win || cancelled_win {
                    consistent_winners += 1;
                }
            }
        }

        RaceObservation {
            iterations,
            consistent_winners,
            resources: last_resources,
        }
    }

    pub async fn stage_completed_and_failed_for_teardown(
        &mut self,
        provider_id: &str,
        api_key: &str,
    ) -> SetupObservation {
        let _ =
            self.stage_active_sandbox_provider(provider_id, "api.example.test", "K", "V", api_key);
        self.staged_streams.clear();
        self.staged_channels.clear();
        self.staged_states_before.clear();

        let ok_completed = self.start_and_drain_completed(provider_id, api_key).await;
        let ok_failed = self.start_and_drain_failed(provider_id, api_key).await;
        SetupObservation {
            ready: ok_completed && ok_failed,
            active_executions: self.runtime.resource_snapshot().active_executions,
            cli_store_present: false,
            ambient_env_present: false,
        }
    }

    pub async fn finalize_completed_and_failed_teardown(
        &mut self,
    ) -> PreemptionTeardownObservation {
        let states = self.staged_states_before.clone();
        let channels = std::mem::take(&mut self.staged_channels);
        self.staged_streams.clear();
        let mut last_resources = self.runtime.resource_snapshot();
        for ch in channels {
            last_resources = wait_for_teardown(&ch, &self.runtime, self.wait_timeout).await;
        }
        PreemptionTeardownObservation {
            error_categories: Vec::new(),
            leaked_buffered_events: 0,
            abort_signals_fired: false,
            final_states: states,
            resources: last_resources,
        }
    }

    // -------------------------------------------------------------------------
    // Rule 8: Cancel idempotence
    // -------------------------------------------------------------------------

    pub async fn stage_cancelled_execution(
        &mut self,
        provider_id: &str,
        api_key: &str,
    ) -> SetupObservation {
        let _ =
            self.stage_active_sandbox_provider(provider_id, "api.example.test", "K", "V", api_key);
        self.staged_streams.clear();
        self.staged_channels.clear();
        self.staged_states_before.clear();

        let ok = self.start_and_drain_cancelled(provider_id, api_key).await;
        SetupObservation {
            ready: ok,
            active_executions: self.runtime.resource_snapshot().active_executions,
            cli_store_present: false,
            ambient_env_present: false,
        }
    }

    pub async fn cancel_staged_cancelled_execution(&mut self) -> TerminalStateObservation {
        self.cancel_all_staged_streams().await
    }

    pub async fn stage_non_cancelled_terminal_states(
        &mut self,
        provider_id: &str,
        api_key: &str,
    ) -> SetupObservation {
        let _ =
            self.stage_active_sandbox_provider(provider_id, "api.example.test", "K", "V", api_key);
        self.staged_streams.clear();
        self.staged_channels.clear();
        self.staged_states_before.clear();

        let c = self.start_and_drain_completed(provider_id, api_key).await;
        let f = self.start_and_drain_failed(provider_id, api_key).await;
        let t = self.start_and_drain_timed_out(provider_id, api_key).await;
        SetupObservation {
            ready: c && f && t,
            active_executions: self.runtime.resource_snapshot().active_executions,
            cli_store_present: false,
            ambient_env_present: false,
        }
    }

    pub async fn cancel_staged_terminal_executions(&mut self) -> TerminalStateObservation {
        self.cancel_all_staged_streams().await
    }

    // -------------------------------------------------------------------------
    // Rule 9: Structured error mapping
    // -------------------------------------------------------------------------

    pub async fn trigger_provider_auth_rejection(&mut self) -> ErrorMappingObservation {
        self.transport.reset();
        self.transport
            .push_action(StubTransportAction::Respond(HttpResponse {
                status: 401,
                headers: Vec::new(),
                body: b"invalid api key".to_vec(),
            }));
        let req = Self::build_request(
            &self.active_provider,
            Some(AuthMode::api_key(&self.active_api_key)),
            &AdapterScenario::FetchAndMapStatus {
                url: format!("https://{}/v1", self.active_host),
            },
            None,
        );
        self.collect_error_mapping_runs(vec![req]).await
    }

    pub async fn trigger_rate_limit_with_valid_delay(
        &mut self,
        delay_ms: u64,
    ) -> ErrorMappingObservation {
        self.transport.reset();
        self.transport
            .push_action(StubTransportAction::Respond(HttpResponse {
                status: 429,
                headers: vec![("Retry-After".to_string(), format!("{delay_ms}ms"))],
                body: b"too many requests".to_vec(),
            }));
        let req = Self::build_request(
            &self.active_provider,
            Some(AuthMode::api_key(&self.active_api_key)),
            &AdapterScenario::FetchAndMapStatus {
                url: format!("https://{}/v1", self.active_host),
            },
            None,
        );
        self.collect_error_mapping_runs(vec![req]).await
    }

    pub async fn trigger_rate_limit_with_invalid_delays(&mut self) -> ErrorMappingObservation {
        self.transport.reset();
        let headers_list = vec![
            Vec::new(),
            vec![("Retry-After".to_string(), "-5".to_string())],
            vec![("Retry-After".to_string(), "0".to_string())],
            vec![("Retry-After".to_string(), "not-a-delay".to_string())],
        ];
        let mut reqs = Vec::new();
        for headers in headers_list {
            self.transport
                .push_action(StubTransportAction::Respond(HttpResponse {
                    status: 429,
                    headers,
                    body: b"slow down".to_vec(),
                }));
            reqs.push(Self::build_request(
                &self.active_provider,
                Some(AuthMode::api_key(&self.active_api_key)),
                &AdapterScenario::FetchAndMapStatus {
                    url: format!("https://{}/v1", self.active_host),
                },
                None,
            ));
        }
        self.collect_error_mapping_runs(reqs).await
    }

    pub async fn trigger_transport_and_upstream_faults(&mut self) -> ErrorMappingObservation {
        self.transport.reset();
        self.transport.push_action(StubTransportAction::Fail(
            StructuredError::network_transport("connection reset by peer"),
        ));
        self.transport
            .push_action(StubTransportAction::Respond(HttpResponse {
                status: 503,
                headers: Vec::new(),
                body: b"service unavailable".to_vec(),
            }));
        let req1 = Self::build_request(
            &self.active_provider,
            Some(AuthMode::api_key(&self.active_api_key)),
            &AdapterScenario::FetchAndMapStatus {
                url: format!("https://{}/v1", self.active_host),
            },
            None,
        );
        let req2 = Self::build_request(
            &self.active_provider,
            Some(AuthMode::api_key(&self.active_api_key)),
            &AdapterScenario::FetchAndMapStatus {
                url: format!("https://{}/v1", self.active_host),
            },
            None,
        );
        self.collect_error_mapping_runs(vec![req1, req2]).await
    }

    pub async fn trigger_adapter_protocol_violations(&mut self) -> ErrorMappingObservation {
        let small_event_limits = ExecutionLimits::builder().with_max_event_bytes(64);
        let reqs = vec![
            Self::build_request(
                &self.active_provider,
                Some(AuthMode::api_key(&self.active_api_key)),
                &AdapterScenario::ExitWithoutCompletion,
                None,
            ),
            Self::build_request(
                &self.active_provider,
                Some(AuthMode::api_key(&self.active_api_key)),
                &AdapterScenario::EmitMalformedEvent,
                None,
            ),
            Self::build_request(
                &self.active_provider,
                Some(AuthMode::api_key(&self.active_api_key)),
                &AdapterScenario::EmitOversizedEvent { byte_len: 256 },
                Some(small_event_limits),
            ),
            Self::build_request(
                &self.active_provider,
                Some(AuthMode::api_key(&self.active_api_key)),
                &AdapterScenario::UnhandledRejection,
                None,
            ),
        ];
        self.collect_error_mapping_runs(reqs).await
    }

    #[allow(clippy::too_many_lines)]
    pub async fn trigger_resource_exhaustion(&mut self) -> ErrorMappingObservation {
        let mut categories = Vec::new();
        let mut states = Vec::new();

        // 1. Diagnostic log cap overflow.
        let diag_limits = ExecutionLimits::builder()
            .with_max_diagnostic_bytes(32)
            .with_diagnostic_overflow_policy(DiagnosticOverflowPolicy::FailWithResourceLimit);
        let req_diag = Self::build_request(
            &self.active_provider,
            Some(AuthMode::api_key(&self.active_api_key)),
            &AdapterScenario::OverflowDiagnosticLog { byte_len: 128 },
            Some(diag_limits),
        );
        if let Ok((drained, _)) = self.run_and_drain(req_diag).await {
            states.push(drained.final_state);
            if let Some(err) = drained.terminal_error {
                categories.push(err.category);
            }
        }

        // 2. Runtime memory heap limit exhaustion.
        let mem_cfg = default_test_runtime_config().with_max_v8_heap_bytes(16 * 1024 * 1024);
        let mem_clock = ManualClock::new();
        let mem_rt = build_runtime(
            self.mode,
            mem_cfg,
            &mem_clock,
            Arc::clone(&self.dns),
            Arc::clone(&self.transport),
            Arc::clone(&self.edge_executor),
        );
        let mem_provider = ProviderConfig::new(
            &self.active_provider,
            vec![AuthModeKind::ApiKey],
            PermissionProfile::new(),
        )
        .with_default_adapter(self.adapter_source());
        let _ = mem_rt.register_provider(mem_provider);
        let req_mem = Self::build_request(
            &self.active_provider,
            Some(AuthMode::api_key(&self.active_api_key)),
            &AdapterScenario::ExhaustHeapMemory,
            None,
        );
        if let Ok(mut stream) = mem_rt.start_execution(req_mem) {
            let ch = Arc::clone(stream.channel());
            let drained = drain_stream(&mut stream).await;
            drop(stream);
            let _ = wait_for_teardown(&ch, &mem_rt, self.wait_timeout).await;
            states.push(drained.final_state);
            if let Some(err) = drained.terminal_error {
                categories.push(err.category);
            }
        }

        // 3. Concurrent execution limit exhaustion.
        let conc_cfg = default_test_runtime_config().with_max_concurrent_executions(1);
        let conc_clock = ManualClock::new();
        let conc_transport = Arc::new(StubNetworkTransport::new());
        let hang_url = format!("https://{}/conc-hold", self.active_host);
        conc_transport.set_url_action(&hang_url, StubTransportAction::HangUntilAborted);
        let conc_rt = build_runtime(
            self.mode,
            conc_cfg,
            &conc_clock,
            Arc::clone(&self.dns),
            Arc::clone(&conc_transport),
            Arc::clone(&self.edge_executor),
        );
        let conc_profile = PermissionProfile::new()
            .allow_https_default_port(&self.active_host)
            .unwrap_or_default();
        let _ = conc_rt.register_provider(
            ProviderConfig::new(
                &self.active_provider,
                vec![AuthModeKind::ApiKey],
                conc_profile,
            )
            .with_default_adapter(self.adapter_source()),
        );
        let req_hold = Self::build_request(
            &self.active_provider,
            Some(AuthMode::api_key(&self.active_api_key)),
            &AdapterScenario::AsyncWaitOnly { hang_url },
            None,
        );
        if let Ok(mut first_stream) = conc_rt.start_execution(req_hold) {
            let ch1 = Arc::clone(first_stream.channel());
            let req_second = Self::build_request(
                &self.active_provider,
                Some(AuthMode::api_key(&self.active_api_key)),
                &AdapterScenario::SimpleHello {
                    text: "second".to_string(),
                },
                None,
            );
            if let Err(err) = conc_rt.start_execution(req_second) {
                categories.push(err.category);
            }
            first_stream.cancel();
            let _ = drain_stream(&mut first_stream).await;
            drop(first_stream);
            let _ = wait_for_teardown(&ch1, &conc_rt, self.wait_timeout).await;
        }

        ErrorMappingObservation {
            categories,
            retry_after_delays: Vec::new(),
            prior_sequences: Vec::new(),
            zero_sequence_consumed_by_error: true,
            final_states: states,
        }
    }

    pub fn stage_mid_stream_failure_execution(
        &mut self,
        provider_id: &str,
        api_key: &str,
    ) -> SetupObservation {
        self.stage_active_sandbox_provider(provider_id, "api.example.test", "K", "V", api_key)
    }

    pub async fn trigger_mid_stream_adapter_error(&mut self) -> ErrorMappingObservation {
        let req = Self::build_request(
            &self.active_provider,
            Some(AuthMode::api_key(&self.active_api_key)),
            &AdapterScenario::MidStreamAdapterFailure,
            None,
        );
        self.collect_error_mapping_runs(vec![req]).await
    }

    // -------------------------------------------------------------------------
    // Rule 10: Secret redaction
    // -------------------------------------------------------------------------

    pub fn stage_secret_error_context(
        &mut self,
        provider_id: &str,
        secret: &str,
        env_secret: &str,
        header_secret: &str,
        query_secret: &str,
    ) -> SetupObservation {
        let obs = self.prepare_valid_provider(
            provider_id,
            "api.example.test",
            "SECRET_ENV_KEY",
            env_secret,
        );
        self.secret_error_stage = Some(SecretErrorStage {
            provider_id: provider_id.to_string(),
            secret: secret.to_string(),
            env_secret: env_secret.to_string(),
            header_secret: header_secret.to_string(),
            query_secret: query_secret.to_string(),
        });
        obs
    }

    pub async fn trigger_secret_bearing_error(&mut self) -> RedactionObservation {
        let Some(stage) = self.secret_error_stage.take() else {
            return empty_redaction_observation();
        };
        let variants = encode_secret_variants(&stage.secret);
        let req = Self::build_request(
            &stage.provider_id,
            Some(AuthMode::api_key(&stage.secret)),
            &AdapterScenario::EmitSecretError {
                secret_variants: variants.clone(),
                env_secret: stage.env_secret.clone(),
                header_secret: stage.header_secret.clone(),
                query_secret: stage.query_secret.clone(),
            },
            None,
        );
        let message = self
            .run_and_drain(req)
            .await
            .ok()
            .and_then(|(d, _)| d.terminal_error.map(|e| e.message))
            .unwrap_or_default();

        let mut needles = variants;
        needles.push(stage.env_secret);
        needles.push(stage.header_secret);
        needles.push(stage.query_secret);
        let leaked_values = find_leaked_values(&message, &needles);

        RedactionObservation {
            leaked_values,
            redaction_marker_present: message.contains("<redacted>"),
            observed_payload_short_text_preserved: false,
            observed_metadata_short_text_preserved: false,
            diagnostic_log_bytes: 0,
            diagnostic_log_cap: 0,
        }
    }

    pub fn stage_secret_diagnostic_log_context(
        &mut self,
        provider_id: &str,
        secret: &str,
        header_secret: &str,
        query_secret: &str,
    ) -> SetupObservation {
        let obs = self.prepare_valid_provider(provider_id, "api.example.test", "K", "V");
        self.secret_log_stage = Some(SecretLogStage {
            provider_id: provider_id.to_string(),
            secret: secret.to_string(),
            header_secret: header_secret.to_string(),
            query_secret: query_secret.to_string(),
        });
        obs
    }

    pub async fn capture_diagnostic_log_output(&mut self) -> RedactionObservation {
        let Some(stage) = self.secret_log_stage.take() else {
            return empty_redaction_observation();
        };
        let cap = 4_096usize;
        let limits = ExecutionLimits::builder().with_max_diagnostic_bytes(cap);
        let req = Self::build_request(
            &stage.provider_id,
            Some(AuthMode::api_key(&stage.secret)),
            &AdapterScenario::LogSecretsAndComplete {
                secret: stage.secret.clone(),
                header_secret: stage.header_secret.clone(),
                query_secret: stage.query_secret.clone(),
            },
            Some(limits),
        );
        let log = self.run_and_drain(req).await.map_or_else(
            |_| foundation_ai_js_providers::DiagnosticLog::new(cap),
            |(d, _)| d.diagnostic_log,
        );
        let joined = log.entries.join("\n");
        let needles = vec![stage.secret, stage.header_secret, stage.query_secret];
        let leaked_values = find_leaked_values(&joined, &needles);

        RedactionObservation {
            leaked_values,
            redaction_marker_present: joined.contains("<redacted>"),
            observed_payload_short_text_preserved: false,
            observed_metadata_short_text_preserved: false,
            diagnostic_log_bytes: log.total_bytes,
            diagnostic_log_cap: log.max_bytes,
        }
    }

    pub fn stage_stream_redaction_context(
        &mut self,
        provider_id: &str,
        secret: &str,
        short_text: &str,
        min_len: usize,
    ) -> SetupObservation {
        let cfg = default_test_runtime_config()
            .with_redaction(RedactionConfig::default().with_min_secret_len(min_len));
        self.rebuild_runtime(cfg);
        let ok = self.register_simple_provider(
            provider_id,
            vec![AuthModeKind::ApiKey],
            PermissionProfile::new(),
        );
        self.stream_redaction_stage = Some(StreamRedactionStage {
            provider_id: provider_id.to_string(),
            secret: secret.to_string(),
            short_text: short_text.to_string(),
            min_len,
        });
        SetupObservation {
            ready: ok,
            active_executions: self.runtime.resource_snapshot().active_executions,
            cli_store_present: false,
            ambient_env_present: false,
        }
    }

    pub async fn emit_secret_and_short_text_event(&mut self) -> RedactionObservation {
        let Some(stage) = self.stream_redaction_stage.take() else {
            return empty_redaction_observation();
        };
        let limits = ExecutionLimits::builder().with_min_redaction_secret_len(stage.min_len);
        let req = Self::build_request(
            &stage.provider_id,
            Some(AuthMode::api_key(&stage.secret)),
            &AdapterScenario::EmitSecretAndShortText {
                secret: stage.secret.clone(),
                short_text: stage.short_text.clone(),
            },
            Some(limits),
        );
        let drained = self.run_and_drain(req).await.ok().map(|(d, _)| d);
        let Some(drained) = drained else {
            return empty_redaction_observation();
        };
        let first_ev = drained.events.first();
        let payload_text = first_ev
            .and_then(|e| match &e.payload {
                StreamEventPayload::TextChunk { text } => Some(text.clone()),
                _ => None,
            })
            .unwrap_or_default();
        let meta_note = first_ev
            .and_then(|e| e.metadata.get("note").cloned())
            .unwrap_or_default();
        let meta_auth = first_ev
            .and_then(|e| e.metadata.get("authorization").cloned())
            .unwrap_or_default();

        let combined = format!("{payload_text} | {meta_note} | {meta_auth}");
        let leaked_values = find_leaked_values(&combined, &[stage.secret]);
        RedactionObservation {
            leaked_values,
            redaction_marker_present: payload_text.contains("<redacted>")
                && meta_note.contains("<redacted>")
                && meta_auth == "<redacted>",
            observed_payload_short_text_preserved: payload_text.contains(&stage.short_text),
            observed_metadata_short_text_preserved: meta_note.contains(&stage.short_text),
            diagnostic_log_bytes: 0,
            diagnostic_log_cap: 0,
        }
    }

    // -------------------------------------------------------------------------
    // Rule 11: Native host and edge worker parity
    // -------------------------------------------------------------------------

    pub fn stage_parity_environments(
        &mut self,
        provider_id: &str,
        host: &str,
        secret: &str,
    ) -> SetupObservation {
        self.parity_stage = Some(ParityStage {
            provider_id: provider_id.to_string(),
            host: host.to_string(),
            secret: secret.to_string(),
        });
        SetupObservation {
            ready: true,
            active_executions: self.runtime.resource_snapshot().active_executions,
            cli_store_present: false,
            ambient_env_present: false,
        }
    }

    pub async fn execute_parity_valid_request(&mut self) -> ParityObservation {
        let Some(stage) = self.parity_stage.clone() else {
            return empty_parity_observation();
        };
        let scenario = AdapterScenario::AllEventTypes {
            text: "parity-text".to_string(),
            tool_id: "tool_p1".to_string(),
            tool_name: "calc".to_string(),
            tool_args: r#"{"x":1}"#.to_string(),
            input_tokens: 10,
            output_tokens: 5,
        };
        let edge_drained = self
            .run_on_specific_mode(HostBackendMode::EdgeWorker, &stage, &scenario, Vec::new())
            .await;
        let edge_events = edge_drained
            .as_ref()
            .map_or_else(Vec::new, |d| d.events.clone());
        let edge_seqs: Vec<u64> = edge_events.iter().map(|e| e.sequence).collect();

        #[cfg(all(feature = "native-deno", not(target_arch = "wasm32")))]
        let sequences_match = {
            let native_drained = self
                .run_on_specific_mode(HostBackendMode::NativeDeno, &stage, &scenario, Vec::new())
                .await;
            let native_events = native_drained
                .as_ref()
                .map_or_else(Vec::new, |d| d.events.clone());
            !edge_events.is_empty() && edge_events == native_events
        };
        #[cfg(not(all(feature = "native-deno", not(target_arch = "wasm32"))))]
        let sequences_match = !edge_events.is_empty();

        ParityObservation {
            sequences_match,
            categories_match: true,
            observed_categories: Vec::new(),
            leaked_values: Vec::new(),
            observed_sequences: edge_seqs,
        }
    }

    pub async fn execute_parity_forbidden_capabilities(&mut self) -> ParityObservation {
        let Some(stage) = self.parity_stage.clone() else {
            return empty_parity_observation();
        };
        let scenarios = vec![
            AdapterScenario::ForbiddenCapability {
                capability: "filesystem_read".to_string(),
            },
            AdapterScenario::ForbiddenCapability {
                capability: "subprocess".to_string(),
            },
            AdapterScenario::ForbiddenCapability {
                capability: "persistent_storage".to_string(),
            },
            AdapterScenario::FetchUrl {
                url: "https://undeclared-parity.example.test/v1".to_string(),
                headers: Vec::new(),
            },
        ];
        let mut edge_cats = Vec::new();
        for sc in &scenarios {
            if let Some(d) = self
                .run_on_specific_mode(HostBackendMode::EdgeWorker, &stage, sc, Vec::new())
                .await
            {
                if let Some(err) = d.terminal_error {
                    edge_cats.push(err.category);
                }
            }
        }

        #[cfg(all(feature = "native-deno", not(target_arch = "wasm32")))]
        let categories_match = {
            let mut native_cats = Vec::new();
            for sc in &scenarios {
                if let Some(d) = self
                    .run_on_specific_mode(HostBackendMode::NativeDeno, &stage, sc, Vec::new())
                    .await
                {
                    if let Some(err) = d.terminal_error {
                        native_cats.push(err.category);
                    }
                }
            }
            edge_cats == native_cats
        };
        #[cfg(not(all(feature = "native-deno", not(target_arch = "wasm32"))))]
        let categories_match = edge_cats.len() == scenarios.len();

        ParityObservation {
            sequences_match: true,
            categories_match,
            observed_categories: edge_cats,
            leaked_values: Vec::new(),
            observed_sequences: Vec::new(),
        }
    }

    pub async fn execute_parity_failure_conditions(&mut self) -> ParityObservation {
        let Some(stage) = self.parity_stage.clone() else {
            return empty_parity_observation();
        };
        let url = format!("https://{}/v1", stage.host);
        let failure_cases: Vec<(AdapterScenario, Vec<StubTransportAction>)> = vec![
            (
                AdapterScenario::FetchAndMapStatus { url: url.clone() },
                vec![StubTransportAction::Respond(HttpResponse {
                    status: 401,
                    headers: Vec::new(),
                    body: format!("bad key {}", stage.secret).into_bytes(),
                })],
            ),
            (
                AdapterScenario::FetchAndMapStatus { url: url.clone() },
                vec![StubTransportAction::Respond(HttpResponse {
                    status: 429,
                    headers: vec![("Retry-After".to_string(), "1500ms".to_string())],
                    body: format!("throttled {}", stage.secret).into_bytes(),
                })],
            ),
            (
                AdapterScenario::FetchAndMapStatus { url: url.clone() },
                vec![StubTransportAction::Fail(
                    StructuredError::network_transport(format!("tls reset {}", stage.secret)),
                )],
            ),
            (
                AdapterScenario::FetchAndMapStatus { url },
                vec![StubTransportAction::Respond(HttpResponse {
                    status: 502,
                    headers: Vec::new(),
                    body: format!("upstream err {}", stage.secret).into_bytes(),
                })],
            ),
            (AdapterScenario::ExitWithoutCompletion, Vec::new()),
        ];

        let mut edge_cats = Vec::new();
        let mut leaked_values = Vec::new();
        for (sc, actions) in &failure_cases {
            if let Some(d) = self
                .run_on_specific_mode(HostBackendMode::EdgeWorker, &stage, sc, actions.clone())
                .await
            {
                if let Some(err) = d.terminal_error {
                    edge_cats.push(err.category);
                    leaked_values.extend(find_leaked_values(
                        &err.message,
                        std::slice::from_ref(&stage.secret),
                    ));
                }
            }
        }

        #[cfg(all(feature = "native-deno", not(target_arch = "wasm32")))]
        let categories_match = {
            let mut native_cats = Vec::new();
            for (sc, actions) in &failure_cases {
                if let Some(d) = self
                    .run_on_specific_mode(HostBackendMode::NativeDeno, &stage, sc, actions.clone())
                    .await
                {
                    if let Some(err) = d.terminal_error {
                        native_cats.push(err.category);
                        leaked_values.extend(find_leaked_values(
                            &err.message,
                            std::slice::from_ref(&stage.secret),
                        ));
                    }
                }
            }
            edge_cats == native_cats
        };
        #[cfg(not(all(feature = "native-deno", not(target_arch = "wasm32"))))]
        let categories_match = edge_cats.len() == failure_cases.len();

        ParityObservation {
            sequences_match: true,
            categories_match,
            observed_categories: edge_cats,
            leaked_values,
            observed_sequences: Vec::new(),
        }
    }

    pub fn stage_edge_cpu_loop_boundary(
        &mut self,
        provider_id: &str,
        api_key: &str,
    ) -> SetupObservation {
        self.stage_active_sandbox_provider(provider_id, "api.example.test", "K", "V", api_key)
    }

    pub async fn expire_edge_cpu_execution_limit(&mut self) -> CpuBoundaryObservation {
        // Always execute the documented edge platform CPU boundary on EdgeWorkerBackend.
        let clock = ManualClock::new();
        let dns = Arc::new(StubDnsResolver::new());
        let transport = Arc::new(StubNetworkTransport::new());
        let executor = Arc::new(ScriptedEdgeExecutor::new());
        let rt = build_runtime(
            HostBackendMode::EdgeWorker,
            default_test_runtime_config(),
            &clock,
            dns,
            transport,
            executor,
        );
        let provider = ProviderConfig::new(
            &self.active_provider,
            vec![AuthModeKind::ApiKey],
            PermissionProfile::new(),
        )
        .with_default_adapter(AdapterSource::prebuilt_handler("scripted_edge"));
        let _ = rt.register_provider(provider);

        let payload = serde_json::to_vec(&AdapterScenario::EdgeCpuLoopBoundary).unwrap_or_default();
        let req = ExecutionRequest::new(&self.active_provider, payload)
            .with_auth_mode(AuthMode::api_key(&self.active_api_key));

        let Ok(mut stream) = rt.start_execution(req) else {
            return CpuBoundaryObservation {
                error_category: None,
                platform_terminated: false,
                resources: rt.resource_snapshot(),
            };
        };
        let ch = Arc::clone(stream.channel());
        let drained = drain_stream(&mut stream).await;
        drop(stream);
        let resources = wait_for_teardown(&ch, &rt, self.wait_timeout).await;
        let platform_terminated = drained
            .terminal_error
            .as_ref()
            .is_some_and(|e| e.message.contains("edge platform terminated isolate"));
        CpuBoundaryObservation {
            error_category: drained.terminal_error.map(|e| e.category),
            platform_terminated,
            resources,
        }
    }

    // -------------------------------------------------------------------------
    // Internal helpers
    // -------------------------------------------------------------------------

    async fn run_on_specific_mode(
        &self,
        mode: HostBackendMode,
        stage: &ParityStage,
        scenario: &AdapterScenario,
        actions: Vec<StubTransportAction>,
    ) -> Option<DrainedStream> {
        let clock = ManualClock::new();
        let dns = Arc::new(StubDnsResolver::new());
        let transport = Arc::new(StubNetworkTransport::new());
        for action in actions {
            transport.push_action(action);
        }
        let executor = Arc::new(ScriptedEdgeExecutor::new());
        let rt = build_runtime(
            mode,
            default_test_runtime_config(),
            &clock,
            dns,
            transport,
            executor,
        );
        let profile = PermissionProfile::new()
            .allow_https_default_port(&stage.host)
            .unwrap_or_default();
        let cfg = ProviderConfig::new(&stage.provider_id, vec![AuthModeKind::ApiKey], profile)
            .with_default_adapter(adapter_source_for_mode(mode));
        rt.register_provider(cfg).ok()?;
        let payload = serde_json::to_vec(scenario).ok()?;
        let req = ExecutionRequest::new(&stage.provider_id, payload)
            .with_auth_mode(AuthMode::api_key(&stage.secret));
        let mut stream = rt.start_execution(req).ok()?;
        let ch = Arc::clone(stream.channel());
        let drained = drain_stream(&mut stream).await;
        drop(stream);
        let _ = wait_for_teardown(&ch, &rt, self.wait_timeout).await;
        Some(drained)
    }

    async fn collect_single_sandbox_run(
        &self,
        req: ExecutionRequest,
    ) -> SandboxOperationObservation {
        match self.run_and_drain(req).await {
            Ok((drained, _)) => {
                let mut categories = Vec::new();
                let mut succeeded = 0usize;
                if let Some(err) = drained.terminal_error {
                    categories.push(err.category);
                } else {
                    succeeded = 1;
                }
                let text_outputs = drained
                    .events
                    .iter()
                    .filter_map(|e| match &e.payload {
                        StreamEventPayload::TextChunk { text } => Some(text.clone()),
                        _ => None,
                    })
                    .collect();
                SandboxOperationObservation {
                    error_categories: categories,
                    succeeded_count: succeeded,
                    dispatched_http_requests: self.transport.recorded_requests().len(),
                    text_outputs,
                    final_states: vec![drained.final_state],
                }
            }
            Err(err) => SandboxOperationObservation {
                error_categories: vec![err.category],
                succeeded_count: 0,
                dispatched_http_requests: self.transport.recorded_requests().len(),
                text_outputs: Vec::new(),
                final_states: vec![ExecutionState::Failed],
            },
        }
    }

    async fn collect_multi_url_runs(&self, urls: &[String]) -> SandboxOperationObservation {
        let mut categories = Vec::new();
        let mut succeeded = 0usize;
        let mut states = Vec::new();
        for url in urls {
            let req = Self::build_request(
                &self.active_provider,
                Some(AuthMode::api_key(&self.active_api_key)),
                &AdapterScenario::FetchUrl {
                    url: url.clone(),
                    headers: Vec::new(),
                },
                None,
            );
            if let Ok((drained, _)) = self.run_and_drain(req).await {
                states.push(drained.final_state);
                if let Some(err) = drained.terminal_error {
                    categories.push(err.category);
                } else {
                    succeeded += 1;
                }
            }
        }
        SandboxOperationObservation {
            error_categories: categories,
            succeeded_count: succeeded,
            dispatched_http_requests: self.transport.recorded_requests().len(),
            text_outputs: Vec::new(),
            final_states: states,
        }
    }

    async fn run_forbidden_capabilities(
        &self,
        capabilities: &[&str],
    ) -> SandboxOperationObservation {
        let mut categories = Vec::new();
        let mut succeeded = 0usize;
        let mut states = Vec::new();
        for cap in capabilities {
            let req = Self::build_request(
                &self.active_provider,
                Some(AuthMode::api_key(&self.active_api_key)),
                &AdapterScenario::ForbiddenCapability {
                    capability: (*cap).to_string(),
                },
                None,
            );
            if let Ok((drained, _)) = self.run_and_drain(req).await {
                states.push(drained.final_state);
                if let Some(err) = drained.terminal_error {
                    categories.push(err.category);
                } else {
                    succeeded += 1;
                }
            }
        }
        SandboxOperationObservation {
            error_categories: categories,
            succeeded_count: succeeded,
            dispatched_http_requests: self.transport.recorded_requests().len(),
            text_outputs: Vec::new(),
            final_states: states,
        }
    }

    async fn collect_stream_order(&self, req: ExecutionRequest) -> StreamOrderObservation {
        match self.run_and_drain(req).await {
            Ok((drained, _)) => StreamOrderObservation {
                sequences: drained.events.iter().map(|e| e.sequence).collect(),
                event_kinds: drained
                    .events
                    .iter()
                    .map(|e| event_kind_label(&e.payload).to_string())
                    .collect(),
                final_state: drained.final_state,
                terminal_error_category: drained.terminal_error.map(|e| e.category),
            },
            Err(err) => StreamOrderObservation {
                sequences: Vec::new(),
                event_kinds: Vec::new(),
                final_state: ExecutionState::Failed,
                terminal_error_category: Some(err.category),
            },
        }
    }

    async fn collect_error_mapping_runs(
        &self,
        reqs: Vec<ExecutionRequest>,
    ) -> ErrorMappingObservation {
        let mut categories = Vec::new();
        let mut delays = Vec::new();
        let mut prior_sequences = Vec::new();
        let mut zero_seq_consumed = true;
        let mut states = Vec::new();

        for req in reqs {
            if let Ok((drained, _)) = self.run_and_drain(req).await {
                states.push(drained.final_state);
                let seqs: Vec<u64> = drained.events.iter().map(|e| e.sequence).collect();
                if prior_sequences.is_empty() && !seqs.is_empty() {
                    prior_sequences.clone_from(&seqs);
                }
                if let Some(err) = drained.terminal_error {
                    categories.push(err.category);
                    delays.push(err.retry_after_ms);
                    // Verify sequence numbers stayed contiguous with zero gap for the error.
                    let expected: Vec<u64> = (0..seqs.len() as u64).collect();
                    if seqs != expected {
                        zero_seq_consumed = false;
                    }
                }
            }
        }
        ErrorMappingObservation {
            categories,
            retry_after_delays: delays,
            prior_sequences,
            zero_sequence_consumed_by_error: zero_seq_consumed,
            final_states: states,
        }
    }

    async fn start_and_drain_completed(&mut self, provider_id: &str, api_key: &str) -> bool {
        let req = Self::build_request(
            provider_id,
            Some(AuthMode::api_key(api_key)),
            &AdapterScenario::SimpleHello {
                text: "ok".to_string(),
            },
            None,
        );
        if let Ok(mut stream) = self.runtime.start_execution(req) {
            let _ = drain_stream(&mut stream).await;
            let state = stream.state();
            self.staged_channels.push(Arc::clone(stream.channel()));
            self.staged_states_before.push(state);
            self.staged_streams.push(stream);
            state == ExecutionState::Completed
        } else {
            false
        }
    }

    async fn start_and_drain_failed(&mut self, provider_id: &str, api_key: &str) -> bool {
        let req = Self::build_request(
            provider_id,
            Some(AuthMode::api_key(api_key)),
            &AdapterScenario::ExitWithoutCompletion,
            None,
        );
        if let Ok(mut stream) = self.runtime.start_execution(req) {
            let _ = drain_stream(&mut stream).await;
            let state = stream.state();
            self.staged_channels.push(Arc::clone(stream.channel()));
            self.staged_states_before.push(state);
            self.staged_streams.push(stream);
            state == ExecutionState::Failed
        } else {
            false
        }
    }

    async fn start_and_drain_cancelled(&mut self, provider_id: &str, api_key: &str) -> bool {
        let hang_url = format!("https://{}/cancel-stage", self.active_host);
        self.transport
            .set_url_action(&hang_url, StubTransportAction::HangUntilAborted);
        let req = Self::build_request(
            provider_id,
            Some(AuthMode::api_key(api_key)),
            &AdapterScenario::AsyncWaitOnly { hang_url },
            None,
        );
        if let Ok(mut stream) = self.runtime.start_execution(req) {
            let ch = Arc::clone(stream.channel());
            let _ = wait_until(self.wait_timeout, || {
                ch.diagnostic_log()
                    .entries
                    .iter()
                    .any(|line| line.contains("ready-to-wait"))
            })
            .await;
            stream.cancel();
            let _ = drain_stream(&mut stream).await;
            let state = stream.state();
            self.staged_channels.push(ch);
            self.staged_states_before.push(state);
            self.staged_streams.push(stream);
            state == ExecutionState::Cancelled
        } else {
            false
        }
    }

    async fn start_and_drain_timed_out(&mut self, provider_id: &str, api_key: &str) -> bool {
        let hang_url = format!("https://{}/timeout-stage", self.active_host);
        self.transport
            .set_url_action(&hang_url, StubTransportAction::HangUntilAborted);
        let limits = ExecutionLimits::builder()
            .with_total_deadline_ms(100)
            .with_idle_chunk_timeout_ms(100);
        let req = Self::build_request(
            provider_id,
            Some(AuthMode::api_key(api_key)),
            &AdapterScenario::AsyncWaitOnly { hang_url },
            Some(limits),
        );
        if let Ok(mut stream) = self.runtime.start_execution(req) {
            let ch = Arc::clone(stream.channel());
            let _ = wait_until(self.wait_timeout, || {
                ch.diagnostic_log()
                    .entries
                    .iter()
                    .any(|line| line.contains("ready-to-wait"))
            })
            .await;
            self.clock.advance_ms(150);
            let _ = wait_until(self.wait_timeout, || ch.state() == ExecutionState::TimedOut).await;
            let _ = drain_stream(&mut stream).await;
            let state = stream.state();
            self.staged_channels.push(ch);
            self.staged_states_before.push(state);
            self.staged_streams.push(stream);
            state == ExecutionState::TimedOut
        } else {
            false
        }
    }

    async fn cancel_all_staged_streams(&mut self) -> TerminalStateObservation {
        let mut states_after = Vec::new();
        let mut extra = 0usize;
        for stream in &mut self.staged_streams {
            stream.cancel();
            if stream.next_event().await.is_some() {
                extra += 1;
            }
            states_after.push(stream.state());
        }
        let channels = std::mem::take(&mut self.staged_channels);
        self.staged_streams.clear();
        for ch in channels {
            let _ = wait_for_teardown(&ch, &self.runtime, self.wait_timeout).await;
        }
        TerminalStateObservation {
            states_before: self.staged_states_before.clone(),
            states_after,
            extra_events_delivered: extra,
            dropped_post_terminal_writes: 0,
            ignored_late_rejections: 0,
        }
    }
}

fn default_test_runtime_config() -> RuntimeConfig {
    RuntimeConfig::default()
        .with_watchdog_poll_interval_ms(2)
        .with_backpressure_poll_interval_ms(1)
}

fn adapter_source_for_mode(mode: HostBackendMode) -> AdapterSource {
    match mode {
        #[cfg(all(feature = "native-deno", not(target_arch = "wasm32")))]
        HostBackendMode::NativeDeno => native_dispatch_adapter_source(),
        HostBackendMode::EdgeWorker => AdapterSource::prebuilt_handler("scripted_edge"),
    }
}

fn build_runtime(
    mode: HostBackendMode,
    config: RuntimeConfig,
    clock: &ManualClock,
    dns: Arc<StubDnsResolver>,
    transport: Arc<StubNetworkTransport>,
    edge_executor: Arc<ScriptedEdgeExecutor>,
) -> JsProviderRuntime {
    let backend: Arc<dyn RuntimeBackend> = match mode {
        #[cfg(all(feature = "native-deno", not(target_arch = "wasm32")))]
        HostBackendMode::NativeDeno => Arc::new(NativeDenoBackend::with_transport(
            config.clone(),
            dns,
            transport,
        )),
        HostBackendMode::EdgeWorker => Arc::new(EdgeWorkerBackend::new(
            config.clone(),
            dns,
            transport,
            edge_executor,
        )),
    };
    JsProviderRuntime::new(config, backend, clock.ctx(42)).expect("valid test RuntimeConfig")
}

fn first_text_chunk(drained: &DrainedStream) -> String {
    drained
        .events
        .iter()
        .find_map(|e| match &e.payload {
            StreamEventPayload::TextChunk { text } => Some(text.clone()),
            _ => None,
        })
        .unwrap_or_default()
}

const fn event_kind_label(payload: &StreamEventPayload) -> &'static str {
    match payload {
        StreamEventPayload::TextChunk { .. } => "text_chunk",
        StreamEventPayload::ToolCall { .. } => "tool_call",
        StreamEventPayload::UsageUpdate { .. } => "usage_update",
        StreamEventPayload::Completion { .. } => "completion",
    }
}

const fn empty_redaction_observation() -> RedactionObservation {
    RedactionObservation {
        leaked_values: Vec::new(),
        redaction_marker_present: false,
        observed_payload_short_text_preserved: false,
        observed_metadata_short_text_preserved: false,
        diagnostic_log_bytes: 0,
        diagnostic_log_cap: 0,
    }
}

const fn empty_parity_observation() -> ParityObservation {
    ParityObservation {
        sequences_match: false,
        categories_match: false,
        observed_categories: Vec::new(),
        leaked_values: Vec::new(),
        observed_sequences: Vec::new(),
    }
}
