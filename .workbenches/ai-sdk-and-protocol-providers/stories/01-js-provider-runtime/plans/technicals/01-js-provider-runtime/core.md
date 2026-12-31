# Plan for 01-js-provider-runtime

## Scope

This plan specifies crate `foundation_ai_js_providers` for Story 01 (`01-js-provider-runtime`) in [the runtime feature](../../../features/01-js-provider-runtime.md).
The crate delivers an isolated JavaScript (JS) provider runtime for both native hosts and WebAssembly (WASM) edge workers.

- **Affected systems**: New workspace crate `backends/foundation_ai_js_providers`, root `Cargo.toml`, and `ci/packages.toml`.
- **Native host**: Embedded V8 via `deno_core` `0.414.0` with selected Deno extensions under `cfg(not(target_arch = "wasm32"))`.
- **Edge worker host**: Host-agnostic `edge_worker` bridge with `wasm-bindgen` bindings under `cfg(target_arch = "wasm32")`.
- **Out of scope**: Individual vendor Software Development Kit (SDK) adapters, Command Line Interface (CLI) harnesses, Agent2Agent (A2A) clients, and user interface (UI) components.

## Outcomes

The owner confirmed feature revision `ac6704b035c53a317ddfc174f0355efcc6c58fd22277ac305231bf596710c1b5` with approval quote `"Approved, just build the providers and test it properly"`.

| Agreed outcome | Feature law | Scenarios covered | Observable result |
| --- | --- | --- | --- |
| Validate requests, providers, limits, and auth modes before start | Law L1 | Scenarios 1 to 7 | Invalid inputs reject before creating active executions |
| Block local CLI credential stores, keychains, and ambient env | Law L2 | Scenarios 8 to 10 | Missing auth ignores CLI files; ambient reads fail with `PermissionDenial` |
| Enforce deny-by-default snapshots, canonical URLs, and forbidden APIs | Law L3 | Scenarios 11 to 25 | Only declared Hypertext Transfer Protocol Secure (HTTPS) hosts and explicit bindings succeed |
| Isolate mutable state, timers, credentials, and stream handles | Law L4 | Scenarios 26 to 27 | Concurrent and sequential runs share zero state; handle forging fails |
| Deliver zero-based contiguous events with bounded backpressure | Law L5 | Scenarios 28 to 30 | Full queue suspends emission and pauses idle-chunk timer while deadline runs |
| Keep terminal states final and drain or drop buffers atomically | Law L6, Law L7, Law L8 | Scenarios 31 to 43 | `Completed` and `Failed` drain prior items; `Cancelled` and `TimedOut` drop buffers and release resources |
| Map failures to eleven sanitized categories and redact secrets | Law L9, Law L10 | Scenarios 44 to 53 | Errors, logs, and events omit raw, encoded, and escaped secrets above threshold |
| Keep native host and edge worker behavior identical within CPU bounds | Law L11 | Scenarios 54 to 57 | Native and edge pass identical parity assertions except edge Central Processing Unit (CPU) loop termination |

## Models and database

All models follow [the approved data models](../../data-models/01-js-provider-runtime.md).
The design preserves every field validation rule, default bound, custom secret redaction, and six-state atomic machine.
Story 01 needs no database because all state lives in memory for one execution and drops on teardown.

## Approved research

All architectural choices follow [the approved architecture note](../../../research/01-architecture-and-review.md).

- **Native isolate composition**: Compose `deno_core` `0.414.0`, `deno_web` `0.292.0`, `deno_webidl` `0.261.0`, `deno_fetch` `0.285.0`, `deno_net` `0.253.0`, `deno_permissions` `0.120.0`, and `foundation_compact` `0.2.7`.
- **Conflict avoidance**: Omitting `deno_runtime` avoids `deno_crypto`'s `aes =0.8.3` pin against `turso`'s `aes ^0.8.4` in `Cargo.lock`.
- **Capability removal by construction**: Omitting `deno_fs`, `deno_process`, `deno_ffi`, and `deno_webstorage` removes forbidden host capabilities before runtime boot.
- **Lean and Bend assessment**: Formal Lean or Bend proofs are not required for this input/output (I/O) isolate bridge; `proptest` property tests and state-machine model tests verify the laws.

## Agreed technical direction and governing rules

