# Data models for 03-acp-harness-provider

This document defines the Rust data models under `backends/foundation_ai/src/backends/acp/` from [the ACP feature](../../features/03-acp-harness-provider.md).
Story 03 uses in-memory per-session models with no database persistence.

## Model inventory

| Model | Purpose | Owner | Related law |
| --- | --- | --- | --- |
| `AcpHarnessKind` | Identifies Gemini CLI, Claude Code, Codex, or custom binary presets | Caller configuration | Law L1 |
| `AcpAuthMode` | Declares `HarnessManagedSubscription` or `ExplicitApiKey` with redacted `Debug` | Caller configuration | Law L1, Law L6 |
| `AcpConfig`, `AcpFramingMode` | Holds command overrides, explicit env allowlist, framing, timeouts, and byte caps | Caller configuration | Law L1, Law L2, Law L3 |
| `JsonRpcRequest`, `JsonRpcResponse`, `JsonRpcNotification`, `JsonRpcError`, `JsonRpcMessage` | Represents wire-level JSON-RPC 2.0 envelopes | ACP codec | Law L2, Law L4 |
| `AcpSessionUpdate` | Represents typed `session/update` text deltas, tool calls, usage, completion, and errors | ACP codec | Law L4 |
| `AcpSessionHandle`, `AcpStreamItem` | Bridges child process streaming to bounded Valtron `EventQueue` and `WakeRegistry` | ACP transport | Law L4, Law L5 |
| `AcpError`, `AcpRedactor` | Classifies failures into typed errors and scrubs secrets from messages and stderr | ACP provider | Law L6 |

## Model definition for `AcpConfig`

| Field | Type | Default | Validation rule |
| --- | --- | --- | --- |
| `harness` | `AcpHarnessKind` | `GeminiCli` | Non-empty name and command |
| `command_override` | `Option<String>` | `None` | Resolved command must be non-empty |
| `args_override` | `Option<Vec<String>>` | `None` | Reject local CLI credential store paths |
| `working_dir` | `Option<PathBuf>` | `None` | Optional child working directory |
| `env_allowlist` | `BTreeMap<String, String>` | Empty | Reject invalid names and forbidden credential markers |
| `inherit_path` | `bool` | `true` | Forwards only host `PATH` when `true` |
| `auth_mode` | `Option<AcpAuthMode>` | `None` | Required (`Some`) before spawning |
| `framing` | `AcpFramingMode` | `Ndjson` | `Ndjson` or `ContentLength` |
| `initialize_timeout_ms` | `u64` | `15_000` | Must be `> 0` |
| `prompt_timeout_ms` | `u64` | `120_000` | Must be `> 0` |
| `cancel_grace_ms` | `u64` | `2_000` | Must be `> 0` |
| `max_frame_bytes` | `usize` | `4_194_304` (4 MiB) | Must be `> 0` |
| `queue_capacity` | `usize` | `64` | Must be `> 0` |
| `max_stderr_bytes` | `usize` | `65_536` (64 KiB) | Must be `> 0` |
| `min_redaction_secret_len` | `usize` | `6` | Must be `> 0` |

## Lifecycle diagram

```mermaid
sequenceDiagram
    participant Caller
    participant Provider as AcpProvider
    participant Transport as StdioProcessTransport
    participant Child as CLI Harness
    Caller->>Provider: create(config) + get_model(id)
    Provider->>Provider: validate config and AcpAuthMode
    Caller->>Provider: stream(interaction)
    Provider->>Transport: open_prompt_stream()
    Transport->>Child: spawn(env_clear + allowlist)
    Transport->>Child: JSON-RPC initialize
    Child-->>Transport: initialize result
    Transport->>Child: JSON-RPC session/new
    Child-->>Transport: sessionId
    Transport->>Child: JSON-RPC session/prompt
    loop Incremental updates
        Child-->>Transport: session/update notification
        Transport-->>Caller: EventQueue + WakeableStream
    end
    Child-->>Transport: session/prompt result
    Transport->>Child: wait / reap (zero zombies)
```

*ACP runs a strict JSON-RPC 2.0 handshake, streams incremental updates over Valtron `EventQueue`, and always reaps the child process.*
