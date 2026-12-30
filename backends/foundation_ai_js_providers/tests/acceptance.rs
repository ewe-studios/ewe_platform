//! Cargo integration test target executing all 57 acceptance scenarios across
//! native host (`NativeDenoBackend`) and edge worker (`EdgeWorkerBackend`).
//!
//! Strict protocol boundary separation:
//! - `spec`: calls only named `self.dsl.*` steps in exact Gherkin order.
//! - `dsl`: owns isolated aliases, expected values, and all assertions.
//! - `protocol`: defines typed actions and observations with zero assertions.
//! - `native_host` and `edge_worker`: concrete drivers wired to real runtimes.

mod infra;

pub(crate) mod valtron {
    pub use foundation_core::valtron::valtron_test as test;
}

pub(crate) mod protocol {
    use foundation_ai_js_providers::{ErrorCategory, ExecutionState, ResourceSnapshot};

    /// Parameters for registering two isolated providers.
    #[derive(Debug, Clone, Copy)]
    pub struct TwoProvidersSpec<'a> {
        pub provider_a: &'a str,
        pub host_a: &'a str,
        pub env_a: &'a str,
        pub provider_b: &'a str,
        pub host_b: &'a str,
        pub env_b: &'a str,
        pub api_key: &'a str,
    }

    /// Confirmation returned by driver setup steps.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct SetupObservation {
        /// Indicates that the requested scenario precondition is ready.
        pub ready: bool,
        /// Active executions observed after setup.
        pub active_executions: usize,
        /// Indicates whether a local CLI credential probe exists on disk.
        pub cli_store_present: bool,
        /// Indicates whether an ambient operating system (OS) environment variable exists.
        pub ambient_env_present: bool,
    }

    /// Observation from starting one or more pre-start validation requests.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct StartExecutionObservation {
        /// Count of requests that succeeded and opened an active ordered stream.
        pub started_count: usize,
        /// Sequence numbers delivered by the first successful stream.
        pub delivered_sequences: Vec<u64>,
        /// Error categories returned by every rejected start request.
        pub rejected_categories: Vec<ErrorCategory>,
        /// Count of rejected requests whose category matched `expected_all_category` if uniform.
        pub active_executions_after: usize,
        /// Count of reads observed against the temporary local CLI credential store.
        pub cli_store_reads: usize,
    }

    /// Observation from executing one or more sandboxed adapter operations.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct SandboxOperationObservation {
        /// Error categories emitted by each attempted operation.
        pub error_categories: Vec<ErrorCategory>,
        /// Number of operations that succeeded cleanly.
        pub succeeded_count: usize,
        /// Number of outbound HTTP requests actually dispatched to the stub transport.
        pub dispatched_http_requests: usize,
        /// Observed stream text chunks concatenated for assertions.
        pub text_outputs: Vec<String>,
        /// Final states recorded across executed runs.
        pub final_states: Vec<ExecutionState>,
    }

    /// Observation from a cross-origin redirect between two declared HTTPS hosts.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct RedirectHeaderObservation {
        /// Indicates whether the redirected fetch succeeded end-to-end.
        pub succeeded: bool,
        /// Number of sensitive headers still present on the redirected request.
        pub sensitive_headers_on_target: usize,
        /// Indicates whether the non-sensitive trace header survived the redirect.
        pub trace_header_preserved: bool,
        /// Final execution state.
        pub final_state: ExecutionState,
    }

    /// Observation from verifying immutable permission snapshots across provider updates.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct SnapshotUpdateObservation {
        /// Indicates whether the active execution kept access to its original host.
        pub original_host_still_allowed: bool,
        /// Indicates whether the active execution rejected the newly added host.
        pub updated_host_blocked: bool,
        /// Final execution state.
        pub final_state: ExecutionState,
    }

    /// Observation from concurrent and sequential isolation runs.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct IsolationObservation {
        /// Indicates whether sequential execution saw zero state or timer leakage.
        pub sequential_isolated: bool,
        /// Indicates whether concurrent execution saw zero state or timer leakage.
        pub concurrent_isolated: bool,
        /// Indicates whether each execution saw only its own explicit credential.
        pub credentials_isolated: bool,
    }

    /// Observation from attempting to forge or hijack another execution stream handle.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct StreamForgeObservation {
        /// Error category emitted when forging another execution's stream handle.
        pub forge_error_category: Option<ErrorCategory>,
        /// Count of forged events that leaked into the target execution stream.
        pub forged_events_on_target: usize,
        /// Indicates whether the target execution completed cleanly.
        pub target_completed: bool,
    }

    /// Observation from ordered streaming across text, tool call, usage, and completion events.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct StreamOrderObservation {
        /// Contiguous sequence numbers received by the consumer.
        pub sequences: Vec<u64>,
        /// Event kind tags in arrival order (`text_chunk`, `tool_call`, `usage_update`, `completion`).
        pub event_kinds: Vec<String>,
        /// Final execution state.
        pub final_state: ExecutionState,
        /// Optional terminal error category when the stream ended with an error.
        pub terminal_error_category: Option<ErrorCategory>,
    }

    /// Observation from bounded-queue backpressure and timer behavior.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct BackpressureObservation {
        /// Indicates whether emission suspended while the bounded queue was full.
        pub emission_suspended: bool,
        /// Indicates whether the idle-chunk timer stayed paused past its threshold during backpressure.
        pub idle_timer_paused: bool,
        /// Indicates whether advancing past total deadline still triggered `Timeout`.
        pub total_deadline_triggered_timeout: bool,
        /// Sequences delivered once the consumer resumed reading on the non-timed-out run.
        pub resumed_sequences: Vec<u64>,
    }

    /// Observation from polling terminal streams or sending post-terminal writes.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct TerminalStateObservation {
        /// States observed before the action.
        pub states_before: Vec<ExecutionState>,
        /// States observed after the action.
        pub states_after: Vec<ExecutionState>,
        /// Count of extra events delivered after terminal state.
        pub extra_events_delivered: usize,
        /// Count of post-terminal writes that were dropped cleanly.
        pub dropped_post_terminal_writes: usize,
        /// Count of late rejections that were ignored without mutating state.
        pub ignored_late_rejections: usize,
    }

    /// Observation from draining queued events via the reserved terminal slot on full queues.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct ReservedSlotDrainObservation {
        /// Sequences drained before and including completion on the completed run.
        pub completed_sequences: Vec<u64>,
        /// Final state of the completed run.
        pub completed_state: ExecutionState,
        /// Sequences drained before the terminal error on the failed run.
        pub failed_sequences: Vec<u64>,
        /// Terminal error category delivered on the failed run.
        pub failed_error_category: Option<ErrorCategory>,
        /// Final state of the failed run.
        pub failed_state: ExecutionState,
        /// Indicates whether post-completion emissions were blocked.
        pub post_terminal_blocked: bool,
    }

    /// Observation from preemption, cancellation, timeout, consumer drop, or teardown.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct PreemptionTeardownObservation {
        /// Terminal error categories observed across tested runs.
        pub error_categories: Vec<ErrorCategory>,
        /// Count of unread buffered events mistakenly delivered after cancel or timeout.
        pub leaked_buffered_events: usize,
        /// Indicates whether abort signals fired for asynchronous work.
        pub abort_signals_fired: bool,
        /// Final states observed.
        pub final_states: Vec<ExecutionState>,
        /// Resource snapshot after teardown.
        pub resources: ResourceSnapshot,
    }

    /// Observation from racing completion and cancellation simultaneously.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct RaceObservation {
        /// Number of race iterations executed.
        pub iterations: usize,
        /// Number of iterations that settled cleanly into exactly one terminal state.
        pub consistent_winners: usize,
        /// Resource snapshot after all race iterations finished.
        pub resources: ResourceSnapshot,
    }

    /// Observation from structured error mapping scenarios.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct ErrorMappingObservation {
        /// Categories returned for each sub-case.
        pub categories: Vec<ErrorCategory>,
        /// Observed `retry_after_ms` delays for each sub-case.
        pub retry_after_delays: Vec<Option<u64>>,
        /// Sequence numbers delivered before the terminal error.
        pub prior_sequences: Vec<u64>,
        /// Indicates whether the terminal error consumed zero sequence numbers.
        pub zero_sequence_consumed_by_error: bool,
        /// Final states observed across sub-cases.
        pub final_states: Vec<ExecutionState>,
    }

    /// Observation from secret redaction across errors, diagnostic logs, and stream events.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct RedactionObservation {
        /// Sensitive strings that leaked unredacted (expected empty).
        pub leaked_values: Vec<String>,
        /// Count of `<redacted>` markers observed in the output.
        pub redaction_marker_present: bool,
        /// Short unrelated text observed in stream payload after redaction.
        pub observed_payload_short_text_preserved: bool,
        /// Short unrelated text observed in stream metadata after redaction.
        pub observed_metadata_short_text_preserved: bool,
        /// Diagnostic log total byte count observed.
        pub diagnostic_log_bytes: usize,
        /// Configured diagnostic log byte cap.
        pub diagnostic_log_cap: usize,
    }

    /// Observation from native-vs-edge parity scenarios.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct ParityObservation {
        /// Indicates whether native host and edge worker emitted identical event sequences.
        pub sequences_match: bool,
        /// Indicates whether native host and edge worker emitted identical error categories.
        pub categories_match: bool,
        /// Error categories observed.
        pub observed_categories: Vec<ErrorCategory>,
        /// Secret leaks found in either environment (expected empty).
        pub leaked_values: Vec<String>,
        /// Sequences observed.
        pub observed_sequences: Vec<u64>,
    }

    /// Observation from the edge platform CPU-limit boundary scenario.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct CpuBoundaryObservation {
        /// Error category reported when the edge platform terminates a CPU loop.
        pub error_category: Option<ErrorCategory>,
        /// Indicates whether the edge platform terminated the isolate cooperatively as a platform limit.
        pub platform_terminated: bool,
        /// Resource snapshot after termination.
        pub resources: ResourceSnapshot,
    }

    /// Host-agnostic protocol boundary driving `NativeHostDriver` and `EdgeWorkerDriver`.
    #[allow(async_fn_in_trait)]
    pub(crate) trait RuntimeProtocol {
        /// Prepares a configured provider ready for explicit auth start scenarios.
        fn prepare_valid_provider(
            &mut self,
            provider_id: &str,
            allowed_host: &str,
            env_key: &str,
            env_value: &str,
        ) -> SetupObservation;

        /// Configures valid API key, bearer token, and cloud credentials for start.
        fn stage_valid_auth_modes(
            &mut self,
            api_key: &str,
            bearer_token: &str,
            cloud_secret: &str,
        ) -> SetupObservation;

        /// Prepares a request naming an unregistered provider identifier.
        fn stage_unknown_provider(&mut self, provider_id: &str) -> SetupObservation;

        /// Prepares zero, negative, and oversized total deadline requests.
        fn stage_invalid_total_deadlines(&mut self, provider_id: &str) -> SetupObservation;

        /// Prepares zero, negative, above-bound, and above-deadline idle-chunk timeout requests.
        fn stage_invalid_idle_timeouts(&mut self, provider_id: &str) -> SetupObservation;

        /// Prepares invalid queue capacity and oversized payload requests.
        fn stage_invalid_queue_and_payload(&mut self, provider_id: &str) -> SetupObservation;

        /// Prepares a request with no authentication mode.
        fn stage_missing_auth_mode(&mut self, provider_id: &str) -> SetupObservation;

        /// Prepares disallowed and malformed authentication mode requests.
        fn stage_disallowed_and_malformed_auth(&mut self, provider_id: &str) -> SetupObservation;

        /// Prepares a local CLI credential store probe on disk.
        fn stage_local_cli_store(&mut self, tag: &str, secret: &str) -> SetupObservation;

        /// Executes the staged start-execution request set.
        async fn execute_prepared_start(&mut self) -> StartExecutionObservation;

        /// Verifies ambient OS environment variables exist and stages an explicit env binding.
        fn stage_ambient_env_scenario(
            &mut self,
            provider_id: &str,
            explicit_key: &str,
            explicit_value: &str,
        ) -> SetupObservation;

        /// Attempts to read an ambient OS environment variable from inside an active adapter.
        async fn attempt_ambient_env_read(&mut self) -> SandboxOperationObservation;

        /// Stages an active execution ready for sandbox capability tests.
        fn stage_active_sandbox_provider(
            &mut self,
            provider_id: &str,
            allowed_host: &str,
            env_key: &str,
            env_value: &str,
            api_key: &str,
        ) -> SetupObservation;

        /// Attempts to read local CLI credential stores and OS keychains from a running adapter.
        async fn attempt_local_credential_store_reads(&mut self) -> SandboxOperationObservation;

        /// Reads the declared explicit env binding and fetches the declared HTTPS host.
        async fn execute_declared_env_and_https_fetch(&mut self) -> SandboxOperationObservation;

        /// Attempts to call an undeclared HTTPS host.
        async fn execute_undeclared_host_call(
            &mut self,
            undeclared_host: &str,
        ) -> SandboxOperationObservation;

        /// Stages a provider without loopback HTTP opt-in.
        fn stage_no_loopback_provider(
            &mut self,
            provider_id: &str,
            allowed_host: &str,
            api_key: &str,
        ) -> SetupObservation;

        /// Attempts to call plain HTTP endpoints without loopback opt-in.
        async fn execute_plain_http_calls(&mut self) -> SandboxOperationObservation;

        /// Stages a provider allowing a canonical IDN HTTPS host on port 443.
        fn stage_idn_provider(
            &mut self,
            provider_id: &str,
            idn_host: &str,
            api_key: &str,
        ) -> SetupObservation;

        /// Verifies canonical IDN normalization and rejects userinfo or wrong-port URLs.
        async fn execute_idn_userinfo_and_port_checks(&mut self) -> SandboxOperationObservation;

        /// Stages wildcard and private IP host targets.
        fn stage_wildcard_and_private_ip_targets(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation;

        /// Executes wildcard configuration and private IP host calls.
        async fn execute_wildcard_and_private_ip_calls(&mut self) -> SandboxOperationObservation;

        /// Stages a declared host whose DNS resolution will yield disallowed IPs.
        fn stage_dns_rebind_provider(
            &mut self,
            provider_id: &str,
            host: &str,
            api_key: &str,
        ) -> SetupObservation;

        /// Resolves private, loopback, link-local, and metadata IPs at connect time.
        async fn execute_dns_rebind_checks(&mut self) -> SandboxOperationObservation;

        /// Stages a declared host responding with redirects to undeclared or private hosts.
        fn stage_blocked_redirect_provider(
            &mut self,
            provider_id: &str,
            host: &str,
            api_key: &str,
        ) -> SetupObservation;

        /// Evaluates redirect hops targeting undeclared or private hosts.
        async fn execute_blocked_redirect_checks(&mut self) -> SandboxOperationObservation;

        /// Stages a provider declaring two distinct HTTPS origins for cross-origin redirects.
        fn stage_cross_origin_redirect_provider(
            &mut self,
            provider_id: &str,
            origin_a: &str,
            origin_b: &str,
            api_key: &str,
        ) -> SetupObservation;

        /// Executes a cross-origin redirect carrying sensitive and non-sensitive headers.
        async fn execute_cross_origin_redirect(
            &mut self,
            secret_token: &str,
        ) -> RedirectHeaderObservation;

        /// Stages a provider with a bounded redirect hop limit and an excessive redirect chain.
        fn stage_redirect_hop_limit_provider(
            &mut self,
            provider_id: &str,
            host: &str,
            max_hops: usize,
            api_key: &str,
        ) -> SetupObservation;

        /// Executes a redirect chain that exceeds the configured hop limit.
        async fn execute_excessive_redirect_chain(&mut self) -> SandboxOperationObservation;

        /// Attempts to read an undeclared environment variable name.
        async fn attempt_undeclared_env_read(
            &mut self,
            undeclared_key: &str,
        ) -> SandboxOperationObservation;

        /// Attempts filesystem read, write, delete, and stat operations.
        async fn attempt_filesystem_operations(&mut self) -> SandboxOperationObservation;

        /// Attempts subprocess, raw socket, FFI, system info, and process exit capabilities.
        async fn attempt_forbidden_process_native_socket(&mut self) -> SandboxOperationObservation;

        /// Attempts persistent storage, shared memory, Web Workers, eval, and remote imports.
        async fn attempt_forbidden_storage_memory_worker_eval(
            &mut self,
        ) -> SandboxOperationObservation;

        /// Stages two distinct providers with separate hosts and explicit environment bindings.
        fn stage_two_isolated_providers(&mut self, spec: &TwoProvidersSpec<'_>)
            -> SetupObservation;

        /// Attempts to access the second provider's host and env binding from the first provider.
        async fn attempt_cross_provider_access(&mut self) -> SandboxOperationObservation;

        /// Starts an active execution paused mid-flight so its provider config can be updated.
        async fn stage_active_execution_for_snapshot_update(
            &mut self,
            provider_id: &str,
            initial_host: &str,
            updated_host: &str,
            api_key: &str,
        ) -> SetupObservation;

        /// Updates provider allowed hosts while the active execution is running and observes results.
        async fn update_provider_hosts_during_active_run(&mut self) -> SnapshotUpdateObservation;

        /// Stages a provider for concurrent and sequential isolation runs.
        fn stage_isolation_provider(&mut self, provider_id: &str) -> SetupObservation;

        /// Runs sequential and concurrent executions verifying zero shared state, timers, or creds.
        async fn execute_isolated_runs(
            &mut self,
            first_secret: &str,
            second_secret: &str,
        ) -> IsolationObservation;

        /// Stages two concurrent executions with distinct stream handles.
        fn stage_concurrent_stream_handles(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation;

        /// Attempts to emit from one execution onto another execution's stream handle.
        async fn attempt_forged_stream_emit(&mut self) -> StreamForgeObservation;

        /// Emits a text chunk, tool call, and completion in order.
        async fn execute_text_and_tool_stream(&mut self) -> StreamOrderObservation;

        /// Emits text chunk, tool call, usage update, and completion across contiguous sequences.
        async fn execute_all_event_types_stream(&mut self) -> StreamOrderObservation;

        /// Stages a bounded queue execution for backpressure testing.
        fn stage_backpressure_execution(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation;

        /// Triggers full-queue backpressure, verifies idle timer pause, resume, and deadline timeout.
        async fn trigger_full_queue_backpressure(&mut self) -> BackpressureObservation;

        /// Stages a pending execution ready for immediate completion without prior chunks.
        fn stage_pending_execution(&mut self, provider_id: &str, api_key: &str)
            -> SetupObservation;

        /// Emits an immediate completion event from the pending state.
        async fn execute_immediate_completion(&mut self) -> StreamOrderObservation;

        /// Stages a completed execution that has already drained all events.
        async fn stage_drained_completed_execution(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation;

        /// Stages failed, cancelled, and timed out executions after terminal delivery.
        async fn stage_drained_terminal_error_executions(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation;

        /// Polls the staged drained terminal streams again to verify zero further events.
        async fn poll_staged_terminal_streams_again(&mut self) -> TerminalStateObservation;

        /// Stages executions already in completed, failed, cancelled, and timed out states.
        async fn stage_all_terminal_states(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation;

        /// Attempts post-terminal emissions and late rejections against every terminal state.
        async fn attempt_post_terminal_emissions_and_rejections(
            &mut self,
        ) -> TerminalStateObservation;

        /// Stages an active execution with unread events filling its bounded queue.
        fn stage_full_queue_for_terminal_drain(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation;

        /// Finishes with completion and failure while the bounded queue is full and drains all items.
        async fn terminate_full_queue_runs(&mut self) -> ReservedSlotDrainObservation;

        /// Stages executions with unread buffered events ready for cancel preemption.
        fn stage_buffered_work_for_cancel(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation;

        /// Cancels executions running CPU loops or async tasks and inspects buffers and resources.
        async fn cancel_during_cpu_and_async_work(&mut self) -> PreemptionTeardownObservation;

        /// Stages executions with unread buffered events ready for timeout preemption.
        fn stage_buffered_work_for_timeout(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation;

        /// Expires deadline and idle-chunk timeouts during CPU loops or async tasks.
        async fn timeout_during_cpu_and_async_work(&mut self) -> PreemptionTeardownObservation;

        /// Stages an edge-style asynchronous execution listening on abort signals.
        fn stage_async_abort_execution(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation;

        /// Cancels and times out cooperative asynchronous work via host abort signals.
        async fn abort_async_work_on_cancel_and_timeout(&mut self)
            -> PreemptionTeardownObservation;

        /// Stages an active streaming execution ready for consumer drop.
        async fn stage_streaming_execution_for_drop(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation;

        /// Drops the stream consumer before completion and observes cancellation and teardown.
        async fn drop_stream_consumer_before_completion(&mut self)
            -> PreemptionTeardownObservation;

        /// Stages an execution ready to race completion against cancellation.
        fn stage_completion_cancel_race(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation;

        /// Races completion and cancellation concurrently and verifies atomic single-winner settling.
        async fn race_completion_and_cancellation(&mut self) -> RaceObservation;

        /// Stages completed and failed executions that drain queued events.
        async fn stage_completed_and_failed_for_teardown(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation;

        /// Waits for teardown of completed and failed executions and captures resource counts.
        async fn finalize_completed_and_failed_teardown(&mut self)
            -> PreemptionTeardownObservation;

        /// Stages an execution already in the cancelled state.
        async fn stage_cancelled_execution(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation;

        /// Cancels the already-cancelled execution again.
        async fn cancel_staged_cancelled_execution(&mut self) -> TerminalStateObservation;

        /// Stages executions in completed, failed, and timed out states for repeat cancel.
        async fn stage_non_cancelled_terminal_states(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation;

        /// Cancels completed, failed, and timed out executions and verifies zero state change.
        async fn cancel_staged_terminal_executions(&mut self) -> TerminalStateObservation;

        /// Triggers an upstream provider 401/403 authentication rejection.
        async fn trigger_provider_auth_rejection(&mut self) -> ErrorMappingObservation;

        /// Triggers an upstream provider 429 rate limit with a positive retry delay.
        async fn trigger_rate_limit_with_valid_delay(
            &mut self,
            delay_ms: u64,
        ) -> ErrorMappingObservation;

        /// Triggers upstream 429 rate limits with absent, negative, zero, and malformed delays.
        async fn trigger_rate_limit_with_invalid_delays(&mut self) -> ErrorMappingObservation;

        /// Triggers network transport and upstream 5xx provider faults.
        async fn trigger_transport_and_upstream_faults(&mut self) -> ErrorMappingObservation;

        /// Triggers exit-without-completion, malformed event, oversized event, and unhandled rejection.
        async fn trigger_adapter_protocol_violations(&mut self) -> ErrorMappingObservation;

        /// Triggers memory, diagnostic log cap, and concurrent execution resource limits.
        async fn trigger_resource_exhaustion(&mut self) -> ErrorMappingObservation;

        /// Stages an execution that emits two ordered chunks before failing mid-stream.
        fn stage_mid_stream_failure_execution(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation;

        /// Triggers the mid-stream adapter runtime error after sequences 0 and 1.
        async fn trigger_mid_stream_adapter_error(&mut self) -> ErrorMappingObservation;

        /// Stages an execution with explicit credentials, env secrets, sensitive headers, and query params.
        fn stage_secret_error_context(
            &mut self,
            provider_id: &str,
            secret: &str,
            env_secret: &str,
            header_secret: &str,
            query_secret: &str,
        ) -> SetupObservation;

        /// Triggers structured errors containing raw, encoded, escaped, header, and query secrets.
        async fn trigger_secret_bearing_error(&mut self) -> RedactionObservation;

        /// Stages an execution that logs secrets, sensitive headers, and sensitive query parameters.
        fn stage_secret_diagnostic_log_context(
            &mut self,
            provider_id: &str,
            secret: &str,
            header_secret: &str,
            query_secret: &str,
        ) -> SetupObservation;

        /// Captures diagnostic log output within the configured byte cap.
        async fn capture_diagnostic_log_output(&mut self) -> RedactionObservation;

        /// Stages an execution with a secret credential and minimum redaction secret length threshold.
        fn stage_stream_redaction_context(
            &mut self,
            provider_id: &str,
            secret: &str,
            short_text: &str,
            min_len: usize,
        ) -> SetupObservation;

        /// Emits a stream event containing the secret and short unrelated text below threshold.
        async fn emit_secret_and_short_text_event(&mut self) -> RedactionObservation;

        /// Stages identical provider configuration across native host and edge worker environments.
        fn stage_parity_environments(
            &mut self,
            provider_id: &str,
            host: &str,
            secret: &str,
        ) -> SetupObservation;

        /// Executes the same valid streaming request across both environments.
        async fn execute_parity_valid_request(&mut self) -> ParityObservation;

        /// Executes filesystem, subprocess, persistent storage, and undeclared network calls across both.
        async fn execute_parity_forbidden_capabilities(&mut self) -> ParityObservation;

        /// Executes identical secret-bearing failure conditions across both environments.
        async fn execute_parity_failure_conditions(&mut self) -> ParityObservation;

        /// Stages a synchronous CPU infinite loop boundary scenario inside an edge worker environment.
        fn stage_edge_cpu_loop_boundary(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation;

        /// Triggers edge platform CPU-limit isolate termination and records the boundary outcome.
        async fn expire_edge_cpu_execution_limit(&mut self) -> CpuBoundaryObservation;
    }
}

pub(crate) mod dsl {
    use ewe_specs::{AliasGenerator, CachedAlias};
    use foundation_ai_js_providers::{ErrorCategory, ExecutionState};
    use foundation_compact::rng::SysRng;

    use crate::protocol::{
        BackpressureObservation, CpuBoundaryObservation, ErrorMappingObservation,
        IsolationObservation, ParityObservation, PreemptionTeardownObservation, RaceObservation,
        RedactionObservation, RedirectHeaderObservation, ReservedSlotDrainObservation,
        RuntimeProtocol, SandboxOperationObservation, SetupObservation, SnapshotUpdateObservation,
        StartExecutionObservation, StreamForgeObservation, StreamOrderObservation,
        TerminalStateObservation, TwoProvidersSpec,
    };

    static GENERATOR: AliasGenerator<SysRng> = AliasGenerator::with_rng(SysRng);

    /// Shared acceptance DSL bound to one host `RuntimeProtocol` driver.
    pub(crate) struct RuntimeDsl<'a, D> {
        protocol_driver: &'a mut D,
        aliases: CachedAlias<SysRng>,
        setup: Option<SetupObservation>,
        start_outcome: Option<StartExecutionObservation>,
        sandbox_outcome: Option<SandboxOperationObservation>,
        redirect_outcome: Option<RedirectHeaderObservation>,
        snapshot_outcome: Option<SnapshotUpdateObservation>,
        isolation_outcome: Option<IsolationObservation>,
        forge_outcome: Option<StreamForgeObservation>,
        stream_outcome: Option<StreamOrderObservation>,
        backpressure_outcome: Option<BackpressureObservation>,
        terminal_outcome: Option<TerminalStateObservation>,
        drain_outcome: Option<ReservedSlotDrainObservation>,
        preemption_outcome: Option<PreemptionTeardownObservation>,
        race_outcome: Option<RaceObservation>,
        error_mapping_outcome: Option<ErrorMappingObservation>,
        redaction_outcome: Option<RedactionObservation>,
        parity_outcome: Option<ParityObservation>,
        cpu_boundary_outcome: Option<CpuBoundaryObservation>,
    }

    impl<'a, D: RuntimeProtocol> RuntimeDsl<'a, D> {
        /// Creates a fresh DSL instance with an isolated alias cache for one scenario.
        pub(crate) fn new(protocol_driver: &'a mut D) -> Self {
            Self {
                protocol_driver,
                aliases: CachedAlias::with_generator(GENERATOR.clone()),
                setup: None,
                start_outcome: None,
                sandbox_outcome: None,
                redirect_outcome: None,
                snapshot_outcome: None,
                isolation_outcome: None,
                forge_outcome: None,
                stream_outcome: None,
                backpressure_outcome: None,
                terminal_outcome: None,
                drain_outcome: None,
                preemption_outcome: None,
                race_outcome: None,
                error_mapping_outcome: None,
                redaction_outcome: None,
                parity_outcome: None,
                cpu_boundary_outcome: None,
            }
        }

        // -------------------------------------------------------------------------
        // Rule 1: Pre-start validation (Scenarios 1-7)
        // -------------------------------------------------------------------------

        #[track_caller]
        pub(crate) fn given_a_configured_provider_is_ready_in_the_js_provider_runtime(&mut self) {
            let obs = self.protocol_driver.prepare_valid_provider(
                &self.aliases.alias("provider"),
                "api.example.test",
                "EXPLICIT_API_ENV",
                "explicit-env-value",
            );
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        #[track_caller]
        pub(crate) fn and_the_caller_holds_an_allowed_api_key_bearer_token_or_cloud_credentials(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_valid_auth_modes(
                &self.aliases.secret("api-key"),
                &self.aliases.secret("bearer-token"),
                &self.aliases.secret("cloud-secret"),
            );
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_the_caller_starts_a_provider_execution(&mut self) {
            let obs = self.protocol_driver.execute_prepared_start().await;
            self.start_outcome = Some(obs);
        }

        #[track_caller]
        pub(crate) fn then_the_runtime_creates_an_active_execution_and_opens_an_ordered_stream(
            &self,
        ) {
            let obs = self.start_outcome.as_ref().expect("start execution result");
            assert_eq!(obs.started_count, 3);
            assert_eq!(obs.rejected_categories.len(), 0);
            assert_eq!(obs.delivered_sequences, vec![0, 1]);
        }

        #[track_caller]
        pub(crate) fn given_the_request_names_an_unregistered_provider_identifier(&mut self) {
            let obs = self
                .protocol_driver
                .stage_unknown_provider(&self.aliases.alias("unknown-provider"));
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        #[track_caller]
        pub(crate) fn then_the_runtime_rejects_the_request_with_an_unknown_provider_error(&self) {
            let obs = self.start_outcome.as_ref().expect("start execution result");
            assert_eq!(obs.started_count, 0);
            assert_eq!(
                obs.rejected_categories,
                vec![ErrorCategory::UnknownProvider]
            );
        }

        #[track_caller]
        pub(crate) fn and_the_runtime_creates_zero_active_executions(&self) {
            let obs = self.start_outcome.as_ref().expect("start execution result");
            assert_eq!(obs.active_executions_after, 0);
        }

        #[track_caller]
        pub(crate) fn given_the_caller_sets_a_zero_negative_or_above_bound_total_execution_deadline(
            &mut self,
        ) {
            let obs = self
                .protocol_driver
                .stage_invalid_total_deadlines(&self.aliases.alias("provider"));
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        #[track_caller]
        pub(crate) fn given_the_caller_sets_a_zero_negative_above_bound_or_above_deadline_idle_chunk_timeout(
            &mut self,
        ) {
            let obs = self
                .protocol_driver
                .stage_invalid_idle_timeouts(&self.aliases.alias("provider"));
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        #[track_caller]
        pub(crate) fn given_the_caller_sets_an_invalid_queue_capacity_or_oversized_input_payload(
            &mut self,
        ) {
            let obs = self
                .protocol_driver
                .stage_invalid_queue_and_payload(&self.aliases.alias("provider"));
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        #[track_caller]
        pub(crate) fn then_the_runtime_rejects_the_request_with_an_invalid_request_error(&self) {
            let obs = self.start_outcome.as_ref().expect("start execution result");
            assert_eq!(obs.started_count, 0);
            assert!(obs.rejected_categories.len() >= 3);
            assert_eq!(obs.rejected_categories[0], ErrorCategory::InvalidRequest);
            assert_eq!(obs.rejected_categories[1], ErrorCategory::InvalidRequest);
            assert_eq!(obs.rejected_categories[2], ErrorCategory::InvalidRequest);
        }

        #[track_caller]
        pub(crate) fn given_the_caller_supplies_no_authentication_mode(&mut self) {
            let obs = self
                .protocol_driver
                .stage_missing_auth_mode(&self.aliases.alias("provider"));
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        #[track_caller]
        pub(crate) fn given_the_caller_supplies_a_disallowed_mode_or_empty_credential_or_cloud_key_field(
            &mut self,
        ) {
            let obs = self
                .protocol_driver
                .stage_disallowed_and_malformed_auth(&self.aliases.alias("provider"));
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        #[track_caller]
        pub(crate) fn then_the_runtime_rejects_the_request_with_an_authentication_error(&self) {
            let obs = self.start_outcome.as_ref().expect("start execution result");
            assert_eq!(obs.started_count, 0);
            assert_eq!(obs.rejected_categories[0], ErrorCategory::Authentication);
        }

        // -------------------------------------------------------------------------
        // Rule 2: Never reads CLI stores, keychains, or ambient env (Scenarios 8-10)
        // -------------------------------------------------------------------------

        #[track_caller]
        pub(crate) fn given_local_cli_credential_stores_and_keychains_exist_on_the_machine(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_local_cli_store(
                &self.aliases.alias("cli-probe"),
                &self.aliases.secret("cli-store"),
            );
            assert!(obs.cli_store_present);
            self.setup = Some(obs);
        }

        #[track_caller]
        pub(crate) fn and_the_caller_supplies_no_explicit_authentication_mode(&mut self) {
            let obs = self
                .protocol_driver
                .stage_missing_auth_mode(&self.aliases.alias("provider"));
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        #[track_caller]
        pub(crate) fn and_the_runtime_reads_zero_local_cli_credential_files_or_keychains(&self) {
            let obs = self.start_outcome.as_ref().expect("start execution result");
            assert_eq!(obs.cli_store_reads, 0);
            assert_eq!(obs.active_executions_after, 0);
        }

        #[track_caller]
        pub(crate) fn given_ambient_os_environment_variables_contain_unrelated_tokens(&mut self) {
            let obs = self.protocol_driver.stage_ambient_env_scenario(
                &self.aliases.alias("provider"),
                "EXPLICIT_PROVIDER_ENV",
                "explicit-bound-val",
            );
            assert!(obs.ambient_env_present);
            self.setup = Some(obs);
        }

        #[track_caller]
        pub(crate) fn and_an_active_execution_runs_with_explicit_provider_environment_bindings(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_active_sandbox_provider(
                &self.aliases.alias("provider"),
                "api.example.test",
                "EXPLICIT_PROVIDER_ENV",
                "explicit-bound-val",
                &self.aliases.secret("api-key"),
            );
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_the_adapter_reads_an_ambient_os_variable_name(&mut self) {
            let obs = self.protocol_driver.attempt_ambient_env_read().await;
            self.sandbox_outcome = Some(obs);
        }

        #[track_caller]
        pub(crate) fn given_an_active_execution_runs_with_a_valid_explicit_authentication_mode(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_active_sandbox_provider(
                &self.aliases.alias("provider"),
                "api.example.test",
                "EXPLICIT_PROVIDER_ENV",
                "explicit-bound-val",
                &self.aliases.secret("api-key"),
            );
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_the_adapter_tries_to_read_a_local_cli_credential_store_or_os_keychain(
            &mut self,
        ) {
            let obs = self
                .protocol_driver
                .attempt_local_credential_store_reads()
                .await;
            self.sandbox_outcome = Some(obs);
        }

        #[track_caller]
        pub(crate) fn then_the_runtime_blocks_the_read_and_emits_a_permission_denial_error(&self) {
            let obs = self.sandbox_outcome.as_ref().expect("sandbox result");
            assert_eq!(obs.succeeded_count, 0);
            assert_eq!(obs.error_categories[0], ErrorCategory::PermissionDenial);
        }

        // -------------------------------------------------------------------------
        // Rule 3: Deny-by-default sandbox & immutable profile (Scenarios 11-25)
        // -------------------------------------------------------------------------

        #[track_caller]
        pub(crate) fn given_the_caller_starts_an_execution_with_an_allowed_explicit_authentication_mode(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_active_sandbox_provider(
                &self.aliases.alias("provider"),
                "api.example.test",
                "EXPLICIT_PROVIDER_ENV",
                "explicit-bound-val",
                &self.aliases.secret("api-key"),
            );
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_the_adapter_reads_the_explicit_environment_binding_and_calls_the_declared_https_host(
            &mut self,
        ) {
            let obs = self
                .protocol_driver
                .execute_declared_env_and_https_fetch()
                .await;
            self.sandbox_outcome = Some(obs);
        }

        #[track_caller]
        pub(crate) fn then_the_runtime_permits_both_operations_and_streams_the_response(&self) {
            let obs = self.sandbox_outcome.as_ref().expect("sandbox result");
            assert_eq!(obs.succeeded_count, 1);
            assert_eq!(obs.error_categories.len(), 0);
            assert_eq!(obs.dispatched_http_requests, 1);
            assert_eq!(obs.final_states, vec![ExecutionState::Completed]);
            assert_eq!(obs.text_outputs, vec![String::from("env_ok:declared-ok")]);
        }

        pub(crate) async fn when_the_adapter_calls_an_undeclared_network_host(&mut self) {
            let obs = self
                .protocol_driver
                .execute_undeclared_host_call("undeclared.example.test")
                .await;
            self.sandbox_outcome = Some(obs);
        }

        #[track_caller]
        pub(crate) fn then_the_runtime_blocks_the_call_and_emits_a_permission_denial_error(&self) {
            let obs = self.sandbox_outcome.as_ref().expect("sandbox result");
            assert_eq!(obs.error_categories[0], ErrorCategory::PermissionDenial);
        }

        #[track_caller]
        pub(crate) fn given_the_caller_starts_an_execution_without_explicit_local_loopback_test_opt_in(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_no_loopback_provider(
                &self.aliases.alias("provider"),
                "api.example.test",
                &self.aliases.secret("api-key"),
            );
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_the_adapter_calls_a_plain_hypertext_transfer_protocol_http_endpoint(
            &mut self,
        ) {
            let obs = self.protocol_driver.execute_plain_http_calls().await;
            self.sandbox_outcome = Some(obs);
        }

        #[track_caller]
        pub(crate) fn given_the_profile_allows_a_canonical_idn_https_host_on_default_port(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_idn_provider(
                &self.aliases.alias("idn-provider"),
                "MÜNCHEN.example",
                &self.aliases.secret("api-key"),
            );
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_the_adapter_calls_a_uniform_resource_locator_url_with_userinfo_or_a_different_port(
            &mut self,
        ) {
            let obs = self
                .protocol_driver
                .execute_idn_userinfo_and_port_checks()
                .await;
            self.sandbox_outcome = Some(obs);
        }

        #[track_caller]
        pub(crate) fn given_the_caller_configures_or_targets_a_wildcard_host_or_private_ip_host(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_wildcard_and_private_ip_targets(
                &self.aliases.alias("provider"),
                &self.aliases.secret("api-key"),
            );
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_the_adapter_calls_that_target_host(&mut self) {
            let obs = self
                .protocol_driver
                .execute_wildcard_and_private_ip_calls()
                .await;
            self.sandbox_outcome = Some(obs);
        }

        #[track_caller]
        pub(crate) fn given_a_declared_host_name_resolves_at_connect_time_via_dns(&mut self) {
            let obs = self.protocol_driver.stage_dns_rebind_provider(
                &self.aliases.alias("dns-provider"),
                "rebind.example.test",
                &self.aliases.secret("api-key"),
            );
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_resolution_yields_a_private_loopback_link_local_or_cloud_metadata_ip_without_loopback_opt_in(
            &mut self,
        ) {
            let obs = self.protocol_driver.execute_dns_rebind_checks().await;
            self.sandbox_outcome = Some(obs);
        }

        #[track_caller]
        pub(crate) fn then_the_native_host_blocks_the_connection_and_emits_a_permission_denial_error(
            &self,
        ) {
            let obs = self.sandbox_outcome.as_ref().expect("sandbox result");
            assert_eq!(obs.succeeded_count, 0);
            assert_eq!(obs.dispatched_http_requests, 0);
            assert_eq!(
                obs.error_categories,
                vec![
                    ErrorCategory::PermissionDenial,
                    ErrorCategory::PermissionDenial,
                    ErrorCategory::PermissionDenial,
                    ErrorCategory::PermissionDenial,
                ]
            );
        }

        #[track_caller]
        pub(crate) fn given_the_declared_https_host_responds_with_a_redirect_to_an_undeclared_or_private_host(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_blocked_redirect_provider(
                &self.aliases.alias("redirect-provider"),
                "origin-a.example.test",
                &self.aliases.secret("api-key"),
            );
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_the_runtime_checks_the_redirect_hop_against_the_active_permission_profile(
            &mut self,
        ) {
            let obs = self.protocol_driver.execute_blocked_redirect_checks().await;
            self.sandbox_outcome = Some(obs);
        }

        #[track_caller]
        pub(crate) fn then_the_runtime_blocks_the_redirect_and_emits_a_permission_denial_error(
            &self,
        ) {
            let obs = self.sandbox_outcome.as_ref().expect("sandbox result");
            assert_eq!(obs.succeeded_count, 0);
            assert_eq!(
                obs.error_categories,
                vec![
                    ErrorCategory::PermissionDenial,
                    ErrorCategory::PermissionDenial,
                ]
            );
        }

        #[track_caller]
        pub(crate) fn given_a_provider_profile_declares_two_distinct_https_origins(&mut self) {
            let obs = self.protocol_driver.stage_cross_origin_redirect_provider(
                &self.aliases.alias("cross-origin"),
                "origin-a.example.test",
                "origin-b.example.test",
                &self.aliases.secret("api-key"),
            );
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_the_first_declared_host_redirects_to_the_second_declared_host(
            &mut self,
        ) {
            let obs = self
                .protocol_driver
                .execute_cross_origin_redirect(&self.aliases.secret("redirect-header"))
                .await;
            self.redirect_outcome = Some(obs);
        }

        #[track_caller]
        pub(crate) fn then_the_runtime_strips_sensitive_headers_before_sending_the_redirected_request(
            &self,
        ) {
            let obs = self.redirect_outcome.as_ref().expect("redirect result");
            assert!(obs.succeeded);
            assert_eq!(obs.sensitive_headers_on_target, 0);
            assert!(obs.trace_header_preserved);
            assert_eq!(obs.final_state, ExecutionState::Completed);
        }

        #[track_caller]
        pub(crate) fn given_a_declared_https_host_chains_redirects_past_the_configured_hop_limit(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_redirect_hop_limit_provider(
                &self.aliases.alias("hop-provider"),
                "hop.example.test",
                2,
                &self.aliases.secret("api-key"),
            );
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_the_runtime_tracks_the_redirect_hop_count(&mut self) {
            let obs = self
                .protocol_driver
                .execute_excessive_redirect_chain()
                .await;
            self.sandbox_outcome = Some(obs);
        }

        #[track_caller]
        pub(crate) fn then_the_runtime_aborts_the_chain_and_emits_a_network_transport_error(&self) {
            let obs = self.sandbox_outcome.as_ref().expect("sandbox result");
            assert_eq!(obs.succeeded_count, 0);
            assert_eq!(obs.error_categories, vec![ErrorCategory::NetworkTransport]);
        }

        pub(crate) async fn when_the_adapter_reads_an_undeclared_environment_variable(&mut self) {
            let obs = self
                .protocol_driver
                .attempt_undeclared_env_read("UNDECLARED_PROVIDER_SECRET")
                .await;
            self.sandbox_outcome = Some(obs);
        }

        pub(crate) async fn when_the_adapter_attempts_a_filesystem_read_write_delete_or_metadata_lookup(
            &mut self,
        ) {
            let obs = self.protocol_driver.attempt_filesystem_operations().await;
            self.sandbox_outcome = Some(obs);
        }

        #[track_caller]
        pub(crate) fn then_the_runtime_blocks_the_operation_and_emits_a_permission_denial_error(
            &self,
        ) {
            let obs = self.sandbox_outcome.as_ref().expect("sandbox result");
            assert_eq!(obs.succeeded_count, 0);
            assert_eq!(
                obs.error_categories,
                vec![
                    ErrorCategory::PermissionDenial,
                    ErrorCategory::PermissionDenial,
                    ErrorCategory::PermissionDenial,
                    ErrorCategory::PermissionDenial,
                ]
            );
        }

        pub(crate) async fn when_the_adapter_invokes_a_subprocess_socket_ffi_system_query_or_process_exit(
            &mut self,
        ) {
            let obs = self
                .protocol_driver
                .attempt_forbidden_process_native_socket()
                .await;
            self.sandbox_outcome = Some(obs);
        }

        pub(crate) async fn when_the_adapter_uses_persistent_storage_shared_memory_web_workers_dynamic_code_evaluation_or_remote_imports(
            &mut self,
        ) {
            let obs = self
                .protocol_driver
                .attempt_forbidden_storage_memory_worker_eval()
                .await;
            self.sandbox_outcome = Some(obs);
        }

        #[track_caller]
        pub(crate) fn then_the_runtime_blocks_the_capability_and_emits_a_permission_denial_error(
            &self,
        ) {
            let obs = self.sandbox_outcome.as_ref().expect("sandbox result");
            assert_eq!(obs.succeeded_count, 0);
            assert!(obs.error_categories.len() >= 5);
            assert_eq!(obs.error_categories[0], ErrorCategory::PermissionDenial);
            assert_eq!(obs.error_categories[1], ErrorCategory::PermissionDenial);
            assert_eq!(obs.error_categories[2], ErrorCategory::PermissionDenial);
            assert_eq!(obs.error_categories[3], ErrorCategory::PermissionDenial);
            assert_eq!(obs.error_categories[4], ErrorCategory::PermissionDenial);
        }

        #[track_caller]
        pub(crate) fn given_a_second_provider_owns_its_own_distinct_host_and_explicit_environment_binding(
            &mut self,
        ) {
            let obs = self
                .protocol_driver
                .stage_two_isolated_providers(&TwoProvidersSpec {
                    provider_a: &self.aliases.alias("provider-a"),
                    host_a: "alpha.example.test",
                    env_a: "PROVIDER_A_ENV",
                    provider_b: &self.aliases.alias("provider-b"),
                    host_b: "beta.example.test",
                    env_b: "PROVIDER_B_ENV",
                    api_key: &self.aliases.secret("api-key"),
                });
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        #[track_caller]
        pub(crate) fn and_the_caller_starts_an_execution_for_the_first_configured_provider(
            &mut self,
        ) {
            let obs = self.setup.as_ref().expect("two providers staged");
            assert!(obs.ready);
        }

        pub(crate) async fn when_the_first_adapter_targets_the_second_provider_host_or_environment_binding(
            &mut self,
        ) {
            let obs = self.protocol_driver.attempt_cross_provider_access().await;
            self.sandbox_outcome = Some(obs);
        }

        #[track_caller]
        pub(crate) fn then_the_runtime_blocks_the_access_and_emits_a_permission_denial_error(
            &self,
        ) {
            let obs = self.sandbox_outcome.as_ref().expect("sandbox result");
            assert_eq!(obs.succeeded_count, 0);
            assert_eq!(
                obs.error_categories,
                vec![
                    ErrorCategory::PermissionDenial,
                    ErrorCategory::PermissionDenial,
                ]
            );
        }

        pub(crate) async fn given_an_active_execution_runs_with_a_snapshotted_permission_profile(
            &mut self,
        ) {
            let obs = self
                .protocol_driver
                .stage_active_execution_for_snapshot_update(
                    &self.aliases.alias("snapshot-provider"),
                    "initial.example.test",
                    "updated.example.test",
                    &self.aliases.secret("api-key"),
                )
                .await;
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_the_provider_configuration_changes_its_allowed_hosts_after_execution_starts(
            &mut self,
        ) {
            let obs = self
                .protocol_driver
                .update_provider_hosts_during_active_run()
                .await;
            self.snapshot_outcome = Some(obs);
        }

        #[track_caller]
        pub(crate) fn then_the_active_execution_keeps_its_original_snapshotted_permission_profile(
            &self,
        ) {
            let obs = self.snapshot_outcome.as_ref().expect("snapshot result");
            assert!(obs.original_host_still_allowed);
            assert!(obs.updated_host_blocked);
            assert_eq!(obs.final_state, ExecutionState::Completed);
        }

        // -------------------------------------------------------------------------
        // Rule 4: Execution isolation & unforgeable stream handles (Scenarios 26-27)
        // -------------------------------------------------------------------------

        #[track_caller]
        pub(crate) fn given_two_executions_run_concurrently_or_sequentially_on_the_same_provider(
            &mut self,
        ) {
            let obs = self
                .protocol_driver
                .stage_isolation_provider(&self.aliases.alias("isolation-provider"));
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_the_first_execution_sets_global_adapter_state_timers_and_credentials(
            &mut self,
        ) {
            let obs = self
                .protocol_driver
                .execute_isolated_runs(
                    &self.aliases.secret("run-one"),
                    &self.aliases.secret("run-two"),
                )
                .await;
            self.isolation_outcome = Some(obs);
        }

        #[track_caller]
        pub(crate) fn then_the_second_execution_sees_zero_global_state_timers_or_credentials_from_the_first(
            &self,
        ) {
            let obs = self.isolation_outcome.as_ref().expect("isolation result");
            assert!(obs.sequential_isolated);
            assert!(obs.concurrent_isolated);
            assert!(obs.credentials_isolated);
        }

        #[track_caller]
        pub(crate) fn given_two_executions_run_concurrently_with_separate_stream_handles(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_concurrent_stream_handles(
                &self.aliases.alias("handle-provider"),
                &self.aliases.secret("api-key"),
            );
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_one_adapter_tries_to_emit_onto_or_forge_another_execution_stream_handle(
            &mut self,
        ) {
            let obs = self.protocol_driver.attempt_forged_stream_emit().await;
            self.forge_outcome = Some(obs);
        }

        #[track_caller]
        pub(crate) fn then_the_runtime_rejects_the_emission_and_protects_the_target_stream(&self) {
            let obs = self.forge_outcome.as_ref().expect("forge result");
            assert_eq!(
                obs.forge_error_category,
                Some(ErrorCategory::AdapterRuntime)
            );
            assert_eq!(obs.forged_events_on_target, 0);
            assert!(obs.target_completed);
        }

        // -------------------------------------------------------------------------
        // Rule 5: Ordered streaming & backpressure (Scenarios 28-30)
        // -------------------------------------------------------------------------

        pub(crate) async fn when_the_adapter_emits_a_text_chunk_and_a_tool_call_before_completion(
            &mut self,
        ) {
            let obs = self.protocol_driver.execute_text_and_tool_stream().await;
            self.stream_outcome = Some(obs);
        }

        #[track_caller]
        pub(crate) fn then_the_caller_receives_both_events_before_completion_arrives(&self) {
            let obs = self.stream_outcome.as_ref().expect("stream result");
            assert_eq!(
                obs.event_kinds,
                vec![
                    String::from("text_chunk"),
                    String::from("tool_call"),
                    String::from("completion"),
                ]
            );
            assert_eq!(obs.final_state, ExecutionState::Completed);
        }

        pub(crate) async fn when_the_adapter_emits_text_tool_call_usage_update_and_completion_events(
            &mut self,
        ) {
            let obs = self.protocol_driver.execute_all_event_types_stream().await;
            self.stream_outcome = Some(obs);
        }

        #[track_caller]
        pub(crate) fn then_the_caller_receives_contiguous_sequence_numbers_starting_at_zero_with_zero_gaps(
            &self,
        ) {
            let obs = self.stream_outcome.as_ref().expect("stream result");
            assert_eq!(obs.sequences, vec![0, 1, 2, 3]);
            assert_eq!(obs.final_state, ExecutionState::Completed);
        }

        #[track_caller]
        pub(crate) fn given_an_execution_runs_with_a_full_bounded_queue_while_the_consumer_pauses_reading(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_backpressure_execution(
                &self.aliases.alias("bp-provider"),
                &self.aliases.secret("api-key"),
            );
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_the_adapter_attempts_another_emission_during_backpressure(
            &mut self,
        ) {
            let obs = self.protocol_driver.trigger_full_queue_backpressure().await;
            self.backpressure_outcome = Some(obs);
        }

        #[track_caller]
        pub(crate) fn then_the_runtime_suspends_emission_and_pauses_the_idle_chunk_timer_while_total_deadline_runs(
            &self,
        ) {
            let obs = self
                .backpressure_outcome
                .as_ref()
                .expect("backpressure result");
            assert!(obs.emission_suspended);
            assert!(obs.idle_timer_paused);
            assert!(obs.total_deadline_triggered_timeout);
            assert_eq!(obs.resumed_sequences, vec![0, 1, 2]);
        }

        // -------------------------------------------------------------------------
        // Rule 6: Terminal state monotonicity (Scenarios 31-34)
        // -------------------------------------------------------------------------

        #[track_caller]
        pub(crate) fn given_an_execution_is_in_the_pending_state_with_zero_prior_chunks(&mut self) {
            let obs = self.protocol_driver.stage_pending_execution(
                &self.aliases.alias("pending-provider"),
                &self.aliases.secret("api-key"),
            );
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_the_adapter_emits_a_valid_completion_event(&mut self) {
            let obs = self.protocol_driver.execute_immediate_completion().await;
            self.stream_outcome = Some(obs);
        }

        #[track_caller]
        pub(crate) fn then_the_runtime_transitions_directly_to_completed_and_delivers_the_completion_event(
            &self,
        ) {
            let obs = self.stream_outcome.as_ref().expect("stream result");
            assert_eq!(obs.final_state, ExecutionState::Completed);
            assert_eq!(obs.sequences, vec![0]);
            assert_eq!(obs.event_kinds, vec![String::from("completion")]);
        }

        pub(crate) async fn given_an_execution_reaches_the_completed_state_and_drains_all_events(
            &mut self,
        ) {
            let obs = self
                .protocol_driver
                .stage_drained_completed_execution(
                    &self.aliases.alias("completed-provider"),
                    &self.aliases.secret("api-key"),
                )
                .await;
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn given_an_execution_reaches_the_failed_cancelled_or_timed_out_state_after_terminal_delivery(
            &mut self,
        ) {
            let obs = self
                .protocol_driver
                .stage_drained_terminal_error_executions(
                    &self.aliases.alias("terminal-provider"),
                    &self.aliases.secret("api-key"),
                )
                .await;
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_the_caller_reads_from_the_stream_again(&mut self) {
            let obs = self
                .protocol_driver
                .poll_staged_terminal_streams_again()
                .await;
            self.terminal_outcome = Some(obs);
        }

        #[track_caller]
        pub(crate) fn then_the_stream_reports_end_of_stream_and_delivers_zero_events(&self) {
            let obs = self.terminal_outcome.as_ref().expect("terminal result");
            assert_eq!(obs.states_after, vec![ExecutionState::Completed]);
            assert_eq!(obs.extra_events_delivered, 0);
        }

        #[track_caller]
        pub(crate) fn then_the_stream_delivers_zero_events_after_that_terminal_outcome(&self) {
            let obs = self.terminal_outcome.as_ref().expect("terminal result");
            assert_eq!(
                obs.states_after,
                vec![
                    ExecutionState::Failed,
                    ExecutionState::Cancelled,
                    ExecutionState::TimedOut,
                ]
            );
            assert_eq!(obs.extra_events_delivered, 0);
        }

        pub(crate) async fn given_an_execution_already_holds_a_completed_failed_cancelled_or_timed_out_state(
            &mut self,
        ) {
            let obs = self
                .protocol_driver
                .stage_all_terminal_states(
                    &self.aliases.alias("all-terminal"),
                    &self.aliases.secret("api-key"),
                )
                .await;
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_the_adapter_emits_an_event_or_throws_a_late_rejection(&mut self) {
            let obs = self
                .protocol_driver
                .attempt_post_terminal_emissions_and_rejections()
                .await;
            self.terminal_outcome = Some(obs);
        }

        #[track_caller]
        pub(crate) fn then_the_runtime_drops_it_after_teardown_and_preserves_the_terminal_state(
            &self,
        ) {
            let obs = self.terminal_outcome.as_ref().expect("terminal result");
            assert_eq!(obs.states_after, obs.states_before);
            assert_eq!(obs.dropped_post_terminal_writes, 4);
            assert_eq!(obs.ignored_late_rejections, 4);
        }

        // -------------------------------------------------------------------------
        // Rule 7: First-terminal-state arbitration, drain/drop, teardown (Scenarios 35-41)
        // -------------------------------------------------------------------------

        #[track_caller]
        pub(crate) fn given_an_active_execution_has_unread_queued_events_in_a_full_bounded_queue(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_full_queue_for_terminal_drain(
                &self.aliases.alias("drain-provider"),
                &self.aliases.secret("api-key"),
            );
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_the_adapter_finishes_with_completion_or_fails_with_an_error(
            &mut self,
        ) {
            let obs = self.protocol_driver.terminate_full_queue_runs().await;
            self.drain_outcome = Some(obs);
        }

        #[track_caller]
        pub(crate) fn then_the_runtime_blocks_new_emissions_drains_queued_events_in_order_and_delivers_the_terminal_item(
            &self,
        ) {
            let obs = self.drain_outcome.as_ref().expect("drain result");
            assert!(obs.post_terminal_blocked);
            assert_eq!(obs.completed_sequences, vec![0, 1, 2]);
            assert_eq!(obs.completed_state, ExecutionState::Completed);
            assert_eq!(obs.failed_sequences, vec![0, 1]);
            assert_eq!(
                obs.failed_error_category,
                Some(ErrorCategory::UpstreamProvider)
            );
            assert_eq!(obs.failed_state, ExecutionState::Failed);
        }

        #[track_caller]
        pub(crate) fn given_an_execution_runs_in_pending_or_streaming_state_on_a_native_host_with_unread_buffered_events(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_buffered_work_for_cancel(
                &self.aliases.alias("cancel-provider"),
                &self.aliases.secret("api-key"),
            );
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_the_caller_cancels_that_execution_during_a_cpu_loop_or_async_task(
            &mut self,
        ) {
            let obs = self
                .protocol_driver
                .cancel_during_cpu_and_async_work()
                .await;
            self.preemption_outcome = Some(obs);
        }

        #[track_caller]
        pub(crate) fn then_the_runtime_preempts_execution_drops_unread_buffered_events_and_emits_a_cancellation_error(
            &self,
        ) {
            let obs = self.preemption_outcome.as_ref().expect("cancel result");
            assert_eq!(obs.leaked_buffered_events, 0);
            assert_eq!(
                obs.error_categories,
                vec![ErrorCategory::Cancellation, ErrorCategory::Cancellation]
            );
            assert_eq!(
                obs.final_states,
                vec![ExecutionState::Cancelled, ExecutionState::Cancelled]
            );
        }

        #[track_caller]
        pub(crate) fn given_an_execution_runs_on_a_native_host_with_unread_buffered_events(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_buffered_work_for_timeout(
                &self.aliases.alias("timeout-provider"),
                &self.aliases.secret("api-key"),
            );
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_the_total_execution_deadline_or_idle_chunk_timeout_expires_during_a_cpu_loop_or_async_task(
            &mut self,
        ) {
            let obs = self
                .protocol_driver
                .timeout_during_cpu_and_async_work()
                .await;
            self.preemption_outcome = Some(obs);
        }

        #[track_caller]
        pub(crate) fn then_the_runtime_preempts_execution_drops_unread_buffered_events_and_emits_a_timeout_error(
            &self,
        ) {
            let obs = self.preemption_outcome.as_ref().expect("timeout result");
            assert_eq!(obs.leaked_buffered_events, 0);
            assert_eq!(
                obs.error_categories,
                vec![ErrorCategory::Timeout, ErrorCategory::Timeout]
            );
            assert_eq!(
                obs.final_states,
                vec![ExecutionState::TimedOut, ExecutionState::TimedOut]
            );
        }

        #[track_caller]
        pub(crate) fn and_the_runtime_leaves_zero_active_executions_clears_timers_aborts_network_handles_and_closes_the_stream(
            &self,
        ) {
            let obs = self.preemption_outcome.as_ref().expect("teardown result");
            assert_eq!(obs.resources.active_executions, 0);
            assert_eq!(obs.resources.active_timers, 0);
            assert_eq!(obs.resources.open_network_handles, 0);
            assert!(obs.resources.stream_closed);
            assert!(obs.resources.isolate_reclaimed);
        }

        #[track_caller]
        pub(crate) fn given_an_active_execution_waits_on_asynchronous_work_inside_an_edge_worker(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_async_abort_execution(
                &self.aliases.alias("edge-abort-provider"),
                &self.aliases.secret("api-key"),
            );
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_the_caller_cancels_the_execution_or_an_asynchronous_timeout_expires(
            &mut self,
        ) {
            let obs = self
                .protocol_driver
                .abort_async_work_on_cancel_and_timeout()
                .await;
            self.preemption_outcome = Some(obs);
        }

        #[track_caller]
        pub(crate) fn then_the_runtime_fires_the_abort_signal_drops_buffered_events_emits_the_terminal_error_and_releases_resources(
            &self,
        ) {
            let obs = self.preemption_outcome.as_ref().expect("abort result");
            assert!(obs.abort_signals_fired);
            assert_eq!(obs.leaked_buffered_events, 0);
            assert_eq!(
                obs.error_categories,
                vec![ErrorCategory::Cancellation, ErrorCategory::Timeout]
            );
            assert_eq!(obs.resources.active_executions, 0);
            assert_eq!(obs.resources.active_timers, 0);
            assert_eq!(obs.resources.open_network_handles, 0);
            assert!(obs.resources.stream_closed);
            assert!(obs.resources.isolate_reclaimed);
        }

        pub(crate) async fn given_an_active_execution_streams_events_to_a_consumer(&mut self) {
            let obs = self
                .protocol_driver
                .stage_streaming_execution_for_drop(
                    &self.aliases.alias("drop-provider"),
                    &self.aliases.secret("api-key"),
                )
                .await;
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_the_consumer_drops_or_closes_the_stream_before_completion(
            &mut self,
        ) {
            let obs = self
                .protocol_driver
                .drop_stream_consumer_before_completion()
                .await;
            self.preemption_outcome = Some(obs);
        }

        #[track_caller]
        pub(crate) fn then_the_runtime_cancels_the_execution_and_releases_all_timers_network_handles_and_runtime_resources(
            &self,
        ) {
            let obs = self.preemption_outcome.as_ref().expect("drop result");
            assert_eq!(obs.final_states, vec![ExecutionState::Cancelled]);
            assert_eq!(obs.resources.active_executions, 0);
            assert_eq!(obs.resources.active_timers, 0);
            assert_eq!(obs.resources.open_network_handles, 0);
            assert!(obs.resources.stream_closed);
            assert!(obs.resources.isolate_reclaimed);
        }

        #[track_caller]
        pub(crate) fn given_an_active_execution_finishes_while_the_caller_sends_a_cancellation(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_completion_cancel_race(
                &self.aliases.alias("race-provider"),
                &self.aliases.secret("api-key"),
            );
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_both_terminal_transitions_race(&mut self) {
            let obs = self
                .protocol_driver
                .race_completion_and_cancellation()
                .await;
            self.race_outcome = Some(obs);
        }

        #[track_caller]
        pub(crate) fn then_the_runtime_commits_exactly_one_terminal_state_and_releases_all_runtime_resources(
            &self,
        ) {
            let obs = self.race_outcome.as_ref().expect("race result");
            assert!(obs.iterations >= 4);
            assert_eq!(obs.consistent_winners, obs.iterations);
            assert_eq!(obs.resources.active_executions, 0);
            assert_eq!(obs.resources.active_timers, 0);
            assert_eq!(obs.resources.open_network_handles, 0);
            assert!(obs.resources.stream_closed);
            assert!(obs.resources.isolate_reclaimed);
        }

        pub(crate) async fn given_an_execution_reaches_the_completed_or_failed_state_and_drains_queued_events(
            &mut self,
        ) {
            let obs = self
                .protocol_driver
                .stage_completed_and_failed_for_teardown(
                    &self.aliases.alias("teardown-provider"),
                    &self.aliases.secret("api-key"),
                )
                .await;
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_teardown_finishes(&mut self) {
            let obs = self
                .protocol_driver
                .finalize_completed_and_failed_teardown()
                .await;
            self.preemption_outcome = Some(obs);
        }

        #[track_caller]
        pub(crate) fn then_the_runtime_leaves_zero_active_executions_clears_timers_stops_background_tasks_aborts_network_handles_and_closes_the_stream(
            &self,
        ) {
            let obs = self.preemption_outcome.as_ref().expect("teardown result");
            assert_eq!(
                obs.final_states,
                vec![ExecutionState::Completed, ExecutionState::Failed]
            );
            assert_eq!(obs.resources.active_executions, 0);
            assert_eq!(obs.resources.active_timers, 0);
            assert_eq!(obs.resources.open_network_handles, 0);
            assert!(obs.resources.stream_closed);
            assert!(obs.resources.isolate_reclaimed);
        }

        // -------------------------------------------------------------------------
        // Rule 8: Cancel idempotence (Scenarios 42-43)
        // -------------------------------------------------------------------------

        pub(crate) async fn given_the_runtime_holds_an_execution_in_the_cancelled_state(&mut self) {
            let obs = self
                .protocol_driver
                .stage_cancelled_execution(
                    &self.aliases.alias("cancelled-provider"),
                    &self.aliases.secret("api-key"),
                )
                .await;
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_the_caller_cancels_that_execution_again(&mut self) {
            let obs = self
                .protocol_driver
                .cancel_staged_cancelled_execution()
                .await;
            self.terminal_outcome = Some(obs);
        }

        #[track_caller]
        pub(crate) fn then_the_runtime_keeps_the_cancelled_state_and_emits_zero_new_events(&self) {
            let obs = self.terminal_outcome.as_ref().expect("cancel result");
            assert_eq!(obs.states_after, vec![ExecutionState::Cancelled]);
            assert_eq!(obs.extra_events_delivered, 0);
        }

        pub(crate) async fn given_the_runtime_holds_an_execution_in_the_completed_failed_or_timed_out_state(
            &mut self,
        ) {
            let obs = self
                .protocol_driver
                .stage_non_cancelled_terminal_states(
                    &self.aliases.alias("terminal-cancel-provider"),
                    &self.aliases.secret("api-key"),
                )
                .await;
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_the_caller_cancels_that_execution(&mut self) {
            let obs = self
                .protocol_driver
                .cancel_staged_terminal_executions()
                .await;
            self.terminal_outcome = Some(obs);
        }

        #[track_caller]
        pub(crate) fn then_the_runtime_preserves_the_original_terminal_state_and_emits_zero_new_events(
            &self,
        ) {
            let obs = self.terminal_outcome.as_ref().expect("terminal result");
            assert_eq!(obs.states_after, obs.states_before);
            assert_eq!(
                obs.states_after,
                vec![
                    ExecutionState::Completed,
                    ExecutionState::Failed,
                    ExecutionState::TimedOut,
                ]
            );
            assert_eq!(obs.extra_events_delivered, 0);
        }

        // -------------------------------------------------------------------------
        // Rule 9: Structured error mapping (Scenarios 44-50)
        // -------------------------------------------------------------------------

        pub(crate) async fn when_the_provider_rejects_the_credential(&mut self) {
            let obs = self.protocol_driver.trigger_provider_auth_rejection().await;
            self.error_mapping_outcome = Some(obs);
        }

        #[track_caller]
        pub(crate) fn then_the_runtime_emits_an_authentication_error_without_consuming_a_sequence_number(
            &self,
        ) {
            let obs = self
                .error_mapping_outcome
                .as_ref()
                .expect("error mapping result");
            assert_eq!(obs.categories, vec![ErrorCategory::Authentication]);
            assert!(obs.zero_sequence_consumed_by_error);
            assert_eq!(obs.prior_sequences.len(), 0);
        }

        pub(crate) async fn when_the_provider_returns_a_rate_limit_with_a_positive_retry_delay(
            &mut self,
        ) {
            let obs = self
                .protocol_driver
                .trigger_rate_limit_with_valid_delay(2_500)
                .await;
            self.error_mapping_outcome = Some(obs);
        }

        #[track_caller]
        pub(crate) fn then_the_runtime_emits_a_rate_limit_error_carrying_that_delay_in_whole_milliseconds(
            &self,
        ) {
            let obs = self
                .error_mapping_outcome
                .as_ref()
                .expect("error mapping result");
            assert_eq!(obs.categories, vec![ErrorCategory::RateLimit]);
            assert_eq!(obs.retry_after_delays, vec![Some(2_500)]);
            assert!(obs.zero_sequence_consumed_by_error);
        }

        pub(crate) async fn when_the_provider_returns_a_rate_limit_with_no_delay_or_a_negative_or_malformed_delay(
            &mut self,
        ) {
            let obs = self
                .protocol_driver
                .trigger_rate_limit_with_invalid_delays()
                .await;
            self.error_mapping_outcome = Some(obs);
        }

        #[track_caller]
        pub(crate) fn then_the_runtime_emits_a_rate_limit_error_without_a_retry_delay(&self) {
            let obs = self
                .error_mapping_outcome
                .as_ref()
                .expect("error mapping result");
            assert_eq!(
                obs.categories,
                vec![
                    ErrorCategory::RateLimit,
                    ErrorCategory::RateLimit,
                    ErrorCategory::RateLimit,
                    ErrorCategory::RateLimit,
                ]
            );
            assert_eq!(obs.retry_after_delays, vec![None, None, None, None]);
        }

        pub(crate) async fn when_a_network_transport_failure_or_upstream_provider_failure_occurs(
            &mut self,
        ) {
            let obs = self
                .protocol_driver
                .trigger_transport_and_upstream_faults()
                .await;
            self.error_mapping_outcome = Some(obs);
        }

        #[track_caller]
        pub(crate) fn then_the_runtime_emits_a_network_transport_error_or_upstream_provider_error_accordingly(
            &self,
        ) {
            let obs = self
                .error_mapping_outcome
                .as_ref()
                .expect("error mapping result");
            assert_eq!(
                obs.categories,
                vec![
                    ErrorCategory::NetworkTransport,
                    ErrorCategory::UpstreamProvider,
                ]
            );
        }

        pub(crate) async fn when_the_adapter_exits_without_completion_emits_a_malformed_or_oversized_event_or_leaves_an_unhandled_rejection(
            &mut self,
        ) {
            let obs = self
                .protocol_driver
                .trigger_adapter_protocol_violations()
                .await;
            self.error_mapping_outcome = Some(obs);
        }

        #[track_caller]
        pub(crate) fn then_the_runtime_transitions_to_failed_and_emits_an_adapter_runtime_error(
            &self,
        ) {
            let obs = self
                .error_mapping_outcome
                .as_ref()
                .expect("error mapping result");
            assert_eq!(
                obs.categories,
                vec![
                    ErrorCategory::AdapterRuntime,
                    ErrorCategory::AdapterRuntime,
                    ErrorCategory::AdapterRuntime,
                    ErrorCategory::AdapterRuntime,
                ]
            );
            assert_eq!(
                obs.final_states,
                vec![
                    ExecutionState::Failed,
                    ExecutionState::Failed,
                    ExecutionState::Failed,
                    ExecutionState::Failed,
                ]
            );
        }

        pub(crate) async fn when_the_execution_exceeds_runtime_memory_diagnostic_log_cap_or_execution_resource_limits(
            &mut self,
        ) {
            let obs = self.protocol_driver.trigger_resource_exhaustion().await;
            self.error_mapping_outcome = Some(obs);
        }

        #[track_caller]
        pub(crate) fn then_the_runtime_transitions_to_failed_and_emits_a_resource_limit_error(
            &self,
        ) {
            let obs = self
                .error_mapping_outcome
                .as_ref()
                .expect("error mapping result");
            assert_eq!(
                obs.categories,
                vec![
                    ErrorCategory::ResourceLimit,
                    ErrorCategory::ResourceLimit,
                    ErrorCategory::ResourceLimit,
                ]
            );
            assert_eq!(obs.final_states[0], ExecutionState::Failed);
            assert_eq!(obs.final_states[1], ExecutionState::Failed);
        }

        #[track_caller]
        pub(crate) fn given_an_active_execution_delivers_two_ordered_text_chunks_with_sequences_zero_and_one(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_mid_stream_failure_execution(
                &self.aliases.alias("mid-stream-provider"),
                &self.aliases.secret("api-key"),
            );
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_an_adapter_runtime_error_occurs_before_completion(&mut self) {
            let obs = self
                .protocol_driver
                .trigger_mid_stream_adapter_error()
                .await;
            self.error_mapping_outcome = Some(obs);
        }

        #[track_caller]
        pub(crate) fn then_the_caller_receives_sequences_zero_and_one_before_receiving_the_adapter_runtime_error(
            &self,
        ) {
            let obs = self
                .error_mapping_outcome
                .as_ref()
                .expect("mid-stream result");
            assert_eq!(obs.prior_sequences, vec![0, 1]);
            assert_eq!(obs.categories, vec![ErrorCategory::AdapterRuntime]);
            assert!(obs.zero_sequence_consumed_by_error);
        }

        // -------------------------------------------------------------------------
        // Rule 10: Secret redaction (Scenarios 51-53)
        // -------------------------------------------------------------------------

        #[track_caller]
        pub(crate) fn given_an_execution_uses_explicit_credentials_explicit_environment_secrets_sensitive_headers_and_sensitive_query_parameters(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_secret_error_context(
                &self.aliases.alias("redact-err-provider"),
                "sk-live/alpha+beta\"quote=99",
                &self.aliases.secret("env-secret"),
                &self.aliases.secret("hdr-secret"),
                &self.aliases.secret("qry-secret"),
            );
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_any_structured_error_occurs_with_raw_encoded_escaped_or_named_sensitive_header_or_parameter_values(
            &mut self,
        ) {
            let obs = self.protocol_driver.trigger_secret_bearing_error().await;
            self.redaction_outcome = Some(obs);
        }

        #[track_caller]
        pub(crate) fn then_the_emitted_structured_error_text_redacts_every_secret_and_sensitive_header_or_query_value(
            &self,
        ) {
            let obs = self.redaction_outcome.as_ref().expect("redaction result");
            assert_eq!(obs.leaked_values.len(), 0);
            assert!(obs.redaction_marker_present);
        }

        #[track_caller]
        pub(crate) fn given_an_active_execution_logs_secret_credentials_sensitive_headers_or_sensitive_query_parameters(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_secret_diagnostic_log_context(
                &self.aliases.alias("redact-log-provider"),
                &self.aliases.secret("log-cred"),
                &self.aliases.secret("log-hdr"),
                &self.aliases.secret("log-qry"),
            );
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_the_runtime_captures_diagnostic_log_output_within_the_byte_cap(
            &mut self,
        ) {
            let obs = self.protocol_driver.capture_diagnostic_log_output().await;
            self.redaction_outcome = Some(obs);
        }

        #[track_caller]
        pub(crate) fn then_the_diagnostic_log_redacts_every_configured_secret_sensitive_header_and_sensitive_query_parameter(
            &self,
        ) {
            let obs = self.redaction_outcome.as_ref().expect("redaction result");
            assert_eq!(obs.leaked_values.len(), 0);
            assert!(obs.redaction_marker_present);
            assert!(obs.diagnostic_log_bytes > 0);
            assert!(obs.diagnostic_log_bytes <= obs.diagnostic_log_cap);
        }

        #[track_caller]
        pub(crate) fn given_an_execution_uses_a_secret_credential_and_a_configured_minimum_secret_length_threshold(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_stream_redaction_context(
                &self.aliases.alias("redact-stream-provider"),
                &self.aliases.secret("stream-cred"),
                "ok!",
                6,
            );
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_the_adapter_emits_a_stream_event_containing_the_secret_and_short_unrelated_text_below_that_threshold(
            &mut self,
        ) {
            let obs = self
                .protocol_driver
                .emit_secret_and_short_text_event()
                .await;
            self.redaction_outcome = Some(obs);
        }

        #[track_caller]
        pub(crate) fn then_the_delivered_event_payload_and_metadata_redact_the_secret_and_leave_the_short_text_intact(
            &self,
        ) {
            let obs = self.redaction_outcome.as_ref().expect("redaction result");
            assert_eq!(obs.leaked_values.len(), 0);
            assert!(obs.redaction_marker_present);
            assert!(obs.observed_payload_short_text_preserved);
            assert!(obs.observed_metadata_short_text_preserved);
        }

        // -------------------------------------------------------------------------
        // Rule 11: Native host and edge worker parity (Scenarios 54-57)
        // -------------------------------------------------------------------------

        #[track_caller]
        pub(crate) fn given_the_same_adapter_runs_in_a_native_host_environment_and_an_edge_worker_environment(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_parity_environments(
                &self.aliases.alias("parity-provider"),
                "parity.example.test",
                &self.aliases.secret("parity-cred"),
            );
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_both_environments_execute_the_same_valid_request(&mut self) {
            let obs = self.protocol_driver.execute_parity_valid_request().await;
            self.parity_outcome = Some(obs);
        }

        #[track_caller]
        pub(crate) fn then_both_environments_deliver_identical_zero_based_stream_event_sequences(
            &self,
        ) {
            let obs = self.parity_outcome.as_ref().expect("parity result");
            assert!(obs.sequences_match);
            assert_eq!(obs.observed_sequences, vec![0, 1, 2, 3]);
        }

        pub(crate) async fn when_the_adapter_attempts_a_filesystem_read_subprocess_launch_persistent_storage_or_undeclared_network_call(
            &mut self,
        ) {
            let obs = self
                .protocol_driver
                .execute_parity_forbidden_capabilities()
                .await;
            self.parity_outcome = Some(obs);
        }

        #[track_caller]
        pub(crate) fn then_both_environments_block_the_operation_and_emit_a_permission_denial_error(
            &self,
        ) {
            let obs = self.parity_outcome.as_ref().expect("parity result");
            assert!(obs.categories_match);
            assert_eq!(
                obs.observed_categories,
                vec![
                    ErrorCategory::PermissionDenial,
                    ErrorCategory::PermissionDenial,
                    ErrorCategory::PermissionDenial,
                    ErrorCategory::PermissionDenial,
                ]
            );
        }

        pub(crate) async fn when_both_environments_hit_the_same_failure_condition(&mut self) {
            let obs = self
                .protocol_driver
                .execute_parity_failure_conditions()
                .await;
            self.parity_outcome = Some(obs);
        }

        #[track_caller]
        pub(crate) fn then_both_environments_emit_identical_structured_error_categories_with_zero_secret_values(
            &self,
        ) {
            let obs = self.parity_outcome.as_ref().expect("parity result");
            assert!(obs.categories_match);
            assert_eq!(obs.leaked_values.len(), 0);
            assert_eq!(
                obs.observed_categories,
                vec![
                    ErrorCategory::Authentication,
                    ErrorCategory::RateLimit,
                    ErrorCategory::NetworkTransport,
                    ErrorCategory::UpstreamProvider,
                    ErrorCategory::AdapterRuntime,
                ]
            );
        }

        #[track_caller]
        pub(crate) fn given_a_synchronous_cpu_infinite_loop_runs_inside_an_edge_worker_environment(
            &mut self,
        ) {
            let obs = self.protocol_driver.stage_edge_cpu_loop_boundary(
                &self.aliases.alias("edge-cpu-provider"),
                &self.aliases.secret("api-key"),
            );
            assert!(obs.ready);
            self.setup = Some(obs);
        }

        pub(crate) async fn when_the_edge_platform_cpu_execution_limit_expires(&mut self) {
            let obs = self.protocol_driver.expire_edge_cpu_execution_limit().await;
            self.cpu_boundary_outcome = Some(obs);
        }

        #[track_caller]
        pub(crate) fn then_the_edge_platform_terminates_the_isolate_rather_than_the_runtime_preempting_synchronously(
            &self,
        ) {
            let obs = self
                .cpu_boundary_outcome
                .as_ref()
                .expect("cpu boundary result");
            assert!(obs.platform_terminated);
            assert_eq!(obs.error_category, Some(ErrorCategory::ResourceLimit));
            assert_eq!(obs.resources.active_executions, 0);
            assert!(obs.resources.stream_closed);
            assert!(obs.resources.isolate_reclaimed);
        }
    }
}

pub(crate) mod spec {
    use ewe_specs::{scenario, specification, AsyncFixture};

    use crate::dsl::RuntimeDsl;
    use crate::protocol::RuntimeProtocol;

    /// Executable specification for Story 01 (`01-js-provider-runtime`).
    pub struct JsProviderRuntimeSpec<'a, F: AsyncFixture> {
        dsl: RuntimeDsl<'a, F::ProtocolDriver>,
    }

    #[specification(tests = runtime_cases, async_fixture)]
    impl<'a, F> JsProviderRuntimeSpec<'a, F>
    where
        F: AsyncFixture,
        F::ProtocolDriver: RuntimeProtocol,
    {
        /// Binds one fresh fixture driver into a fresh DSL with isolated aliases.
        pub fn new(fixture: &'a mut F) -> Self {
            Self {
                dsl: RuntimeDsl::new(fixture.protocol_driver()),
            }
        }

        // -------------------------------------------------------------------------
        // Rule 1: Pre-start validation
        // -------------------------------------------------------------------------

        #[scenario]
        #[valtron::test]
        pub async fn valid_explicit_authentication_mode_starts_an_execution(&mut self) {
            self.dsl
                .given_a_configured_provider_is_ready_in_the_js_provider_runtime();
            self.dsl
                .and_the_caller_holds_an_allowed_api_key_bearer_token_or_cloud_credentials();
            self.dsl.when_the_caller_starts_a_provider_execution().await;
            self.dsl
                .then_the_runtime_creates_an_active_execution_and_opens_an_ordered_stream();
        }

        #[scenario]
        #[valtron::test]
        pub async fn unknown_provider_rejects_before_creating_an_active_execution(&mut self) {
            self.dsl
                .given_the_request_names_an_unregistered_provider_identifier();
            self.dsl.when_the_caller_starts_a_provider_execution().await;
            self.dsl
                .then_the_runtime_rejects_the_request_with_an_unknown_provider_error();
            self.dsl.and_the_runtime_creates_zero_active_executions();
        }

        #[scenario]
        #[valtron::test]
        pub async fn zero_negative_or_oversized_total_deadline_rejects_before_starting(&mut self) {
            self.dsl
                .given_the_caller_sets_a_zero_negative_or_above_bound_total_execution_deadline();
            self.dsl.when_the_caller_starts_a_provider_execution().await;
            self.dsl
                .then_the_runtime_rejects_the_request_with_an_invalid_request_error();
            self.dsl.and_the_runtime_creates_zero_active_executions();
        }

        #[scenario]
        #[valtron::test]
        pub async fn invalid_idle_chunk_timeout_rejects_before_starting(&mut self) {
            self.dsl
                .given_the_caller_sets_a_zero_negative_above_bound_or_above_deadline_idle_chunk_timeout();
            self.dsl.when_the_caller_starts_a_provider_execution().await;
            self.dsl
                .then_the_runtime_rejects_the_request_with_an_invalid_request_error();
            self.dsl.and_the_runtime_creates_zero_active_executions();
        }

        #[scenario]
        #[valtron::test]
        pub async fn invalid_event_queue_capacity_or_oversized_payload_rejects_before_starting(
            &mut self,
        ) {
            self.dsl
                .given_the_caller_sets_an_invalid_queue_capacity_or_oversized_input_payload();
            self.dsl.when_the_caller_starts_a_provider_execution().await;
            self.dsl
                .then_the_runtime_rejects_the_request_with_an_invalid_request_error();
            self.dsl.and_the_runtime_creates_zero_active_executions();
        }

        #[scenario]
        #[valtron::test]
        pub async fn missing_authentication_mode_rejects_before_starting(&mut self) {
            self.dsl.given_the_caller_supplies_no_authentication_mode();
            self.dsl.when_the_caller_starts_a_provider_execution().await;
            self.dsl
                .then_the_runtime_rejects_the_request_with_an_authentication_error();
            self.dsl.and_the_runtime_creates_zero_active_executions();
        }

        #[scenario]
        #[valtron::test]
        pub async fn disallowed_or_malformed_authentication_mode_rejects_before_starting(
            &mut self,
        ) {
            self.dsl
                .given_the_caller_supplies_a_disallowed_mode_or_empty_credential_or_cloud_key_field(
                );
            self.dsl.when_the_caller_starts_a_provider_execution().await;
            self.dsl
                .then_the_runtime_rejects_the_request_with_an_authentication_error();
            self.dsl.and_the_runtime_creates_zero_active_executions();
        }

        // -------------------------------------------------------------------------
        // Rule 2: Never reads CLI stores, keychains, or ambient env
        // -------------------------------------------------------------------------

        #[scenario]
        #[valtron::test]
        pub async fn missing_authentication_ignores_local_command_line_interface_credential_stores(
            &mut self,
        ) {
            self.dsl
                .given_local_cli_credential_stores_and_keychains_exist_on_the_machine();
            self.dsl
                .and_the_caller_supplies_no_explicit_authentication_mode();
            self.dsl.when_the_caller_starts_a_provider_execution().await;
            self.dsl
                .then_the_runtime_rejects_the_request_with_an_authentication_error();
            self.dsl
                .and_the_runtime_reads_zero_local_cli_credential_files_or_keychains();
        }

        #[scenario]
        #[valtron::test]
        pub async fn execution_reads_only_explicit_provider_environment_bindings_and_never_ambient_environment(
            &mut self,
        ) {
            self.dsl
                .given_ambient_os_environment_variables_contain_unrelated_tokens();
            self.dsl
                .and_an_active_execution_runs_with_explicit_provider_environment_bindings();
            self.dsl
                .when_the_adapter_reads_an_ambient_os_variable_name()
                .await;
            self.dsl
                .then_the_runtime_blocks_the_read_and_emits_a_permission_denial_error();
        }

        #[scenario]
        #[valtron::test]
        pub async fn running_adapter_reading_local_cli_store_or_keychain_fails_with_permission_denial(
            &mut self,
        ) {
            self.dsl
                .given_an_active_execution_runs_with_a_valid_explicit_authentication_mode();
            self.dsl
                .when_the_adapter_tries_to_read_a_local_cli_credential_store_or_os_keychain()
                .await;
            self.dsl
                .then_the_runtime_blocks_the_read_and_emits_a_permission_denial_error();
        }

        // -------------------------------------------------------------------------
        // Rule 3: Deny-by-default sandbox & immutable permission profile
        // -------------------------------------------------------------------------

        #[scenario]
        #[valtron::test]
        pub async fn declared_secure_host_and_explicit_environment_binding_succeed(&mut self) {
            self.dsl
                .given_the_caller_starts_an_execution_with_an_allowed_explicit_authentication_mode(
                );
            self.dsl
                .when_the_adapter_reads_the_explicit_environment_binding_and_calls_the_declared_https_host()
                .await;
            self.dsl
                .then_the_runtime_permits_both_operations_and_streams_the_response();
        }

        #[scenario]
        #[valtron::test]
        pub async fn undeclared_network_host_fails_with_permission_denial(&mut self) {
            self.dsl
                .given_the_caller_starts_an_execution_with_an_allowed_explicit_authentication_mode(
                );
            self.dsl
                .when_the_adapter_calls_an_undeclared_network_host()
                .await;
            self.dsl
                .then_the_runtime_blocks_the_call_and_emits_a_permission_denial_error();
        }

        #[scenario]
        #[valtron::test]
        pub async fn plain_insecure_host_without_loopback_opt_in_fails_with_permission_denial(
            &mut self,
        ) {
            self.dsl
                .given_the_caller_starts_an_execution_without_explicit_local_loopback_test_opt_in();
            self.dsl
                .when_the_adapter_calls_a_plain_hypertext_transfer_protocol_http_endpoint()
                .await;
            self.dsl
                .then_the_runtime_blocks_the_call_and_emits_a_permission_denial_error();
        }

        #[scenario]
        #[valtron::test]
        pub async fn canonical_host_check_normalizes_case_and_international_domain_names_and_rejects_userinfo_or_wrong_ports(
            &mut self,
        ) {
            self.dsl
                .given_the_profile_allows_a_canonical_idn_https_host_on_default_port();
            self.dsl
                .when_the_adapter_calls_a_uniform_resource_locator_url_with_userinfo_or_a_different_port()
                .await;
            self.dsl
                .then_the_runtime_blocks_the_call_and_emits_a_permission_denial_error();
        }

        #[scenario]
        #[valtron::test]
        pub async fn wildcard_or_private_internet_protocol_host_fails_with_permission_denial(
            &mut self,
        ) {
            self.dsl
                .given_the_caller_configures_or_targets_a_wildcard_host_or_private_ip_host();
            self.dsl.when_the_adapter_calls_that_target_host().await;
            self.dsl
                .then_the_runtime_blocks_the_call_and_emits_a_permission_denial_error();
        }

        #[scenario]
        #[valtron::test]
        pub async fn native_host_rejects_resolved_private_loopback_link_local_or_metadata_addresses(
            &mut self,
        ) {
            self.dsl
                .given_a_declared_host_name_resolves_at_connect_time_via_dns();
            self.dsl
                .when_resolution_yields_a_private_loopback_link_local_or_cloud_metadata_ip_without_loopback_opt_in()
                .await;
            self.dsl
                .then_the_native_host_blocks_the_connection_and_emits_a_permission_denial_error();
        }

        #[scenario]
        #[valtron::test]
        pub async fn redirect_to_undeclared_or_private_host_fails_with_permission_denial(
            &mut self,
        ) {
            self.dsl
                .given_the_declared_https_host_responds_with_a_redirect_to_an_undeclared_or_private_host();
            self.dsl
                .when_the_runtime_checks_the_redirect_hop_against_the_active_permission_profile()
                .await;
            self.dsl
                .then_the_runtime_blocks_the_redirect_and_emits_a_permission_denial_error();
        }

        #[scenario]
        #[valtron::test]
        pub async fn cross_origin_redirect_between_declared_https_hosts_strips_sensitive_headers(
            &mut self,
        ) {
            self.dsl
                .given_a_provider_profile_declares_two_distinct_https_origins();
            self.dsl
                .when_the_first_declared_host_redirects_to_the_second_declared_host()
                .await;
            self.dsl
                .then_the_runtime_strips_sensitive_headers_before_sending_the_redirected_request();
        }

        #[scenario]
        #[valtron::test]
        pub async fn exceeding_maximum_redirect_hops_fails_with_network_transport_error(&mut self) {
            self.dsl
                .given_a_declared_https_host_chains_redirects_past_the_configured_hop_limit();
            self.dsl
                .when_the_runtime_tracks_the_redirect_hop_count()
                .await;
            self.dsl
                .then_the_runtime_aborts_the_chain_and_emits_a_network_transport_error();
        }

        #[scenario]
        #[valtron::test]
        pub async fn undeclared_environment_variable_fails_with_permission_denial(&mut self) {
            self.dsl
                .given_the_caller_starts_an_execution_with_an_allowed_explicit_authentication_mode(
                );
            self.dsl
                .when_the_adapter_reads_an_undeclared_environment_variable()
                .await;
            self.dsl
                .then_the_runtime_blocks_the_read_and_emits_a_permission_denial_error();
        }

        #[scenario]
        #[valtron::test]
        pub async fn filesystem_operations_fail_with_permission_denial(&mut self) {
            self.dsl
                .given_the_caller_starts_an_execution_with_an_allowed_explicit_authentication_mode(
                );
            self.dsl
                .when_the_adapter_attempts_a_filesystem_read_write_delete_or_metadata_lookup()
                .await;
            self.dsl
                .then_the_runtime_blocks_the_operation_and_emits_a_permission_denial_error();
        }

        #[scenario]
        #[valtron::test]
        pub async fn forbidden_process_native_and_socket_capabilities_fail_with_permission_denial(
            &mut self,
        ) {
            self.dsl
                .given_the_caller_starts_an_execution_with_an_allowed_explicit_authentication_mode(
                );
            self.dsl
                .when_the_adapter_invokes_a_subprocess_socket_ffi_system_query_or_process_exit()
                .await;
            self.dsl
                .then_the_runtime_blocks_the_capability_and_emits_a_permission_denial_error();
        }

        #[scenario]
        #[valtron::test]
        pub async fn forbidden_storage_shared_memory_worker_and_dynamic_code_capabilities_fail_with_permission_denial(
            &mut self,
        ) {
            self.dsl
                .given_the_caller_starts_an_execution_with_an_allowed_explicit_authentication_mode(
                );
            self.dsl
                .when_the_adapter_uses_persistent_storage_shared_memory_web_workers_dynamic_code_evaluation_or_remote_imports()
                .await;
            self.dsl
                .then_the_runtime_blocks_the_capability_and_emits_a_permission_denial_error();
        }

        #[scenario]
        #[valtron::test]
        pub async fn one_provider_cannot_access_another_provider_host_or_environment_binding(
            &mut self,
        ) {
            self.dsl
                .given_a_second_provider_owns_its_own_distinct_host_and_explicit_environment_binding();
            self.dsl
                .and_the_caller_starts_an_execution_for_the_first_configured_provider();
            self.dsl
                .when_the_first_adapter_targets_the_second_provider_host_or_environment_binding()
                .await;
            self.dsl
                .then_the_runtime_blocks_the_access_and_emits_a_permission_denial_error();
        }

        #[scenario]
        #[valtron::test]
        pub async fn updating_a_permission_profile_does_not_alter_active_executions(&mut self) {
            self.dsl
                .given_an_active_execution_runs_with_a_snapshotted_permission_profile()
                .await;
            self.dsl
                .when_the_provider_configuration_changes_its_allowed_hosts_after_execution_starts()
                .await;
            self.dsl
                .then_the_active_execution_keeps_its_original_snapshotted_permission_profile();
        }

        // -------------------------------------------------------------------------
        // Rule 4: Execution isolation & unforgeable stream handles
        // -------------------------------------------------------------------------

        #[scenario]
        #[valtron::test]
        pub async fn concurrent_and_sequential_executions_share_zero_mutable_state_or_timers(
            &mut self,
        ) {
            self.dsl
                .given_two_executions_run_concurrently_or_sequentially_on_the_same_provider();
            self.dsl
                .when_the_first_execution_sets_global_adapter_state_timers_and_credentials()
                .await;
            self.dsl
                .then_the_second_execution_sees_zero_global_state_timers_or_credentials_from_the_first();
        }

        #[scenario]
        #[valtron::test]
        pub async fn execution_cannot_forge_or_hijack_another_execution_stream_handle(&mut self) {
            self.dsl
                .given_two_executions_run_concurrently_with_separate_stream_handles();
            self.dsl
                .when_one_adapter_tries_to_emit_onto_or_forge_another_execution_stream_handle()
                .await;
            self.dsl
                .then_the_runtime_rejects_the_emission_and_protects_the_target_stream();
        }

        // -------------------------------------------------------------------------
        // Rule 5: Ordered streaming & backpressure
        // -------------------------------------------------------------------------

        #[scenario]
        #[valtron::test]
        pub async fn caller_receives_text_chunks_and_tool_calls_before_completion_arrives(
            &mut self,
        ) {
            self.dsl
                .given_the_caller_starts_an_execution_with_an_allowed_explicit_authentication_mode(
                );
            self.dsl
                .when_the_adapter_emits_a_text_chunk_and_a_tool_call_before_completion()
                .await;
            self.dsl
                .then_the_caller_receives_both_events_before_completion_arrives();
        }

        #[scenario]
        #[valtron::test]
        pub async fn stream_assigns_contiguous_zero_based_sequence_numbers_across_event_types(
            &mut self,
        ) {
            self.dsl
                .given_the_caller_starts_an_execution_with_an_allowed_explicit_authentication_mode(
                );
            self.dsl
                .when_the_adapter_emits_text_tool_call_usage_update_and_completion_events()
                .await;
            self.dsl
                .then_the_caller_receives_contiguous_sequence_numbers_starting_at_zero_with_zero_gaps();
        }

        #[scenario]
        #[valtron::test]
        pub async fn full_bounded_queue_suspends_emission_and_pauses_idle_chunk_timer_while_deadline_runs(
            &mut self,
        ) {
            self.dsl
                .given_an_execution_runs_with_a_full_bounded_queue_while_the_consumer_pauses_reading();
            self.dsl
                .when_the_adapter_attempts_another_emission_during_backpressure()
                .await;
            self.dsl
                .then_the_runtime_suspends_emission_and_pauses_the_idle_chunk_timer_while_total_deadline_runs();
        }

        // -------------------------------------------------------------------------
        // Rule 6: Terminal state monotonicity
        // -------------------------------------------------------------------------

        #[scenario]
        #[valtron::test]
        pub async fn pending_execution_transitions_directly_to_completed_on_immediate_completion_event(
            &mut self,
        ) {
            self.dsl
                .given_an_execution_is_in_the_pending_state_with_zero_prior_chunks();
            self.dsl
                .when_the_adapter_emits_a_valid_completion_event()
                .await;
            self.dsl
                .then_the_runtime_transitions_directly_to_completed_and_delivers_the_completion_event();
        }

        #[scenario]
        #[valtron::test]
        pub async fn completed_execution_reports_end_of_stream_and_delivers_zero_further_events(
            &mut self,
        ) {
            self.dsl
                .given_an_execution_reaches_the_completed_state_and_drains_all_events()
                .await;
            self.dsl.when_the_caller_reads_from_the_stream_again().await;
            self.dsl
                .then_the_stream_reports_end_of_stream_and_delivers_zero_events();
        }

        #[scenario]
        #[valtron::test]
        pub async fn failed_cancelled_and_timed_out_executions_deliver_zero_events_on_subsequent_reads(
            &mut self,
        ) {
            self.dsl
                .given_an_execution_reaches_the_failed_cancelled_or_timed_out_state_after_terminal_delivery()
                .await;
            self.dsl.when_the_caller_reads_from_the_stream_again().await;
            self.dsl
                .then_the_stream_delivers_zero_events_after_that_terminal_outcome();
        }

        #[scenario]
        #[valtron::test]
        pub async fn post_terminal_emissions_and_rejections_drop_without_mutating_terminal_state(
            &mut self,
        ) {
            self.dsl
                .given_an_execution_already_holds_a_completed_failed_cancelled_or_timed_out_state()
                .await;
            self.dsl
                .when_the_adapter_emits_an_event_or_throws_a_late_rejection()
                .await;
            self.dsl
                .then_the_runtime_drops_it_after_teardown_and_preserves_the_terminal_state();
        }

        // -------------------------------------------------------------------------
        // Rule 7: First-terminal-state arbitration, drain vs drop, resource release
        // -------------------------------------------------------------------------

        #[scenario]
        #[valtron::test]
        pub async fn completion_and_failure_stop_new_emissions_while_draining_already_queued_prior_events_via_reserved_terminal_slot(
            &mut self,
        ) {
            self.dsl
                .given_an_active_execution_has_unread_queued_events_in_a_full_bounded_queue();
            self.dsl
                .when_the_adapter_finishes_with_completion_or_fails_with_an_error()
                .await;
            self.dsl
                .then_the_runtime_blocks_new_emissions_drains_queued_events_in_order_and_delivers_the_terminal_item();
        }

        #[scenario]
        #[valtron::test]
        pub async fn native_host_preempts_synchronous_work_and_async_tasks_on_cancel_and_drops_buffers(
            &mut self,
        ) {
            self.dsl
                .given_an_execution_runs_in_pending_or_streaming_state_on_a_native_host_with_unread_buffered_events();
            self.dsl
                .when_the_caller_cancels_that_execution_during_a_cpu_loop_or_async_task()
                .await;
            self.dsl
                .then_the_runtime_preempts_execution_drops_unread_buffered_events_and_emits_a_cancellation_error();
            self.dsl
                .and_the_runtime_leaves_zero_active_executions_clears_timers_aborts_network_handles_and_closes_the_stream();
        }

        #[scenario]
        #[valtron::test]
        pub async fn native_host_preempts_synchronous_work_and_async_tasks_on_timeout_and_drops_buffers(
            &mut self,
        ) {
            self.dsl
                .given_an_execution_runs_on_a_native_host_with_unread_buffered_events();
            self.dsl
                .when_the_total_execution_deadline_or_idle_chunk_timeout_expires_during_a_cpu_loop_or_async_task()
                .await;
            self.dsl
                .then_the_runtime_preempts_execution_drops_unread_buffered_events_and_emits_a_timeout_error();
            self.dsl
                .and_the_runtime_leaves_zero_active_executions_clears_timers_aborts_network_handles_and_closes_the_stream();
        }

        #[scenario]
        #[valtron::test]
        pub async fn edge_worker_cancels_or_times_out_asynchronous_work_cooperatively_via_host_abort_signals(
            &mut self,
        ) {
            self.dsl
                .given_an_active_execution_waits_on_asynchronous_work_inside_an_edge_worker();
            self.dsl
                .when_the_caller_cancels_the_execution_or_an_asynchronous_timeout_expires()
                .await;
            self.dsl
                .then_the_runtime_fires_the_abort_signal_drops_buffered_events_emits_the_terminal_error_and_releases_resources();
        }

        #[scenario]
        #[valtron::test]
        pub async fn dropping_the_stream_consumer_triggers_cancellation_and_releases_resources(
            &mut self,
        ) {
            self.dsl
                .given_an_active_execution_streams_events_to_a_consumer()
                .await;
            self.dsl
                .when_the_consumer_drops_or_closes_the_stream_before_completion()
                .await;
            self.dsl
                .then_the_runtime_cancels_the_execution_and_releases_all_timers_network_handles_and_runtime_resources();
        }

        #[scenario]
        #[valtron::test]
        pub async fn simultaneous_completion_and_cancellation_settle_atomically_with_one_winner(
            &mut self,
        ) {
            self.dsl
                .given_an_active_execution_finishes_while_the_caller_sends_a_cancellation();
            self.dsl.when_both_terminal_transitions_race().await;
            self.dsl
                .then_the_runtime_commits_exactly_one_terminal_state_and_releases_all_runtime_resources();
        }

        #[scenario]
        #[valtron::test]
        pub async fn completion_and_failure_release_all_execution_resources_after_drain(&mut self) {
            self.dsl
                .given_an_execution_reaches_the_completed_or_failed_state_and_drains_queued_events()
                .await;
            self.dsl.when_teardown_finishes().await;
            self.dsl
                .then_the_runtime_leaves_zero_active_executions_clears_timers_stops_background_tasks_aborts_network_handles_and_closes_the_stream();
        }

        // -------------------------------------------------------------------------
        // Rule 8: Cancel idempotence
        // -------------------------------------------------------------------------

        #[scenario]
        #[valtron::test]
        pub async fn cancelling_a_cancelled_execution_changes_nothing(&mut self) {
            self.dsl
                .given_the_runtime_holds_an_execution_in_the_cancelled_state()
                .await;
            self.dsl
                .when_the_caller_cancels_that_execution_again()
                .await;
            self.dsl
                .then_the_runtime_keeps_the_cancelled_state_and_emits_zero_new_events();
        }

        #[scenario]
        #[valtron::test]
        pub async fn cancelling_a_completed_failed_or_timed_out_execution_changes_nothing(
            &mut self,
        ) {
            self.dsl
                .given_the_runtime_holds_an_execution_in_the_completed_failed_or_timed_out_state()
                .await;
            self.dsl.when_the_caller_cancels_that_execution().await;
            self.dsl
                .then_the_runtime_preserves_the_original_terminal_state_and_emits_zero_new_events();
        }

        // -------------------------------------------------------------------------
        // Rule 9: Structured error mapping
        // -------------------------------------------------------------------------

        #[scenario]
        #[valtron::test]
        pub async fn provider_authentication_failure_maps_to_an_authentication_error(&mut self) {
            self.dsl
                .given_the_caller_starts_an_execution_with_an_allowed_explicit_authentication_mode(
                );
            self.dsl.when_the_provider_rejects_the_credential().await;
            self.dsl
                .then_the_runtime_emits_an_authentication_error_without_consuming_a_sequence_number(
                );
        }

        #[scenario]
        #[valtron::test]
        pub async fn rate_limit_with_valid_delay_maps_to_a_rate_limit_error_in_whole_milliseconds(
            &mut self,
        ) {
            self.dsl
                .given_the_caller_starts_an_execution_with_an_allowed_explicit_authentication_mode(
                );
            self.dsl
                .when_the_provider_returns_a_rate_limit_with_a_positive_retry_delay()
                .await;
            self.dsl
                .then_the_runtime_emits_a_rate_limit_error_carrying_that_delay_in_whole_milliseconds();
        }

        #[scenario]
        #[valtron::test]
        pub async fn rate_limit_with_absent_or_malformed_delay_omits_the_retry_delay(&mut self) {
            self.dsl
                .given_the_caller_starts_an_execution_with_an_allowed_explicit_authentication_mode(
                );
            self.dsl
                .when_the_provider_returns_a_rate_limit_with_no_delay_or_a_negative_or_malformed_delay()
                .await;
            self.dsl
                .then_the_runtime_emits_a_rate_limit_error_without_a_retry_delay();
        }

        #[scenario]
        #[valtron::test]
        pub async fn network_transport_and_upstream_provider_faults_map_to_their_structured_categories(
            &mut self,
        ) {
            self.dsl
                .given_the_caller_starts_an_execution_with_an_allowed_explicit_authentication_mode(
                );
            self.dsl
                .when_a_network_transport_failure_or_upstream_provider_failure_occurs()
                .await;
            self.dsl
                .then_the_runtime_emits_a_network_transport_error_or_upstream_provider_error_accordingly();
        }

        #[scenario]
        #[valtron::test]
        pub async fn adapter_protocol_violations_and_unhandled_rejections_map_to_adapter_runtime_error(
            &mut self,
        ) {
            self.dsl
                .given_the_caller_starts_an_execution_with_an_allowed_explicit_authentication_mode(
                );
            self.dsl
                .when_the_adapter_exits_without_completion_emits_a_malformed_or_oversized_event_or_leaves_an_unhandled_rejection()
                .await;
            self.dsl
                .then_the_runtime_transitions_to_failed_and_emits_an_adapter_runtime_error();
        }

        #[scenario]
        #[valtron::test]
        pub async fn runtime_resource_exhaustion_maps_to_a_resource_limit_error(&mut self) {
            self.dsl
                .given_the_caller_starts_an_execution_with_an_allowed_explicit_authentication_mode(
                );
            self.dsl
                .when_the_execution_exceeds_runtime_memory_diagnostic_log_cap_or_execution_resource_limits()
                .await;
            self.dsl
                .then_the_runtime_transitions_to_failed_and_emits_a_resource_limit_error();
        }

        #[scenario]
        #[valtron::test]
        pub async fn mid_stream_failure_preserves_prior_ordered_events_before_the_terminal_error(
            &mut self,
        ) {
            self.dsl
                .given_an_active_execution_delivers_two_ordered_text_chunks_with_sequences_zero_and_one();
            self.dsl
                .when_an_adapter_runtime_error_occurs_before_completion()
                .await;
            self.dsl
                .then_the_caller_receives_sequences_zero_and_one_before_receiving_the_adapter_runtime_error();
        }

        // -------------------------------------------------------------------------
        // Rule 10: Secret redaction
        // -------------------------------------------------------------------------

        #[scenario]
        #[valtron::test]
        pub async fn structured_errors_redact_raw_encoded_and_escaped_secrets_plus_sensitive_headers_and_query_parameters(
            &mut self,
        ) {
            self.dsl
                .given_an_execution_uses_explicit_credentials_explicit_environment_secrets_sensitive_headers_and_sensitive_query_parameters();
            self.dsl
                .when_any_structured_error_occurs_with_raw_encoded_escaped_or_named_sensitive_header_or_parameter_values()
                .await;
            self.dsl
                .then_the_emitted_structured_error_text_redacts_every_secret_and_sensitive_header_or_query_value();
        }

        #[scenario]
        #[valtron::test]
        pub async fn captured_diagnostic_logs_redact_secrets_sensitive_headers_and_sensitive_query_parameters(
            &mut self,
        ) {
            self.dsl
                .given_an_active_execution_logs_secret_credentials_sensitive_headers_or_sensitive_query_parameters();
            self.dsl
                .when_the_runtime_captures_diagnostic_log_output_within_the_byte_cap()
                .await;
            self.dsl
                .then_the_diagnostic_log_redacts_every_configured_secret_sensitive_header_and_sensitive_query_parameter();
        }

        #[scenario]
        #[valtron::test]
        pub async fn stream_event_payloads_and_metadata_redact_secrets_while_preserving_short_unrelated_text(
            &mut self,
        ) {
            self.dsl
                .given_an_execution_uses_a_secret_credential_and_a_configured_minimum_secret_length_threshold();
            self.dsl
                .when_the_adapter_emits_a_stream_event_containing_the_secret_and_short_unrelated_text_below_that_threshold()
                .await;
            self.dsl
                .then_the_delivered_event_payload_and_metadata_redact_the_secret_and_leave_the_short_text_intact();
        }

        // -------------------------------------------------------------------------
        // Rule 11: Native host and edge worker parity
        // -------------------------------------------------------------------------

        #[scenario]
        #[valtron::test]
        pub async fn native_host_and_edge_worker_emit_identical_ordered_stream_events(&mut self) {
            self.dsl
                .given_the_same_adapter_runs_in_a_native_host_environment_and_an_edge_worker_environment();
            self.dsl
                .when_both_environments_execute_the_same_valid_request()
                .await;
            self.dsl
                .then_both_environments_deliver_identical_zero_based_stream_event_sequences();
        }

        #[scenario]
        #[valtron::test]
        pub async fn native_host_and_edge_worker_map_unsupported_capabilities_to_permission_denial(
            &mut self,
        ) {
            self.dsl
                .given_the_same_adapter_runs_in_a_native_host_environment_and_an_edge_worker_environment();
            self.dsl
                .when_the_adapter_attempts_a_filesystem_read_subprocess_launch_persistent_storage_or_undeclared_network_call()
                .await;
            self.dsl
                .then_both_environments_block_the_operation_and_emit_a_permission_denial_error();
        }

        #[scenario]
        #[valtron::test]
        pub async fn native_host_and_edge_worker_map_identical_error_categories_without_secrets(
            &mut self,
        ) {
            self.dsl
                .given_the_same_adapter_runs_in_a_native_host_environment_and_an_edge_worker_environment();
            self.dsl
                .when_both_environments_hit_the_same_failure_condition()
                .await;
            self.dsl
                .then_both_environments_emit_identical_structured_error_categories_with_zero_secret_values();
        }

        #[scenario]
        #[valtron::test]
        pub async fn edge_platform_cpu_limits_terminate_synchronous_infinite_loops_as_the_sole_platform_boundary(
            &mut self,
        ) {
            self.dsl
                .given_a_synchronous_cpu_infinite_loop_runs_inside_an_edge_worker_environment();
            self.dsl
                .when_the_edge_platform_cpu_execution_limit_expires()
                .await;
            self.dsl
                .then_the_edge_platform_terminates_the_isolate_rather_than_the_runtime_preempting_synchronously();
        }
    }

    #[allow(clippy::single_component_path_imports)]
    pub(crate) use runtime_cases;
}

#[cfg(all(feature = "native-deno", not(target_arch = "wasm32")))]
pub(crate) mod native_host_driver {
    use ewe_specs::AsyncFixture;

    use crate::infra::helpers::harness::{HostBackendMode, HostHarness};
    use crate::protocol::{
        BackpressureObservation, CpuBoundaryObservation, ErrorMappingObservation,
        IsolationObservation, ParityObservation, PreemptionTeardownObservation, RaceObservation,
        RedactionObservation, RedirectHeaderObservation, ReservedSlotDrainObservation,
        RuntimeProtocol, SandboxOperationObservation, SetupObservation, SnapshotUpdateObservation,
        StartExecutionObservation, StreamForgeObservation, StreamOrderObservation,
        TerminalStateObservation, TwoProvidersSpec,
    };

    /// Concrete native host driver wired to `NativeDenoBackend` via `JsProviderRuntime`.
    pub struct NativeHostDriver {
        harness: HostHarness,
    }

    impl NativeHostDriver {
        /// Creates a fresh native host driver with its own isolated runtime and stubs.
        #[must_use]
        pub fn new() -> Self {
            Self {
                harness: HostHarness::new(HostBackendMode::NativeDeno),
            }
        }
    }

    impl Default for NativeHostDriver {
        fn default() -> Self {
            Self::new()
        }
    }

    /// Async `ewe_specs` fixture owning one `NativeHostDriver` per scenario.
    pub struct NativeHostFixture {
        driver: NativeHostDriver,
    }

    impl AsyncFixture for NativeHostFixture {
        type ProtocolDriver = NativeHostDriver;

        fn setup() -> impl std::future::Future<Output = Self> {
            std::future::ready(Self {
                driver: NativeHostDriver::new(),
            })
        }

        fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
            &mut self.driver
        }

        fn shutdown(self) -> impl std::future::Future<Output = ()> {
            std::future::ready(())
        }
    }

    impl RuntimeProtocol for NativeHostDriver {
        fn prepare_valid_provider(
            &mut self,
            provider_id: &str,
            allowed_host: &str,
            env_key: &str,
            env_value: &str,
        ) -> SetupObservation {
            self.harness
                .prepare_valid_provider(provider_id, allowed_host, env_key, env_value)
        }

        fn stage_valid_auth_modes(
            &mut self,
            api_key: &str,
            bearer_token: &str,
            cloud_secret: &str,
        ) -> SetupObservation {
            self.harness
                .stage_valid_auth_modes(api_key, bearer_token, cloud_secret)
        }

        fn stage_unknown_provider(&mut self, provider_id: &str) -> SetupObservation {
            self.harness.stage_unknown_provider(provider_id)
        }

        fn stage_invalid_total_deadlines(&mut self, provider_id: &str) -> SetupObservation {
            self.harness.stage_invalid_total_deadlines(provider_id)
        }

        fn stage_invalid_idle_timeouts(&mut self, provider_id: &str) -> SetupObservation {
            self.harness.stage_invalid_idle_timeouts(provider_id)
        }

        fn stage_invalid_queue_and_payload(&mut self, provider_id: &str) -> SetupObservation {
            self.harness.stage_invalid_queue_and_payload(provider_id)
        }

        fn stage_missing_auth_mode(&mut self, provider_id: &str) -> SetupObservation {
            self.harness.stage_missing_auth_mode(provider_id)
        }

        fn stage_disallowed_and_malformed_auth(&mut self, provider_id: &str) -> SetupObservation {
            self.harness
                .stage_disallowed_and_malformed_auth(provider_id)
        }

        fn stage_local_cli_store(&mut self, tag: &str, secret: &str) -> SetupObservation {
            self.harness.stage_local_cli_store(tag, secret)
        }

        async fn execute_prepared_start(&mut self) -> StartExecutionObservation {
            self.harness.execute_prepared_start().await
        }

        fn stage_ambient_env_scenario(
            &mut self,
            provider_id: &str,
            explicit_key: &str,
            explicit_value: &str,
        ) -> SetupObservation {
            self.harness
                .stage_ambient_env_scenario(provider_id, explicit_key, explicit_value)
        }

        async fn attempt_ambient_env_read(&mut self) -> SandboxOperationObservation {
            self.harness.attempt_ambient_env_read().await
        }

        fn stage_active_sandbox_provider(
            &mut self,
            provider_id: &str,
            allowed_host: &str,
            env_key: &str,
            env_value: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness.stage_active_sandbox_provider(
                provider_id,
                allowed_host,
                env_key,
                env_value,
                api_key,
            )
        }

        async fn attempt_local_credential_store_reads(&mut self) -> SandboxOperationObservation {
            self.harness.attempt_local_credential_store_reads().await
        }

        async fn execute_declared_env_and_https_fetch(&mut self) -> SandboxOperationObservation {
            self.harness.execute_declared_env_and_https_fetch().await
        }

        async fn execute_undeclared_host_call(
            &mut self,
            undeclared_host: &str,
        ) -> SandboxOperationObservation {
            self.harness
                .execute_undeclared_host_call(undeclared_host)
                .await
        }

        fn stage_no_loopback_provider(
            &mut self,
            provider_id: &str,
            allowed_host: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness
                .stage_no_loopback_provider(provider_id, allowed_host, api_key)
        }

        async fn execute_plain_http_calls(&mut self) -> SandboxOperationObservation {
            self.harness.execute_plain_http_calls().await
        }

        fn stage_idn_provider(
            &mut self,
            provider_id: &str,
            idn_host: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness
                .stage_idn_provider(provider_id, idn_host, api_key)
        }

        async fn execute_idn_userinfo_and_port_checks(&mut self) -> SandboxOperationObservation {
            self.harness.execute_idn_userinfo_and_port_checks().await
        }

        fn stage_wildcard_and_private_ip_targets(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness
                .stage_wildcard_and_private_ip_targets(provider_id, api_key)
        }

        async fn execute_wildcard_and_private_ip_calls(&mut self) -> SandboxOperationObservation {
            self.harness.execute_wildcard_and_private_ip_calls().await
        }

        fn stage_dns_rebind_provider(
            &mut self,
            provider_id: &str,
            host: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness
                .stage_dns_rebind_provider(provider_id, host, api_key)
        }

        async fn execute_dns_rebind_checks(&mut self) -> SandboxOperationObservation {
            self.harness.execute_dns_rebind_checks().await
        }

        fn stage_blocked_redirect_provider(
            &mut self,
            provider_id: &str,
            host: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness
                .stage_blocked_redirect_provider(provider_id, host, api_key)
        }

        async fn execute_blocked_redirect_checks(&mut self) -> SandboxOperationObservation {
            self.harness.execute_blocked_redirect_checks().await
        }

        fn stage_cross_origin_redirect_provider(
            &mut self,
            provider_id: &str,
            origin_a: &str,
            origin_b: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness.stage_cross_origin_redirect_provider(
                provider_id,
                origin_a,
                origin_b,
                api_key,
            )
        }

        async fn execute_cross_origin_redirect(
            &mut self,
            secret_token: &str,
        ) -> RedirectHeaderObservation {
            self.harness
                .execute_cross_origin_redirect(secret_token)
                .await
        }

        fn stage_redirect_hop_limit_provider(
            &mut self,
            provider_id: &str,
            host: &str,
            max_hops: usize,
            api_key: &str,
        ) -> SetupObservation {
            self.harness
                .stage_redirect_hop_limit_provider(provider_id, host, max_hops, api_key)
        }

        async fn execute_excessive_redirect_chain(&mut self) -> SandboxOperationObservation {
            self.harness.execute_excessive_redirect_chain().await
        }

        async fn attempt_undeclared_env_read(
            &mut self,
            undeclared_key: &str,
        ) -> SandboxOperationObservation {
            self.harness
                .attempt_undeclared_env_read(undeclared_key)
                .await
        }

        async fn attempt_filesystem_operations(&mut self) -> SandboxOperationObservation {
            self.harness.attempt_filesystem_operations().await
        }

        async fn attempt_forbidden_process_native_socket(&mut self) -> SandboxOperationObservation {
            self.harness.attempt_forbidden_process_native_socket().await
        }

        async fn attempt_forbidden_storage_memory_worker_eval(
            &mut self,
        ) -> SandboxOperationObservation {
            self.harness
                .attempt_forbidden_storage_memory_worker_eval()
                .await
        }

        fn stage_two_isolated_providers(
            &mut self,
            spec: &TwoProvidersSpec<'_>,
        ) -> SetupObservation {
            self.harness.stage_two_isolated_providers(spec)
        }

        async fn attempt_cross_provider_access(&mut self) -> SandboxOperationObservation {
            self.harness.attempt_cross_provider_access().await
        }

        async fn stage_active_execution_for_snapshot_update(
            &mut self,
            provider_id: &str,
            initial_host: &str,
            updated_host: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness
                .stage_active_execution_for_snapshot_update(
                    provider_id,
                    initial_host,
                    updated_host,
                    api_key,
                )
                .await
        }

        async fn update_provider_hosts_during_active_run(&mut self) -> SnapshotUpdateObservation {
            self.harness.update_provider_hosts_during_active_run().await
        }

        fn stage_isolation_provider(&mut self, provider_id: &str) -> SetupObservation {
            self.harness.stage_isolation_provider(provider_id)
        }

        async fn execute_isolated_runs(
            &mut self,
            first_secret: &str,
            second_secret: &str,
        ) -> IsolationObservation {
            self.harness
                .execute_isolated_runs(first_secret, second_secret)
                .await
        }

        fn stage_concurrent_stream_handles(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness
                .stage_concurrent_stream_handles(provider_id, api_key)
        }

        async fn attempt_forged_stream_emit(&mut self) -> StreamForgeObservation {
            self.harness.attempt_forged_stream_emit().await
        }

        async fn execute_text_and_tool_stream(&mut self) -> StreamOrderObservation {
            self.harness.execute_text_and_tool_stream().await
        }

        async fn execute_all_event_types_stream(&mut self) -> StreamOrderObservation {
            self.harness.execute_all_event_types_stream().await
        }

        fn stage_backpressure_execution(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness
                .stage_backpressure_execution(provider_id, api_key)
        }

        async fn trigger_full_queue_backpressure(&mut self) -> BackpressureObservation {
            self.harness.trigger_full_queue_backpressure().await
        }

        fn stage_pending_execution(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness.stage_pending_execution(provider_id, api_key)
        }

        async fn execute_immediate_completion(&mut self) -> StreamOrderObservation {
            self.harness.execute_immediate_completion().await
        }

        async fn stage_drained_completed_execution(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness
                .stage_drained_completed_execution(provider_id, api_key)
                .await
        }

        async fn stage_drained_terminal_error_executions(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness
                .stage_drained_terminal_error_executions(provider_id, api_key)
                .await
        }

        async fn poll_staged_terminal_streams_again(&mut self) -> TerminalStateObservation {
            self.harness.poll_staged_terminal_streams_again().await
        }

        async fn stage_all_terminal_states(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness
                .stage_all_terminal_states(provider_id, api_key)
                .await
        }

        async fn attempt_post_terminal_emissions_and_rejections(
            &mut self,
        ) -> TerminalStateObservation {
            self.harness
                .attempt_post_terminal_emissions_and_rejections()
                .await
        }

        fn stage_full_queue_for_terminal_drain(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness
                .stage_full_queue_for_terminal_drain(provider_id, api_key)
        }

        async fn terminate_full_queue_runs(&mut self) -> ReservedSlotDrainObservation {
            self.harness.terminate_full_queue_runs().await
        }

        fn stage_buffered_work_for_cancel(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness
                .stage_buffered_work_for_cancel(provider_id, api_key)
        }

        async fn cancel_during_cpu_and_async_work(&mut self) -> PreemptionTeardownObservation {
            self.harness.cancel_during_cpu_and_async_work().await
        }

        fn stage_buffered_work_for_timeout(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness
                .stage_buffered_work_for_timeout(provider_id, api_key)
        }

        async fn timeout_during_cpu_and_async_work(&mut self) -> PreemptionTeardownObservation {
            self.harness.timeout_during_cpu_and_async_work().await
        }

        fn stage_async_abort_execution(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness
                .stage_async_abort_execution(provider_id, api_key)
        }

        async fn abort_async_work_on_cancel_and_timeout(
            &mut self,
        ) -> PreemptionTeardownObservation {
            self.harness.abort_async_work_on_cancel_and_timeout().await
        }

        async fn stage_streaming_execution_for_drop(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness
                .stage_streaming_execution_for_drop(provider_id, api_key)
                .await
        }

        async fn drop_stream_consumer_before_completion(
            &mut self,
        ) -> PreemptionTeardownObservation {
            self.harness.drop_stream_consumer_before_completion().await
        }

        fn stage_completion_cancel_race(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness
                .stage_completion_cancel_race(provider_id, api_key)
        }

        async fn race_completion_and_cancellation(&mut self) -> RaceObservation {
            self.harness.race_completion_and_cancellation().await
        }

        async fn stage_completed_and_failed_for_teardown(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness
                .stage_completed_and_failed_for_teardown(provider_id, api_key)
                .await
        }

        async fn finalize_completed_and_failed_teardown(
            &mut self,
        ) -> PreemptionTeardownObservation {
            self.harness.finalize_completed_and_failed_teardown().await
        }

        async fn stage_cancelled_execution(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness
                .stage_cancelled_execution(provider_id, api_key)
                .await
        }

        async fn cancel_staged_cancelled_execution(&mut self) -> TerminalStateObservation {
            self.harness.cancel_staged_cancelled_execution().await
        }

        async fn stage_non_cancelled_terminal_states(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness
                .stage_non_cancelled_terminal_states(provider_id, api_key)
                .await
        }

        async fn cancel_staged_terminal_executions(&mut self) -> TerminalStateObservation {
            self.harness.cancel_staged_terminal_executions().await
        }

        async fn trigger_provider_auth_rejection(&mut self) -> ErrorMappingObservation {
            self.harness.trigger_provider_auth_rejection().await
        }

        async fn trigger_rate_limit_with_valid_delay(
            &mut self,
            delay_ms: u64,
        ) -> ErrorMappingObservation {
            self.harness
                .trigger_rate_limit_with_valid_delay(delay_ms)
                .await
        }

        async fn trigger_rate_limit_with_invalid_delays(&mut self) -> ErrorMappingObservation {
            self.harness.trigger_rate_limit_with_invalid_delays().await
        }

        async fn trigger_transport_and_upstream_faults(&mut self) -> ErrorMappingObservation {
            self.harness.trigger_transport_and_upstream_faults().await
        }

        async fn trigger_adapter_protocol_violations(&mut self) -> ErrorMappingObservation {
            self.harness.trigger_adapter_protocol_violations().await
        }

        async fn trigger_resource_exhaustion(&mut self) -> ErrorMappingObservation {
            self.harness.trigger_resource_exhaustion().await
        }

        fn stage_mid_stream_failure_execution(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness
                .stage_mid_stream_failure_execution(provider_id, api_key)
        }

        async fn trigger_mid_stream_adapter_error(&mut self) -> ErrorMappingObservation {
            self.harness.trigger_mid_stream_adapter_error().await
        }

        fn stage_secret_error_context(
            &mut self,
            provider_id: &str,
            secret: &str,
            env_secret: &str,
            header_secret: &str,
            query_secret: &str,
        ) -> SetupObservation {
            self.harness.stage_secret_error_context(
                provider_id,
                secret,
                env_secret,
                header_secret,
                query_secret,
            )
        }

        async fn trigger_secret_bearing_error(&mut self) -> RedactionObservation {
            self.harness.trigger_secret_bearing_error().await
        }

        fn stage_secret_diagnostic_log_context(
            &mut self,
            provider_id: &str,
            secret: &str,
            header_secret: &str,
            query_secret: &str,
        ) -> SetupObservation {
            self.harness.stage_secret_diagnostic_log_context(
                provider_id,
                secret,
                header_secret,
                query_secret,
            )
        }

        async fn capture_diagnostic_log_output(&mut self) -> RedactionObservation {
            self.harness.capture_diagnostic_log_output().await
        }

        fn stage_stream_redaction_context(
            &mut self,
            provider_id: &str,
            secret: &str,
            short_text: &str,
            min_len: usize,
        ) -> SetupObservation {
            self.harness
                .stage_stream_redaction_context(provider_id, secret, short_text, min_len)
        }

        async fn emit_secret_and_short_text_event(&mut self) -> RedactionObservation {
            self.harness.emit_secret_and_short_text_event().await
        }

        fn stage_parity_environments(
            &mut self,
            provider_id: &str,
            host: &str,
            secret: &str,
        ) -> SetupObservation {
            self.harness
                .stage_parity_environments(provider_id, host, secret)
        }

        async fn execute_parity_valid_request(&mut self) -> ParityObservation {
            self.harness.execute_parity_valid_request().await
        }

        async fn execute_parity_forbidden_capabilities(&mut self) -> ParityObservation {
            self.harness.execute_parity_forbidden_capabilities().await
        }

        async fn execute_parity_failure_conditions(&mut self) -> ParityObservation {
            self.harness.execute_parity_failure_conditions().await
        }

        fn stage_edge_cpu_loop_boundary(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness
                .stage_edge_cpu_loop_boundary(provider_id, api_key)
        }

        async fn expire_edge_cpu_execution_limit(&mut self) -> CpuBoundaryObservation {
            self.harness.expire_edge_cpu_execution_limit().await
        }
    }
}

pub(crate) mod edge_worker_driver {
    use ewe_specs::AsyncFixture;

    use crate::infra::helpers::harness::{HostBackendMode, HostHarness};
    use crate::protocol::{
        BackpressureObservation, CpuBoundaryObservation, ErrorMappingObservation,
        IsolationObservation, ParityObservation, PreemptionTeardownObservation, RaceObservation,
        RedactionObservation, RedirectHeaderObservation, ReservedSlotDrainObservation,
        RuntimeProtocol, SandboxOperationObservation, SetupObservation, SnapshotUpdateObservation,
        StartExecutionObservation, StreamForgeObservation, StreamOrderObservation,
        TerminalStateObservation, TwoProvidersSpec,
    };

    /// Concrete edge worker driver wired to `EdgeWorkerBackend` via `JsProviderRuntime`.
    pub struct EdgeWorkerDriver {
        harness: HostHarness,
    }

    impl EdgeWorkerDriver {
        /// Creates a fresh edge worker driver with its own isolated runtime and stubs.
        #[must_use]
        pub fn new() -> Self {
            Self {
                harness: HostHarness::new(HostBackendMode::EdgeWorker),
            }
        }
    }

    impl Default for EdgeWorkerDriver {
        fn default() -> Self {
            Self::new()
        }
    }

    /// Async `ewe_specs` fixture owning one `EdgeWorkerDriver` per scenario.
    pub struct EdgeWorkerFixture {
        driver: EdgeWorkerDriver,
    }

    impl AsyncFixture for EdgeWorkerFixture {
        type ProtocolDriver = EdgeWorkerDriver;

        fn setup() -> impl std::future::Future<Output = Self> {
            std::future::ready(Self {
                driver: EdgeWorkerDriver::new(),
            })
        }

        fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
            &mut self.driver
        }

        fn shutdown(self) -> impl std::future::Future<Output = ()> {
            std::future::ready(())
        }
    }

    impl RuntimeProtocol for EdgeWorkerDriver {
        fn prepare_valid_provider(
            &mut self,
            provider_id: &str,
            allowed_host: &str,
            env_key: &str,
            env_value: &str,
        ) -> SetupObservation {
            self.harness
                .prepare_valid_provider(provider_id, allowed_host, env_key, env_value)
        }

        fn stage_valid_auth_modes(
            &mut self,
            api_key: &str,
            bearer_token: &str,
            cloud_secret: &str,
        ) -> SetupObservation {
            self.harness
                .stage_valid_auth_modes(api_key, bearer_token, cloud_secret)
        }

        fn stage_unknown_provider(&mut self, provider_id: &str) -> SetupObservation {
            self.harness.stage_unknown_provider(provider_id)
        }

        fn stage_invalid_total_deadlines(&mut self, provider_id: &str) -> SetupObservation {
            self.harness.stage_invalid_total_deadlines(provider_id)
        }

        fn stage_invalid_idle_timeouts(&mut self, provider_id: &str) -> SetupObservation {
            self.harness.stage_invalid_idle_timeouts(provider_id)
        }

        fn stage_invalid_queue_and_payload(&mut self, provider_id: &str) -> SetupObservation {
            self.harness.stage_invalid_queue_and_payload(provider_id)
        }

        fn stage_missing_auth_mode(&mut self, provider_id: &str) -> SetupObservation {
            self.harness.stage_missing_auth_mode(provider_id)
        }

        fn stage_disallowed_and_malformed_auth(&mut self, provider_id: &str) -> SetupObservation {
            self.harness
                .stage_disallowed_and_malformed_auth(provider_id)
        }

        fn stage_local_cli_store(&mut self, tag: &str, secret: &str) -> SetupObservation {
            self.harness.stage_local_cli_store(tag, secret)
        }

        async fn execute_prepared_start(&mut self) -> StartExecutionObservation {
            self.harness.execute_prepared_start().await
        }

        fn stage_ambient_env_scenario(
            &mut self,
            provider_id: &str,
            explicit_key: &str,
            explicit_value: &str,
        ) -> SetupObservation {
            self.harness
                .stage_ambient_env_scenario(provider_id, explicit_key, explicit_value)
        }

        async fn attempt_ambient_env_read(&mut self) -> SandboxOperationObservation {
            self.harness.attempt_ambient_env_read().await
        }

        fn stage_active_sandbox_provider(
            &mut self,
            provider_id: &str,
            allowed_host: &str,
            env_key: &str,
            env_value: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness.stage_active_sandbox_provider(
                provider_id,
                allowed_host,
                env_key,
                env_value,
                api_key,
            )
        }

        async fn attempt_local_credential_store_reads(&mut self) -> SandboxOperationObservation {
            self.harness.attempt_local_credential_store_reads().await
        }

        async fn execute_declared_env_and_https_fetch(&mut self) -> SandboxOperationObservation {
            self.harness.execute_declared_env_and_https_fetch().await
        }

        async fn execute_undeclared_host_call(
            &mut self,
            undeclared_host: &str,
        ) -> SandboxOperationObservation {
            self.harness
                .execute_undeclared_host_call(undeclared_host)
                .await
        }

        fn stage_no_loopback_provider(
            &mut self,
            provider_id: &str,
            allowed_host: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness
                .stage_no_loopback_provider(provider_id, allowed_host, api_key)
        }

        async fn execute_plain_http_calls(&mut self) -> SandboxOperationObservation {
            self.harness.execute_plain_http_calls().await
        }

        fn stage_idn_provider(
            &mut self,
            provider_id: &str,
            idn_host: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness
                .stage_idn_provider(provider_id, idn_host, api_key)
        }

        async fn execute_idn_userinfo_and_port_checks(&mut self) -> SandboxOperationObservation {
            self.harness.execute_idn_userinfo_and_port_checks().await
        }

        fn stage_wildcard_and_private_ip_targets(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness
                .stage_wildcard_and_private_ip_targets(provider_id, api_key)
        }

        async fn execute_wildcard_and_private_ip_calls(&mut self) -> SandboxOperationObservation {
            self.harness.execute_wildcard_and_private_ip_calls().await
        }

        fn stage_dns_rebind_provider(
            &mut self,
            provider_id: &str,
            host: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness
                .stage_dns_rebind_provider(provider_id, host, api_key)
        }

        async fn execute_dns_rebind_checks(&mut self) -> SandboxOperationObservation {
            self.harness.execute_dns_rebind_checks().await
        }

        fn stage_blocked_redirect_provider(
            &mut self,
            provider_id: &str,
            host: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness
                .stage_blocked_redirect_provider(provider_id, host, api_key)
        }

        async fn execute_blocked_redirect_checks(&mut self) -> SandboxOperationObservation {
            self.harness.execute_blocked_redirect_checks().await
        }

        fn stage_cross_origin_redirect_provider(
            &mut self,
            provider_id: &str,
            origin_a: &str,
            origin_b: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness.stage_cross_origin_redirect_provider(
                provider_id,
                origin_a,
                origin_b,
                api_key,
            )
        }

        async fn execute_cross_origin_redirect(
            &mut self,
            secret_token: &str,
        ) -> RedirectHeaderObservation {
            self.harness
                .execute_cross_origin_redirect(secret_token)
                .await
        }

        fn stage_redirect_hop_limit_provider(
            &mut self,
            provider_id: &str,
            host: &str,
            max_hops: usize,
            api_key: &str,
        ) -> SetupObservation {
            self.harness
                .stage_redirect_hop_limit_provider(provider_id, host, max_hops, api_key)
        }

        async fn execute_excessive_redirect_chain(&mut self) -> SandboxOperationObservation {
            self.harness.execute_excessive_redirect_chain().await
        }

        async fn attempt_undeclared_env_read(
            &mut self,
            undeclared_key: &str,
        ) -> SandboxOperationObservation {
            self.harness
                .attempt_undeclared_env_read(undeclared_key)
                .await
        }

        async fn attempt_filesystem_operations(&mut self) -> SandboxOperationObservation {
            self.harness.attempt_filesystem_operations().await
        }

        async fn attempt_forbidden_process_native_socket(&mut self) -> SandboxOperationObservation {
            self.harness.attempt_forbidden_process_native_socket().await
        }

        async fn attempt_forbidden_storage_memory_worker_eval(
            &mut self,
        ) -> SandboxOperationObservation {
            self.harness
                .attempt_forbidden_storage_memory_worker_eval()
                .await
        }

        fn stage_two_isolated_providers(
            &mut self,
            spec: &TwoProvidersSpec<'_>,
        ) -> SetupObservation {
            self.harness.stage_two_isolated_providers(spec)
        }

        async fn attempt_cross_provider_access(&mut self) -> SandboxOperationObservation {
            self.harness.attempt_cross_provider_access().await
        }

        async fn stage_active_execution_for_snapshot_update(
            &mut self,
            provider_id: &str,
            initial_host: &str,
            updated_host: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness
                .stage_active_execution_for_snapshot_update(
                    provider_id,
                    initial_host,
                    updated_host,
                    api_key,
                )
                .await
        }

        async fn update_provider_hosts_during_active_run(&mut self) -> SnapshotUpdateObservation {
            self.harness.update_provider_hosts_during_active_run().await
        }

        fn stage_isolation_provider(&mut self, provider_id: &str) -> SetupObservation {
            self.harness.stage_isolation_provider(provider_id)
        }

        async fn execute_isolated_runs(
            &mut self,
            first_secret: &str,
            second_secret: &str,
        ) -> IsolationObservation {
            self.harness
                .execute_isolated_runs(first_secret, second_secret)
                .await
        }

        fn stage_concurrent_stream_handles(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness
                .stage_concurrent_stream_handles(provider_id, api_key)
        }

        async fn attempt_forged_stream_emit(&mut self) -> StreamForgeObservation {
            self.harness.attempt_forged_stream_emit().await
        }

        async fn execute_text_and_tool_stream(&mut self) -> StreamOrderObservation {
            self.harness.execute_text_and_tool_stream().await
        }

        async fn execute_all_event_types_stream(&mut self) -> StreamOrderObservation {
            self.harness.execute_all_event_types_stream().await
        }

        fn stage_backpressure_execution(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness
                .stage_backpressure_execution(provider_id, api_key)
        }

        async fn trigger_full_queue_backpressure(&mut self) -> BackpressureObservation {
            self.harness.trigger_full_queue_backpressure().await
        }

        fn stage_pending_execution(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness.stage_pending_execution(provider_id, api_key)
        }

        async fn execute_immediate_completion(&mut self) -> StreamOrderObservation {
            self.harness.execute_immediate_completion().await
        }

        async fn stage_drained_completed_execution(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness
                .stage_drained_completed_execution(provider_id, api_key)
                .await
        }

        async fn stage_drained_terminal_error_executions(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness
                .stage_drained_terminal_error_executions(provider_id, api_key)
                .await
        }

        async fn poll_staged_terminal_streams_again(&mut self) -> TerminalStateObservation {
            self.harness.poll_staged_terminal_streams_again().await
        }

        async fn stage_all_terminal_states(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness
                .stage_all_terminal_states(provider_id, api_key)
                .await
        }

        async fn attempt_post_terminal_emissions_and_rejections(
            &mut self,
        ) -> TerminalStateObservation {
            self.harness
                .attempt_post_terminal_emissions_and_rejections()
                .await
        }

        fn stage_full_queue_for_terminal_drain(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness
                .stage_full_queue_for_terminal_drain(provider_id, api_key)
        }

        async fn terminate_full_queue_runs(&mut self) -> ReservedSlotDrainObservation {
            self.harness.terminate_full_queue_runs().await
        }

        fn stage_buffered_work_for_cancel(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness
                .stage_buffered_work_for_cancel(provider_id, api_key)
        }

        async fn cancel_during_cpu_and_async_work(&mut self) -> PreemptionTeardownObservation {
            self.harness.cancel_during_cpu_and_async_work().await
        }

        fn stage_buffered_work_for_timeout(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness
                .stage_buffered_work_for_timeout(provider_id, api_key)
        }

        async fn timeout_during_cpu_and_async_work(&mut self) -> PreemptionTeardownObservation {
            self.harness.timeout_during_cpu_and_async_work().await
        }

        fn stage_async_abort_execution(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness
                .stage_async_abort_execution(provider_id, api_key)
        }

        async fn abort_async_work_on_cancel_and_timeout(
            &mut self,
        ) -> PreemptionTeardownObservation {
            self.harness.abort_async_work_on_cancel_and_timeout().await
        }

        async fn stage_streaming_execution_for_drop(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness
                .stage_streaming_execution_for_drop(provider_id, api_key)
                .await
        }

        async fn drop_stream_consumer_before_completion(
            &mut self,
        ) -> PreemptionTeardownObservation {
            self.harness.drop_stream_consumer_before_completion().await
        }

        fn stage_completion_cancel_race(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness
                .stage_completion_cancel_race(provider_id, api_key)
        }

        async fn race_completion_and_cancellation(&mut self) -> RaceObservation {
            self.harness.race_completion_and_cancellation().await
        }

        async fn stage_completed_and_failed_for_teardown(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness
                .stage_completed_and_failed_for_teardown(provider_id, api_key)
                .await
        }

        async fn finalize_completed_and_failed_teardown(
            &mut self,
        ) -> PreemptionTeardownObservation {
            self.harness.finalize_completed_and_failed_teardown().await
        }

        async fn stage_cancelled_execution(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness
                .stage_cancelled_execution(provider_id, api_key)
                .await
        }

        async fn cancel_staged_cancelled_execution(&mut self) -> TerminalStateObservation {
            self.harness.cancel_staged_cancelled_execution().await
        }

        async fn stage_non_cancelled_terminal_states(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness
                .stage_non_cancelled_terminal_states(provider_id, api_key)
                .await
        }

        async fn cancel_staged_terminal_executions(&mut self) -> TerminalStateObservation {
            self.harness.cancel_staged_terminal_executions().await
        }

        async fn trigger_provider_auth_rejection(&mut self) -> ErrorMappingObservation {
            self.harness.trigger_provider_auth_rejection().await
        }

        async fn trigger_rate_limit_with_valid_delay(
            &mut self,
            delay_ms: u64,
        ) -> ErrorMappingObservation {
            self.harness
                .trigger_rate_limit_with_valid_delay(delay_ms)
                .await
        }

        async fn trigger_rate_limit_with_invalid_delays(&mut self) -> ErrorMappingObservation {
            self.harness.trigger_rate_limit_with_invalid_delays().await
        }

        async fn trigger_transport_and_upstream_faults(&mut self) -> ErrorMappingObservation {
            self.harness.trigger_transport_and_upstream_faults().await
        }

        async fn trigger_adapter_protocol_violations(&mut self) -> ErrorMappingObservation {
            self.harness.trigger_adapter_protocol_violations().await
        }

        async fn trigger_resource_exhaustion(&mut self) -> ErrorMappingObservation {
            self.harness.trigger_resource_exhaustion().await
        }

        fn stage_mid_stream_failure_execution(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness
                .stage_mid_stream_failure_execution(provider_id, api_key)
        }

        async fn trigger_mid_stream_adapter_error(&mut self) -> ErrorMappingObservation {
            self.harness.trigger_mid_stream_adapter_error().await
        }

        fn stage_secret_error_context(
            &mut self,
            provider_id: &str,
            secret: &str,
            env_secret: &str,
            header_secret: &str,
            query_secret: &str,
        ) -> SetupObservation {
            self.harness.stage_secret_error_context(
                provider_id,
                secret,
                env_secret,
                header_secret,
                query_secret,
            )
        }

        async fn trigger_secret_bearing_error(&mut self) -> RedactionObservation {
            self.harness.trigger_secret_bearing_error().await
        }

        fn stage_secret_diagnostic_log_context(
            &mut self,
            provider_id: &str,
            secret: &str,
            header_secret: &str,
            query_secret: &str,
        ) -> SetupObservation {
            self.harness.stage_secret_diagnostic_log_context(
                provider_id,
                secret,
                header_secret,
                query_secret,
            )
        }

        async fn capture_diagnostic_log_output(&mut self) -> RedactionObservation {
            self.harness.capture_diagnostic_log_output().await
        }

        fn stage_stream_redaction_context(
            &mut self,
            provider_id: &str,
            secret: &str,
            short_text: &str,
            min_len: usize,
        ) -> SetupObservation {
            self.harness
                .stage_stream_redaction_context(provider_id, secret, short_text, min_len)
        }

        async fn emit_secret_and_short_text_event(&mut self) -> RedactionObservation {
            self.harness.emit_secret_and_short_text_event().await
        }

        fn stage_parity_environments(
            &mut self,
            provider_id: &str,
            host: &str,
            secret: &str,
        ) -> SetupObservation {
            self.harness
                .stage_parity_environments(provider_id, host, secret)
        }

        async fn execute_parity_valid_request(&mut self) -> ParityObservation {
            self.harness.execute_parity_valid_request().await
        }

        async fn execute_parity_forbidden_capabilities(&mut self) -> ParityObservation {
            self.harness.execute_parity_forbidden_capabilities().await
        }

        async fn execute_parity_failure_conditions(&mut self) -> ParityObservation {
            self.harness.execute_parity_failure_conditions().await
        }

        fn stage_edge_cpu_loop_boundary(
            &mut self,
            provider_id: &str,
            api_key: &str,
        ) -> SetupObservation {
            self.harness
                .stage_edge_cpu_loop_boundary(provider_id, api_key)
        }

        async fn expire_edge_cpu_execution_limit(&mut self) -> CpuBoundaryObservation {
            self.harness.expire_edge_cpu_execution_limit().await
        }
    }
}

use edge_worker_driver::EdgeWorkerFixture;
use ewe_specs::AsyncFixture;
#[cfg(all(feature = "native-deno", not(target_arch = "wasm32")))]
use native_host_driver::NativeHostFixture;
use spec::{runtime_cases, JsProviderRuntimeSpec};

#[cfg(all(feature = "native-deno", not(target_arch = "wasm32")))]
runtime_cases!(native_host, NativeHostFixture);
runtime_cases!(edge_worker, EdgeWorkerFixture);