| Outcome | Decision and governing rule | Responsibility and dependency | Prohibited choice and reason | Evidence |
| --- | --- | --- | --- | --- |
| Native JS execution | Run one fresh `deno_core::JsRuntime` isolate per execution with `#[op2]` ops and `IsolateHandle::terminate_execution()` | `src/native_deno.rs` depends on `deno_core` and `src/state.rs` | Reusing isolates across requests or importing `deno_runtime`; leaks state and breaks `aes` | [Architecture note](../../../research/01-architecture-and-review.md) |
| Edge JS execution | Run host-agnostic `edge_worker` bridge with `#[cfg(target_arch = "wasm32")]` `wasm-bindgen` bindings and `AbortSignal` | `src/edge_worker.rs` depends on `src/permissions.rs` and `src/state.rs` | Linking `deno_core` on `wasm32`; V8 does not compile to WASM | [Architecture note](../../../research/01-architecture-and-review.md) |
| Network and redirect guards | Canonicalize Uniform Resource Locator (URL) and Internationalized Domain Name (IDN) hosts, validate resolved Internet Protocol (IP) addresses, strip sensitive cross-origin headers, and cap redirect hops | `src/permissions.rs` uses `url` / `idna` and `src/host.rs` `NetworkTransport` | Allowing wildcards, userinfo, raw DNS rebinding to private IPs, or unlimited redirects | [Runtime feature](../../../features/01-js-provider-runtime.md) |
| Injected side effects | Read clocks, timers, randomness, and network transport from Valtron `Ctx` `Env` traits | `src/host.rs` consumes `foundation_core::valtron::Ctx` | Calling `SystemTime::now()` or global OS environment reads in core logic | Root Rule 11 |
| Bounded streaming | Push events into bounded Valtron `EventQueue` with one reserved terminal slot and `WakeableStream` bridge | `src/state.rs` and `src/stream.rs` use `foundation_core::valtron` | Buffering whole HTTP bodies or spinning on `Stream::Wait` on WASM | Root Rule 4 and Rule 6 |
| Configurable limits | Put every limit, timeout, capacity, and redaction threshold on `ExecutionLimits` with builder methods | `src/config.rs` | Hard-coding size or timeout constants in runtime logic | Root Rule 8 |
| Secret redaction | Scrub sensitive header/query keys and raw, URL-encoded, Base64, and JavaScript Object Notation (JSON)-escaped secrets | `src/redaction.rs` | Logging raw `AuthMode` values or skipping encoded forms | [Data models](../../data-models/01-js-provider-runtime.md) |

## Design

```mermaid
flowchart LR
    REQ["ExecutionRequest"] --> VAL["Pre-start Validator"]
    VAL -->|"Valid"| SNAP["Snapshot PermissionProfile + ExecutionState"]
    VAL -->|"Invalid"| ERR["StructuredError (No Active Execution)"]
    SNAP --> HOST{"RuntimeBackend"}
    HOST -->|"Native"| DENO["native_deno: Per-Execution V8 + #[op2]"]
    HOST -->|"Edge"| EDGE["edge_worker: Bridge + wasm-bindgen"]
    DENO --> PERM["permissions + redaction"]
    EDGE --> PERM
    PERM --> QUEUE["Valtron EventQueue + Reserved Terminal Slot"]
    QUEUE --> STREAM["JsExecutionStream / ModelStreamBox"]
```

*Requests validate before creating an execution, snapshot permissions, run through `native_deno` or `edge_worker`, enforce guards and redaction, and stream through Valtron `EventQueue`.*

### Module responsibilities

1. **Configuration and auth (`src/config.rs`, `src/auth.rs`)**: Validate `ExecutionLimits`, `ProviderConfig`, and `AuthMode`; redact secrets in `Debug`.
2. **Permissions (`src/permissions.rs`)**: Canonicalize hosts, block wildcards and userinfo, block private, loopback, link-local, and metadata IPs at connect time, strip cross-origin headers (`Authorization`, `Proxy-Authorization`, `Cookie`, `x-api-key`, `api-key`), and enforce `max_redirect_hops`.
3. **Redaction (`src/redaction.rs`)**: Redact header values, sensitive query parameters, and raw, URL-encoded, Base64-encoded, and JSON-escaped secret strings at or above `min_redaction_secret_len`.
4. **Errors (`src/error.rs`)**: Define `ErrorCategory` and `StructuredError` using `derive_more`, preserving whole-ms `retry_after_ms` only for positive rate-limit delays.
5. **State and queue (`src/state.rs`)**: Implement the atomic 6-state transition machine, unforgeable per-execution stream token, bounded `EventQueue` with reserved terminal slot, backpressure suspension that pauses the idle-chunk timer while `total_deadline_ms` keeps running, and immediate buffer drop on `Cancelled` or `TimedOut`.
6. **Stream bridge (`src/stream.rs`)**: Implement `JsExecutionStream` (`WakeableStream`) and consumer-drop cancellation triggers plus `ModelStreamBox` integration helpers.
7. **Host traits (`src/host.rs`)**: Define `RuntimeBackend` and `NetworkTransport` traits backed by `Ctx` `Env` clocks, timers, and transports for Deterministic Simulation Testing (DST) and real hosts.
8. **Native Deno backend (`src/native_deno.rs`)**: Build one fresh `deno_core::JsRuntime` per execution, expose `#[op2]` ops for gated fetch, explicit env read, stream emit, and diagnostic log, install deny shims for forbidden globals (`eval`, `Function`, `Worker`, `SharedArrayBuffer`, `localStorage`, dynamic `import()`), and wire `IsolateHandle::terminate_execution()` to the deadline and idle watchdogs.
9. **Edge worker backend (`src/edge_worker.rs`)**: Provide the host-agnostic edge runtime adapter used on native parity tests and `#[cfg(target_arch = "wasm32")]` `wasm-bindgen` bindings, routing fetch and env reads through `src/permissions.rs`, wiring `AbortSignal` to cancel and timeout, and reporting platform CPU-limit termination cleanly.

