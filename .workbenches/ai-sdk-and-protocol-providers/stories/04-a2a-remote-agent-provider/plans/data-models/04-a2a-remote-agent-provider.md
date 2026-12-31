# Data models for 04-a2a-remote-agent-provider

This document defines the Rust data models under `backends/foundation_ai/src/backends/a2a/` from [the A2A feature](../../features/04-a2a-remote-agent-provider.md).
Story 04 uses in-memory protocol and task models with no database persistence.

## Model inventory

| Model | Purpose | Owner | Related law |
| --- | --- | --- | --- |
| `AgentCard`, `AgentCapabilities`, `AgentSkill`, `AgentAuthentication` | Represents remote agent discovery metadata | A2A discovery | Law L1, Law L2 |
| `A2aAuthMode`, `A2aProtocolPreference`, `A2aConfig` | Declares explicit auth, discovery paths, timeouts, byte caps, and transport preference | Caller configuration | Law L2, Law L3, Law L5 |
| `A2aTask`, `A2aTaskStatus`, `A2aTaskState` | Tracks remote task lifecycle and validates monotonic state transitions | A2A protocol | Law L4 |
| `A2aMessage`, `A2aPart`, `A2aArtifact` | Carries typed text, JSON data, and file parts across messages and artifacts | A2A protocol | Law L6 |
| `A2aStreamEvent`, `A2aTaskStream` | Delivers incremental SSE status and artifact updates into Valtron `WakeableStream` | A2A transport | Law L2, Law L4, Law L6 |
| `A2aError`, `A2aRedactor` | Maps protocol, auth, size, and transport failures with secret scrubbing | A2A provider | Law L5 |

## Model definition for `A2aConfig`

| Field | Type | Default | Validation rule |
| --- | --- | --- | --- |
| `base_url` | `String` | Required | Must start with `http://` or `https://` |
| `discovery_path` | `String` | `"/.well-known/agent.json"` | Primary well-known card endpoint |
| `fallback_discovery_path` | `String` | `"/.well-known/agent-card.json"` | Secondary endpoint tried on HTTP 404 |
| `rpc_path` | `String` | `"/"` | Target path for A2A RPC calls |
| `auth_mode` | `Option<A2aAuthMode>` | `None` | Non-`None` required for task execution |
| `allow_unauthenticated_discovery` | `bool` | `false` | Required opt-in for `A2aAuthMode::None` discovery |
| `protocol` | `A2aProtocolPreference` | `HttpJsonRpcSse` | `HttpJsonRpcSse` or `ConnectRpc` |
| `request_timeout_ms` | `u64` | `30_000` | Must be `> 0` |
| `stream_timeout_ms` | `u64` | `120_000` | Must be `> 0` |
| `max_card_bytes` | `usize` | `262_144` (256 KiB) | Must be `> 0` |
| `max_response_bytes` | `usize` | `4_194_304` (4 MiB) | Must be `> 0` |
| `max_sse_event_bytes` | `usize` | `1_048_576` (1 MiB) | Must be `> 0` |
| `max_error_body_bytes` | `usize` | `65_536` (64 KiB) | Must be `> 0` |
| `queue_capacity` | `usize` | `64` | Must be `> 0` |
| `min_redaction_secret_len` | `usize` | `6` | Must be `> 0` |

## Task state diagram

```mermaid
stateDiagram-v2
    [*] --> Submitted
    Submitted --> Working
    Submitted --> InputRequired
    Submitted --> Completed
    Submitted --> Canceled
    Submitted --> Failed
    Working --> InputRequired
    Working --> Completed
    Working --> Canceled
    Working --> Failed
    InputRequired --> Working
    InputRequired --> Completed
    InputRequired --> Canceled
    InputRequired --> Failed
```

*`A2aTaskState` permits forward progress through active states and forbids any transition out of `Completed`, `Canceled`, or `Failed`.*
