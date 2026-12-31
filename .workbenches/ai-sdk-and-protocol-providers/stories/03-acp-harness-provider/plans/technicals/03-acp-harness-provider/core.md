# Plan for 03-acp-harness-provider

## Scope

This plan specifies the pure-Rust Agent Client Protocol (ACP) provider under `backends/foundation_ai/src/backends/acp/` for [the ACP feature](../../../features/03-acp-harness-provider.md).

- **Affected crate**: `backends/foundation_ai` (`src/backends/acp/`, `src/backends/mod.rs`, `src/types/base_types.rs`, and `tests/acp_*.rs`).
- **Native host**: `StdioProcessTransport` spawns real child processes with cleared environment and bounded `stdio` pipes.
- **WebAssembly host**: Pure-Rust codec, config, and `UnsupportedWasmStdioTransport` compile cleanly on `wasm32-unknown-unknown`.

## Models and research

- Data models follow [the ACP data models](../../data-models/03-acp-harness-provider.md).
- Architecture decisions follow [the approved ACP research note](../../../research/01-acp-architecture.md).

## Code layout

| File path | Responsibility |
| --- | --- |
| `backends/foundation_ai/src/backends/acp/mod.rs` | Public module exports |
| `backends/foundation_ai/src/backends/acp/error.rs` | `AcpError` categories and `AcpRedactor` multi-encoding secret scrubber |
| `backends/foundation_ai/src/backends/acp/config.rs` | `AcpHarnessKind`, `AcpAuthMode`, `AcpFramingMode`, `AcpConfig`, preflight validation |
| `backends/foundation_ai/src/backends/acp/jsonrpc.rs` | JSON-RPC 2.0 types, `AcpSessionUpdate`, `FrameEncoder`, `IncrementalFrameDecoder` |
| `backends/foundation_ai/src/backends/acp/transport.rs` | `AcpTransport`, `AcpSessionHandle`, native `StdioProcessTransport`, wasm placeholder |
| `backends/foundation_ai/src/backends/acp/provider.rs` | `AcpProvider`, `AcpModel`, `AcpModelStream` (`ModelProvider`, `Model`, `RoutableProvider`, `WakeableStream`) |
| `backends/foundation_ai/tests/acp_acceptance.rs` | Executable specification for all 10 Story 03 scenarios |
| `backends/foundation_ai/tests/acp_units.rs` | `proptest` framing, auth preflight, limits, redaction, and state unit tests |
| `backends/foundation_ai/tests/acp_integration.rs` | Real `python3` subprocess ACP JSON-RPC 2.0 streaming, cancellation, timeout, and zero-zombie tests |

## Executable specification

```text
acceptance-source: backends/foundation_ai/tests/acp_acceptance.rs
acceptance-package: foundation_ai
acceptance-target: acp_acceptance
```

| Scenario | Rust test |
| --- | --- |
| Harness managed subscription starts an ACP session | `acp_host::harness_managed_subscription_starts_an_acp_session` |
| Missing or empty authentication rejects before spawning | `acp_host::missing_or_empty_authentication_rejects_before_spawning` |
| Forbidden local CLI credential store path rejects at preflight | `acp_host::forbidden_local_cli_credential_store_path_rejects_at_preflight` |
| Zero configuration bounds reject before spawning | `acp_host::zero_configuration_bounds_reject_before_spawning` |
| Chunked NDJSON and Content-Length frames decode incrementally | `acp_host::chunked_ndjson_and_content_length_frames_decode_incrementally` |
| Oversized JSON-RPC frame rejects without unbounded buffering | `acp_host::oversized_json_rpc_frame_rejects_without_unbounded_buffering` |
| Child process receives only explicit environment allowlist | `acp_host::child_process_receives_only_explicit_environment_allowlist` |
| ACP session streams text deltas tool calls and usage into model stream | `acp_host::acp_session_streams_text_deltas_tool_calls_and_usage_into_model_stream` |
| Cancelling or timing out a session kills child process with zero zombies | `acp_host::cancelling_or_timing_out_a_session_kills_child_process_with_zero_zombies` |
| Errors and stderr redact secrets and provider routes through router | `acp_host::errors_and_stderr_redact_secrets_and_provider_routes_through_router` |

## Owner approval

- **Decision**: Approved by owner (`"just finish them all, dont wait for my approval, its all approved"`, session `bf40b5cc-a465-4b0e-be36-168790bad0d7`).