### Interface pages

Story 01 has no visual UI and requires no `design/` directory or interface page mappings.

## Code layout

All production code lives under `backends/foundation_ai_js_providers/src/`.
All tests live under `backends/foundation_ai_js_providers/tests/` with zero inline `#[cfg(test)]` modules in `src/`.

| File path | Responsibility |
| --- | --- |
| `backends/foundation_ai_js_providers/Cargo.toml` | Shared workspace deps, default `native-deno` under `cfg(not(target_arch = "wasm32"))`, `wasm-bindgen` under `cfg(target_arch = "wasm32")` |
| `backends/foundation_ai_js_providers/src/lib.rs` | Public crate exports and runtime entry point |
| `backends/foundation_ai_js_providers/src/config.rs` | `ExecutionLimits`, builder methods, `ProviderConfig`, `ExecutionRequest`, `DiagnosticLog` |
| `backends/foundation_ai_js_providers/src/auth.rs` | `AuthMode`, `AuthModeKind`, secret validation, redacted `Debug` |
| `backends/foundation_ai_js_providers/src/permissions.rs` | `PermissionProfile`, `AllowedHost`, canonical URL/IDN/port/IP checks, redirect header stripping |
| `backends/foundation_ai_js_providers/src/redaction.rs` | Multi-encoding secret, header, and query parameter redactor |
| `backends/foundation_ai_js_providers/src/error.rs` | `ErrorCategory`, `StructuredError` with `derive_more` |
| `backends/foundation_ai_js_providers/src/state.rs` | Atomic 6-state machine, unforgeable stream handle, bounded Valtron `EventQueue`, reserved slot, `ResourceSnapshot` |
| `backends/foundation_ai_js_providers/src/stream.rs` | `JsExecutionStream`, `WakeableStream`, consumer-drop cancel, `ModelStreamBox` bridge |
| `backends/foundation_ai_js_providers/src/host.rs` | `RuntimeBackend` and `NetworkTransport` traits backed by `Ctx` `Env` |
| `backends/foundation_ai_js_providers/src/native_deno.rs` | Embedded `deno_core` `0.414.0` per-execution isolate, `#[op2]` ops, `IsolateHandle` watchdog, deny shims |
| `backends/foundation_ai_js_providers/src/edge_worker.rs` | Edge worker bridge, `wasm32` `wasm-bindgen` bindings, cooperative `AbortSignal`, deny shims |
| `backends/foundation_ai_js_providers/tests/acceptance.rs` | Executable specification entry point registering `native_host` and `edge_worker` |
| `backends/foundation_ai_js_providers/tests/acceptance/mod.rs` | Acceptance test module declarations |
| `backends/foundation_ai_js_providers/tests/acceptance/spec.rs` | Generic specification struct and 57 `#[scenario]` methods |
| `backends/foundation_ai_js_providers/tests/acceptance/dsl.rs` | Named `given_*`, `when_*`, `then_*`, `and_*` Domain-Specific Language (DSL) steps |
| `backends/foundation_ai_js_providers/tests/acceptance/protocol.rs` | Host-agnostic `RuntimeProtocol` trait and observations |
| `backends/foundation_ai_js_providers/tests/acceptance/native_host.rs` | Concrete `NativeHostDriver` wired to real `native_deno` runtime |
| `backends/foundation_ai_js_providers/tests/acceptance/edge_worker.rs` | Concrete `EdgeWorkerDriver` wired to `edge_worker` runtime |
| `backends/foundation_ai_js_providers/tests/units.rs` | Unit test crate target |
| `backends/foundation_ai_js_providers/tests/units/` | Unit tests for limits, auth, URL/IP canonicalization, redaction, state machine, and `proptest` laws |
| `backends/foundation_ai_js_providers/tests/integration.rs` | Integration test crate target |
| `backends/foundation_ai_js_providers/tests/integration/` | Integration tests for real local HTTP/HTTPS test servers, redirects, cancellation, and leaks |
| `backends/foundation_ai_js_providers/tests/infra/mod.rs` | Shared test infrastructure root |
| `backends/foundation_ai_js_providers/tests/infra/helpers/` | Test assertions and stream collectors |
| `backends/foundation_ai_js_providers/tests/infra/utils/` | Local mock HTTP server, DNS resolver stub, and clock utilities |
| `backends/foundation_ai_js_providers/tests/infra/fixtures/` | Shared JS test adapter snippets and provider fixtures |
| `Cargo.toml` | Workspace dependency entries for `deno_*` crates if shared across crates |
| `ci/packages.toml` | Registers `foundation_ai_js_providers` with `fmt = "enforce"`, `clippy-deny-warnings = true`, `wasm = "enforce"`, and Linux, macOS, and Windows runs |

## Implementation steps

1. Register `foundation_ai_js_providers` in root `Cargo.toml` and `ci/packages.toml`.
2. Scaffold `src/lib.rs`, domain models (`config.rs`, `auth.rs`, `error.rs`, `permissions.rs`, `redaction.rs`), and `host.rs`.
3. Write the 57 acceptance scenarios, DSL steps, protocol trait, `NativeHostDriver`, and `EdgeWorkerDriver` under `tests/acceptance/`.
4. Run `checks/03-scenario-parity/check.py` and confirm 0 parity problems.
5. Lock the feature, plan, data model, and acceptance tests using `checks/06-spec-lock/check.py`.
6. Implement `state.rs`, `stream.rs`, `native_deno.rs`, and `edge_worker.rs` until all 57 acceptance scenarios pass on both hosts.
7. Add unit tests (`tests/units/`), `proptest` property tests, and integration tests (`tests/integration/`).
8. Verify formatting, clippy, native tests, and `wasm32-unknown-unknown` compilation checks.

## Executable specification

```text
acceptance-source: backends/foundation_ai_js_providers/tests/acceptance.rs
acceptance-package: foundation_ai_js_providers
acceptance-target: acceptance
```

| Scenario | Rust test |
| --- | --- |
| Valid explicit authentication mode starts an execution | `native_host::valid_explicit_authentication_mode_starts_an_execution` |
| Valid explicit authentication mode starts an execution | `edge_worker::valid_explicit_authentication_mode_starts_an_execution` |
| Unknown provider rejects before creating an active execution | `native_host::unknown_provider_rejects_before_creating_an_active_execution` |
| Unknown provider rejects before creating an active execution | `edge_worker::unknown_provider_rejects_before_creating_an_active_execution` |
| Zero, negative, or oversized total deadline rejects before starting | `native_host::zero_negative_or_oversized_total_deadline_rejects_before_starting` |
| Zero, negative, or oversized total deadline rejects before starting | `edge_worker::zero_negative_or_oversized_total_deadline_rejects_before_starting` |
| Invalid idle-chunk timeout rejects before starting | `native_host::invalid_idle_chunk_timeout_rejects_before_starting` |
| Invalid idle-chunk timeout rejects before starting | `edge_worker::invalid_idle_chunk_timeout_rejects_before_starting` |
| Invalid event queue capacity or oversized payload rejects before starting | `native_host::invalid_event_queue_capacity_or_oversized_payload_rejects_before_starting` |
| Invalid event queue capacity or oversized payload rejects before starting | `edge_worker::invalid_event_queue_capacity_or_oversized_payload_rejects_before_starting` |
| Missing authentication mode rejects before starting | `native_host::missing_authentication_mode_rejects_before_starting` |
| Missing authentication mode rejects before starting | `edge_worker::missing_authentication_mode_rejects_before_starting` |
| Disallowed or malformed authentication mode rejects before starting | `native_host::disallowed_or_malformed_authentication_mode_rejects_before_starting` |
| Disallowed or malformed authentication mode rejects before starting | `edge_worker::disallowed_or_malformed_authentication_mode_rejects_before_starting` |
| Missing authentication ignores local command line interface credential stores | `native_host::missing_authentication_ignores_local_command_line_interface_credential_stores` |
| Missing authentication ignores local command line interface credential stores | `edge_worker::missing_authentication_ignores_local_command_line_interface_credential_stores` |
| Execution reads only explicit provider environment bindings and never ambient environment | `native_host::execution_reads_only_explicit_provider_environment_bindings_and_never_ambient_environment` |
| Execution reads only explicit provider environment bindings and never ambient environment | `edge_worker::execution_reads_only_explicit_provider_environment_bindings_and_never_ambient_environment` |
| Running adapter reading local CLI store or keychain fails with permission denial | `native_host::running_adapter_reading_local_cli_store_or_keychain_fails_with_permission_denial` |
| Running adapter reading local CLI store or keychain fails with permission denial | `edge_worker::running_adapter_reading_local_cli_store_or_keychain_fails_with_permission_denial` |
| Declared secure host and explicit environment binding succeed | `native_host::declared_secure_host_and_explicit_environment_binding_succeed` |
| Declared secure host and explicit environment binding succeed | `edge_worker::declared_secure_host_and_explicit_environment_binding_succeed` |
| Undeclared network host fails with permission denial | `native_host::undeclared_network_host_fails_with_permission_denial` |
| Undeclared network host fails with permission denial | `edge_worker::undeclared_network_host_fails_with_permission_denial` |
| Plain insecure host without loopback opt-in fails with permission denial | `native_host::plain_insecure_host_without_loopback_opt_in_fails_with_permission_denial` |
| Plain insecure host without loopback opt-in fails with permission denial | `edge_worker::plain_insecure_host_without_loopback_opt_in_fails_with_permission_denial` |
| Canonical host check normalizes case and international domain names and rejects userinfo or wrong ports | `native_host::canonical_host_check_normalizes_case_and_international_domain_names_and_rejects_userinfo_or_wrong_ports` |
| Canonical host check normalizes case and international domain names and rejects userinfo or wrong ports | `edge_worker::canonical_host_check_normalizes_case_and_international_domain_names_and_rejects_userinfo_or_wrong_ports` |
| Wildcard or private Internet Protocol host fails with permission denial | `native_host::wildcard_or_private_internet_protocol_host_fails_with_permission_denial` |
| Wildcard or private Internet Protocol host fails with permission denial | `edge_worker::wildcard_or_private_internet_protocol_host_fails_with_permission_denial` |
| Native host rejects resolved private, loopback, link-local, or metadata addresses | `native_host::native_host_rejects_resolved_private_loopback_link_local_or_metadata_addresses` |
| Native host rejects resolved private, loopback, link-local, or metadata addresses | `edge_worker::native_host_rejects_resolved_private_loopback_link_local_or_metadata_addresses` |
| Redirect to undeclared or private host fails with permission denial | `native_host::redirect_to_undeclared_or_private_host_fails_with_permission_denial` |
| Redirect to undeclared or private host fails with permission denial | `edge_worker::redirect_to_undeclared_or_private_host_fails_with_permission_denial` |
| Cross-origin redirect between declared HTTPS hosts strips sensitive headers | `native_host::cross_origin_redirect_between_declared_https_hosts_strips_sensitive_headers` |
| Cross-origin redirect between declared HTTPS hosts strips sensitive headers | `edge_worker::cross_origin_redirect_between_declared_https_hosts_strips_sensitive_headers` |
| Exceeding maximum redirect hops fails with network transport error | `native_host::exceeding_maximum_redirect_hops_fails_with_network_transport_error` |
| Exceeding maximum redirect hops fails with network transport error | `edge_worker::exceeding_maximum_redirect_hops_fails_with_network_transport_error` |
| Undeclared environment variable fails with permission denial | `native_host::undeclared_environment_variable_fails_with_permission_denial` |
| Undeclared environment variable fails with permission denial | `edge_worker::undeclared_environment_variable_fails_with_permission_denial` |
| Filesystem operations fail with permission denial | `native_host::filesystem_operations_fail_with_permission_denial` |
| Filesystem operations fail with permission denial | `edge_worker::filesystem_operations_fail_with_permission_denial` |
| Forbidden process, native, and socket capabilities fail with permission denial | `native_host::forbidden_process_native_and_socket_capabilities_fail_with_permission_denial` |
| Forbidden process, native, and socket capabilities fail with permission denial | `edge_worker::forbidden_process_native_and_socket_capabilities_fail_with_permission_denial` |
| Forbidden storage, shared memory, worker, and dynamic code capabilities fail with permission denial | `native_host::forbidden_storage_shared_memory_worker_and_dynamic_code_capabilities_fail_with_permission_denial` |
| Forbidden storage, shared memory, worker, and dynamic code capabilities fail with permission denial | `edge_worker::forbidden_storage_shared_memory_worker_and_dynamic_code_capabilities_fail_with_permission_denial` |
| One provider cannot access another provider host or environment binding | `native_host::one_provider_cannot_access_another_provider_host_or_environment_binding` |
| One provider cannot access another provider host or environment binding | `edge_worker::one_provider_cannot_access_another_provider_host_or_environment_binding` |
| Updating a permission profile does not alter active executions | `native_host::updating_a_permission_profile_does_not_alter_active_executions` |
| Updating a permission profile does not alter active executions | `edge_worker::updating_a_permission_profile_does_not_alter_active_executions` |
| Concurrent and sequential executions share zero mutable state or timers | `native_host::concurrent_and_sequential_executions_share_zero_mutable_state_or_timers` |
| Concurrent and sequential executions share zero mutable state or timers | `edge_worker::concurrent_and_sequential_executions_share_zero_mutable_state_or_timers` |
| Execution cannot forge or hijack another execution stream handle | `native_host::execution_cannot_forge_or_hijack_another_execution_stream_handle` |
| Execution cannot forge or hijack another execution stream handle | `edge_worker::execution_cannot_forge_or_hijack_another_execution_stream_handle` |
| Caller receives text chunks and tool calls before completion arrives | `native_host::caller_receives_text_chunks_and_tool_calls_before_completion_arrives` |
| Caller receives text chunks and tool calls before completion arrives | `edge_worker::caller_receives_text_chunks_and_tool_calls_before_completion_arrives` |
| Stream assigns contiguous zero-based sequence numbers across event types | `native_host::stream_assigns_contiguous_zero_based_sequence_numbers_across_event_types` |
| Stream assigns contiguous zero-based sequence numbers across event types | `edge_worker::stream_assigns_contiguous_zero_based_sequence_numbers_across_event_types` |
| Full bounded queue suspends emission and pauses idle-chunk timer while deadline runs | `native_host::full_bounded_queue_suspends_emission_and_pauses_idle_chunk_timer_while_deadline_runs` |
| Full bounded queue suspends emission and pauses idle-chunk timer while deadline runs | `edge_worker::full_bounded_queue_suspends_emission_and_pauses_idle_chunk_timer_while_deadline_runs` |
| Pending execution transitions directly to completed on immediate completion event | `native_host::pending_execution_transitions_directly_to_completed_on_immediate_completion_event` |
| Pending execution transitions directly to completed on immediate completion event | `edge_worker::pending_execution_transitions_directly_to_completed_on_immediate_completion_event` |
| Completed execution reports end of stream and delivers zero further events | `native_host::completed_execution_reports_end_of_stream_and_delivers_zero_further_events` |
| Completed execution reports end of stream and delivers zero further events | `edge_worker::completed_execution_reports_end_of_stream_and_delivers_zero_further_events` |
| Failed, cancelled, and timed out executions deliver zero events on subsequent reads | `native_host::failed_cancelled_and_timed_out_executions_deliver_zero_events_on_subsequent_reads` |
| Failed, cancelled, and timed out executions deliver zero events on subsequent reads | `edge_worker::failed_cancelled_and_timed_out_executions_deliver_zero_events_on_subsequent_reads` |
| Post-terminal emissions and rejections drop without mutating terminal state | `native_host::post_terminal_emissions_and_rejections_drop_without_mutating_terminal_state` |
| Post-terminal emissions and rejections drop without mutating terminal state | `edge_worker::post_terminal_emissions_and_rejections_drop_without_mutating_terminal_state` |
| Completion and failure stop new emissions while draining already-queued prior events via reserved terminal slot | `native_host::completion_and_failure_stop_new_emissions_while_draining_already_queued_prior_events_via_reserved_terminal_slot` |
| Completion and failure stop new emissions while draining already-queued prior events via reserved terminal slot | `edge_worker::completion_and_failure_stop_new_emissions_while_draining_already_queued_prior_events_via_reserved_terminal_slot` |
| Native host preempts synchronous work and async tasks on cancel and drops buffers | `native_host::native_host_preempts_synchronous_work_and_async_tasks_on_cancel_and_drops_buffers` |
| Native host preempts synchronous work and async tasks on cancel and drops buffers | `edge_worker::native_host_preempts_synchronous_work_and_async_tasks_on_cancel_and_drops_buffers` |
| Native host preempts synchronous work and async tasks on timeout and drops buffers | `native_host::native_host_preempts_synchronous_work_and_async_tasks_on_timeout_and_drops_buffers` |
| Native host preempts synchronous work and async tasks on timeout and drops buffers | `edge_worker::native_host_preempts_synchronous_work_and_async_tasks_on_timeout_and_drops_buffers` |
| Edge worker cancels or times out asynchronous work cooperatively via host abort signals | `native_host::edge_worker_cancels_or_times_out_asynchronous_work_cooperatively_via_host_abort_signals` |
| Edge worker cancels or times out asynchronous work cooperatively via host abort signals | `edge_worker::edge_worker_cancels_or_times_out_asynchronous_work_cooperatively_via_host_abort_signals` |
| Dropping the stream consumer triggers cancellation and releases resources | `native_host::dropping_the_stream_consumer_triggers_cancellation_and_releases_resources` |
| Dropping the stream consumer triggers cancellation and releases resources | `edge_worker::dropping_the_stream_consumer_triggers_cancellation_and_releases_resources` |
| Simultaneous completion and cancellation settle atomically with one winner | `native_host::simultaneous_completion_and_cancellation_settle_atomically_with_one_winner` |
| Simultaneous completion and cancellation settle atomically with one winner | `edge_worker::simultaneous_completion_and_cancellation_settle_atomically_with_one_winner` |
| Completion and failure release all execution resources after drain | `native_host::completion_and_failure_release_all_execution_resources_after_drain` |
| Completion and failure release all execution resources after drain | `edge_worker::completion_and_failure_release_all_execution_resources_after_drain` |
| Cancelling a cancelled execution changes nothing | `native_host::cancelling_a_cancelled_execution_changes_nothing` |
| Cancelling a cancelled execution changes nothing | `edge_worker::cancelling_a_cancelled_execution_changes_nothing` |
| Cancelling a completed, failed, or timed out execution changes nothing | `native_host::cancelling_a_completed_failed_or_timed_out_execution_changes_nothing` |
| Cancelling a completed, failed, or timed out execution changes nothing | `edge_worker::cancelling_a_completed_failed_or_timed_out_execution_changes_nothing` |
| Provider authentication failure maps to an authentication error | `native_host::provider_authentication_failure_maps_to_an_authentication_error` |
| Provider authentication failure maps to an authentication error | `edge_worker::provider_authentication_failure_maps_to_an_authentication_error` |
| Rate limit with valid delay maps to a rate limit error in whole milliseconds | `native_host::rate_limit_with_valid_delay_maps_to_a_rate_limit_error_in_whole_milliseconds` |
| Rate limit with valid delay maps to a rate limit error in whole milliseconds | `edge_worker::rate_limit_with_valid_delay_maps_to_a_rate_limit_error_in_whole_milliseconds` |
| Rate limit with absent or malformed delay omits the retry delay | `native_host::rate_limit_with_absent_or_malformed_delay_omits_the_retry_delay` |
| Rate limit with absent or malformed delay omits the retry delay | `edge_worker::rate_limit_with_absent_or_malformed_delay_omits_the_retry_delay` |
| Network transport and upstream provider faults map to their structured categories | `native_host::network_transport_and_upstream_provider_faults_map_to_their_structured_categories` |
| Network transport and upstream provider faults map to their structured categories | `edge_worker::network_transport_and_upstream_provider_faults_map_to_their_structured_categories` |
| Adapter protocol violations and unhandled rejections map to adapter runtime error | `native_host::adapter_protocol_violations_and_unhandled_rejections_map_to_adapter_runtime_error` |
| Adapter protocol violations and unhandled rejections map to adapter runtime error | `edge_worker::adapter_protocol_violations_and_unhandled_rejections_map_to_adapter_runtime_error` |
| Runtime resource exhaustion maps to a resource limit error | `native_host::runtime_resource_exhaustion_maps_to_a_resource_limit_error` |
| Runtime resource exhaustion maps to a resource limit error | `edge_worker::runtime_resource_exhaustion_maps_to_a_resource_limit_error` |
| Mid-stream failure preserves prior ordered events before the terminal error | `native_host::mid_stream_failure_preserves_prior_ordered_events_before_the_terminal_error` |
| Mid-stream failure preserves prior ordered events before the terminal error | `edge_worker::mid_stream_failure_preserves_prior_ordered_events_before_the_terminal_error` |
| Structured errors redact raw, encoded, and escaped secrets plus sensitive headers and query parameters | `native_host::structured_errors_redact_raw_encoded_and_escaped_secrets_plus_sensitive_headers_and_query_parameters` |
| Structured errors redact raw, encoded, and escaped secrets plus sensitive headers and query parameters | `edge_worker::structured_errors_redact_raw_encoded_and_escaped_secrets_plus_sensitive_headers_and_query_parameters` |
| Captured diagnostic logs redact secrets, sensitive headers, and sensitive query parameters | `native_host::captured_diagnostic_logs_redact_secrets_sensitive_headers_and_sensitive_query_parameters` |
| Captured diagnostic logs redact secrets, sensitive headers, and sensitive query parameters | `edge_worker::captured_diagnostic_logs_redact_secrets_sensitive_headers_and_sensitive_query_parameters` |
| Stream event payloads and metadata redact secrets while preserving short unrelated text | `native_host::stream_event_payloads_and_metadata_redact_secrets_while_preserving_short_unrelated_text` |
| Stream event payloads and metadata redact secrets while preserving short unrelated text | `edge_worker::stream_event_payloads_and_metadata_redact_secrets_while_preserving_short_unrelated_text` |
| Native host and edge worker emit identical ordered stream events | `native_host::native_host_and_edge_worker_emit_identical_ordered_stream_events` |
| Native host and edge worker emit identical ordered stream events | `edge_worker::native_host_and_edge_worker_emit_identical_ordered_stream_events` |
| Native host and edge worker map unsupported capabilities to permission denial | `native_host::native_host_and_edge_worker_map_unsupported_capabilities_to_permission_denial` |
| Native host and edge worker map unsupported capabilities to permission denial | `edge_worker::native_host_and_edge_worker_map_unsupported_capabilities_to_permission_denial` |
| Native host and edge worker map identical error categories without secrets | `native_host::native_host_and_edge_worker_map_identical_error_categories_without_secrets` |
| Native host and edge worker map identical error categories without secrets | `edge_worker::native_host_and_edge_worker_map_identical_error_categories_without_secrets` |
| Edge platform CPU limits terminate synchronous infinite loops as the sole platform boundary | `native_host::edge_platform_cpu_limits_terminate_synchronous_infinite_loops_as_the_sole_platform_boundary` |
| Edge platform CPU limits terminate synchronous infinite loops as the sole platform boundary | `edge_worker::edge_platform_cpu_limits_terminate_synchronous_infinite_loops_as_the_sole_platform_boundary` |

## Tests and evidence

Every host runs full unfiltered suites after implementation completes.

| Check or host | Command | Expected result | Planned evidence |
| --- | --- | --- | --- |
| Scenario parity | `python3 -B .workbenches/ai-sdk-and-protocol-providers/checks/03-scenario-parity/check.py .workbenches/ai-sdk-and-protocol-providers/stories/01-js-provider-runtime` | `checked 1 feature files; 0 problems` | Command output in story report |
| Documentation links | `python3 -B .workbenches/ai-sdk-and-protocol-providers/checks/02-docs/check.py .workbenches/ai-sdk-and-protocol-providers` | `0 problems` | Command output in story report |
| Rust stack (macOS / Linux) | `.workbenches/ai-sdk-and-protocol-providers/checks/10-stack-rust/run.sh foundation_ai_js_providers` | Format, clippy, unit, integration, and 114 acceptance tests pass | Continuous Integration (CI) and local logs |
| WASM compile gate | `cargo check --locked --profile uat -p foundation_ai_js_providers --target wasm32-unknown-unknown --no-default-features` | Zero compile errors or warnings | CI WASM job output |
| Windows tests (Dark Tower) | `cargo run --locked --profile uat -p foundation_ci -- run foundation_ai_js_providers --step test` | All native tests pass on Windows | Dark Tower CI log |

## Risks and rollback

- **V8 link or feature drift**: If `deno_core` feature flags conflict across targets, isolate native-only flags under `cfg(not(target_arch = "wasm32"))` and verify `wasm32` compilation immediately.
- **Timer or isolate leaks on cancel**: If a `ResourceSnapshot` check detects non-zero handles after teardown, stop rollout and fix handle cleanup in `src/native_deno.rs` or `src/state.rs`.
- **Rollback**: Remove `foundation_ai_js_providers` from root `Cargo.toml` and `ci/packages.toml` without touching `foundation_ai` or locked specifications.

## Owner approval

- **Plan revision**: Initial plan for `01-js-provider-runtime`
- **Linked assets**: [Runtime feature](../../../features/01-js-provider-runtime.md), [Data models](../../data-models/01-js-provider-runtime.md), [Architecture note](../../../research/01-architecture-and-review.md)
- **Decision**: Approved for implementation (`"Approved, just build the providers and test it properly"`, session `bf40b5cc-a465-4b0e-be36-168790bad0d7`)
