# Data models for 01-js-provider-runtime

This document defines the Rust data models for crate `foundation_ai_js_providers` from [the runtime feature](../../features/01-js-provider-runtime.md).
Story 01 uses in-memory per-execution models with no database persistence.

## Model inventory

Every model belongs to `foundation_ai_js_providers` and traces directly to the laws and scenarios in [the runtime feature](../../features/01-js-provider-runtime.md).

| Model | Purpose | Owner and source of truth | Related law or scenario |
| --- | --- | --- | --- |
| `AuthMode`, `AuthModeKind` | Declares explicit caller credentials without scraping local stores | Caller before submission | Law L1, Law L2 |
| `PermissionProfile`, `AllowedHost`, `ProviderConfig` | Defines per-provider allowed auth modes, canonical hosts, and explicit environment bindings | Provider registry | Law L3, Law L4 |
| `ExecutionLimits` | Holds configurable bounds for timeouts, queue size, payload bytes, logs, and redaction | Caller and runtime defaults | Law L1, Law L5, Law L10 |
| `ExecutionRequest` | Binds provider identifier, explicit auth mode, payload, and limits for one run | Caller before submission | Law L1 |
| `ExecutionState` | Tracks the six lifecycle states of one isolated execution | JavaScript (JS) provider runtime | Law L6, Law L7, Law L8 |
| `StreamEvent`, `StreamEventPayload` | Delivers ordered zero-based text, tool call, usage, and completion items | JS provider runtime | Law L5, Law L6 |
| `StructuredError`, `ErrorCategory` | Maps failures into eleven sanitized categories without consuming sequence numbers | JS provider runtime | Law L9, Law L10 |
| `DiagnosticLog` | Captures redacted console and runtime diagnostic entries within a byte cap | JS provider runtime | Law L10 |
| `ResourceSnapshot` | Exposes observable active execution, handle, timer, stream, and isolate cleanup counts | JS provider runtime | Law L7, Invariant I5 |

## Model definition for `AuthMode` and `AuthModeKind`

`AuthMode` represents one explicit caller credential for a provider execution.
`AuthModeKind` classifies allowed authentication modes on a provider configuration without holding secret material.
Both types exist only for the duration of request validation and isolated execution.

- **Create**: Caller builds `AuthMode::ApiKey`, `AuthMode::BearerToken`, or `AuthMode::CloudCredentials`.
- **Read**: Runtime reads credentials inside an isolated execution and redacts `Debug` output with `<redacted>`.
- **Change**: Immutable once submitted in `ExecutionRequest`.
- **Remove**: Zeroized or dropped when the execution tears down.

| Variant or field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| `ApiKey { key }` | Explicit Application Programming Interface (API) key | Non-empty `String` (trimmed length > 0) | Yes for `ApiKey` | None | Reject empty or whitespace-only key as `Authentication` |
| `BearerToken { token }` | Explicit bearer token | Non-empty `String` (trimmed length > 0) | Yes for `BearerToken` | None | Reject empty or whitespace-only token as `Authentication` |
| `CloudCredentials.access_key_id` | Cloud access identifier | Non-empty `String` | Yes for `CloudCredentials` | None | Reject empty identifier as `Authentication` |
| `CloudCredentials.secret_access_key` | Cloud secret access key | Optional `String` | Conditional | `None` | At least one of `secret_access_key`, `session_token`, or `private_key` must be non-empty |
| `CloudCredentials.session_token` | Temporary cloud session token | Optional `String` | Conditional | `None` | Reject empty string if `Some("")` |
| `CloudCredentials.private_key` | Cloud private signing key | Optional `String` | Conditional | `None` | Reject empty string if `Some("")` |
| `CloudCredentials.region` | Target cloud region | Non-empty `String` | Yes for `CloudCredentials` | None | Reject empty region as `Authentication` |
| `AuthModeKind` | Allowed mode tag | Enum: `ApiKey`, `BearerToken`, `CloudCredentials` | Yes | None | Reject disallowed mode as `Authentication` |

- **Valid example**: `AuthMode::ApiKey { key: "sk-live-example-123456".into() }` formats via `Debug` as `ApiKey { key: "<redacted>" }`.
- **Rejected example**: `AuthMode::ApiKey { key: "   ".into() }` fails pre-start validation with `ErrorCategory::Authentication` and creates zero active executions.

## Model definition for `PermissionProfile`, `AllowedHost`, and `ProviderConfig`

`ProviderConfig` registers one provider identity, its allowed `AuthModeKind` set, and its `PermissionProfile`.
`AllowedHost` stores one canonical Hypertext Transfer Protocol Secure (HTTPS) host and port pair.
The runtime snapshots `PermissionProfile` at execution start so later registry updates leave running executions unchanged.

- **Create**: Caller builds `ProviderConfig` with `provider_id`, allowed modes, and `PermissionProfile`.
- **Read**: Runtime snapshots `PermissionProfile` on execution start; adapter reads declared bindings via host bridge.
- **Change**: Registry updates create a new `ProviderConfig` for future runs only.
- **Remove**: Caller unregisters provider; active snapshots continue until terminal teardown.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| `provider_id` | Unique provider key | Non-empty `String` | Yes | None | Reject empty key as `InvalidRequest`; reject unknown key as `UnknownProvider` |
| `allowed_auth_modes` | Permitted auth categories | Non-empty `BTreeSet<AuthModeKind>` | Yes | None | Reject disallowed caller mode as `Authentication` |
| `allowed_hosts` | Canonical HTTPS allowlist | `BTreeSet<AllowedHost>` | Yes | Empty set | Reject wildcards, userinfo, and private Internet Protocol (IP) literals as `PermissionDenial` |
| `AllowedHost.host` | Canonical domain name | Lowercase ASCII Internationalized Domain Name (IDN) Punycode `String` | Yes | None | Normalize case and IDN; reject wildcards (`*`) or raw private IPs |
| `AllowedHost.port` | Target Transmission Control Protocol (TCP) port | `u16` (1..=65535) | Yes | `443` | Reject port mismatch on outbound request as `PermissionDenial` |
| `env_vars` | Explicit environment bindings | `BTreeMap<String, String>` | No | Empty map | Return declared value only; reject undeclared keys as `PermissionDenial` |
| `allow_loopback_http` | Local test Hypertext Transfer Protocol (HTTP) flag | `bool` | No | `false` | Block plain HTTP unless `true` for loopback host and allowed port |
| `loopback_ports` | Allowed local test ports | `Vec<u16>` | No | Empty `Vec` | Require matching port when `allow_loopback_http` is `true` |
| `max_redirect_hops` | Maximum redirect chain count | `usize` (configurable builder field) | No | Documented default `5` | Abort chains past limit with `ErrorCategory::NetworkTransport` |

- **Valid example**: `AllowedHost::https("api.Example.com", 443)` normalizes to host `"api.example.com"` on port `443`.
- **Rejected example**: `AllowedHost::https("*.example.com", 443)` or `https://user:pass@api.example.com` fails with `ErrorCategory::PermissionDenial` and leaves registry unchanged.

## Model definition for `ExecutionLimits`

`ExecutionLimits` holds every size cap, timeout, buffer bound, and redaction threshold as builder-configured fields with documented defaults.
No hard-coded constants appear in execution paths.
Default values derive from common server practice in nginx and Go `net/http`.

- **Create**: `ExecutionLimits::builder()` or `ExecutionLimits::default()`.
- **Read**: Pre-start validator and runtime timers read limits from the validated snapshot.
- **Change**: Immutable after `ExecutionRequest` submission.
- **Remove**: Dropped when the execution ends.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| `total_deadline_ms` | Max execution duration in milliseconds (ms) | `u64` (`1..=max_total_deadline_ms`) | No | `120_000` (2 minutes) | Reject `0` or `> max_total_deadline_ms` as `InvalidRequest` |
| `idle_chunk_timeout_ms` | Max active wait between chunks in ms | `u64` (`1..=total_deadline_ms`, `<= max_idle_chunk_timeout_ms`) | No | `30_000` (30 seconds) | Reject `0`, `> total_deadline_ms`, or `> max_idle_chunk_timeout_ms` as `InvalidRequest` |
| `max_total_deadline_ms` | Upper bound for total deadline in ms | `u64` (`> 0`) | No | `600_000` (10 minutes) | Reject `0` as `InvalidRequest` |
| `max_idle_chunk_timeout_ms` | Upper bound for idle timeout in ms | `u64` (`> 0`) | No | `120_000` (2 minutes) | Reject `0` as `InvalidRequest` |
| `queue_capacity` | Bounded stream event slot count | `usize` (`1..=max_queue_capacity`) | No | `64` | Reject `0` or `> max_queue_capacity` as `InvalidRequest` |
| `max_queue_capacity` | Upper bound for queue capacity | `usize` (`> 0`) | No | `1_024` | Reject `0` as `InvalidRequest` |
| `max_payload_bytes` | Max request payload size in bytes | `usize` (`> 0`) | No | `4_194_304` (4 mebibytes) | Reject oversized payload as `InvalidRequest` |
| `max_event_bytes` | Max single stream event size in bytes | `usize` (`> 0`) | No | `1_048_576` (1 mebibyte) | Reject oversized event at runtime as `AdapterRuntime` |
| `max_diagnostic_bytes` | Max diagnostic log buffer size in bytes | `usize` (`> 0`) | No | `65_536` (64 kibibytes) | Cap log or trigger `ResourceLimit` when limit policy requires |
| `min_redaction_secret_len` | Minimum character length for value redaction | `usize` (`>= 1`) | No | `6` | Reject `0` as `InvalidRequest`; preserve strings shorter than threshold |

- **Valid example**: `ExecutionLimits::default()` sets `total_deadline_ms = 120_000`, `idle_chunk_timeout_ms = 30_000`, and `queue_capacity = 64`.
- **Rejected example**: `total_deadline_ms = 10_000` with `idle_chunk_timeout_ms = 20_000` fails pre-start validation with `ErrorCategory::InvalidRequest`.

## Model definition for `ExecutionRequest` and `ExecutionState`

`ExecutionRequest` carries the provider identifier, explicit `AuthMode`, opaque adapter payload bytes, and `ExecutionLimits`.
`ExecutionState` tracks the six atomic lifecycle states of one `ProviderExecution`.

- **Create**: Caller submits `ExecutionRequest`; runtime allocates a `Pending` state machine after validation passes.
- **Read**: Stream consumer and runtime inspect state transitions atomically.
- **Change**: Runtime commits first terminal transition atomically (`Pending` or `Streaming` into `Completed`, `Failed`, `Cancelled`, or `TimedOut`).
- **Remove**: Dropped after terminal delivery and resource teardown complete.

| Field or variant | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| `ExecutionRequest.provider_id` | Target configured provider | Non-empty `String` | Yes | None | Reject empty as `InvalidRequest`; unknown as `UnknownProvider` |
| `ExecutionRequest.auth_mode` | Explicit credential | `Option<AuthMode>` | Yes (`Some`) | `None` | Reject `None` or disallowed mode as `Authentication` |
| `ExecutionRequest.payload` | Adapter input JavaScript Object Notation (JSON) bytes | `Vec<u8>` (`len <= max_payload_bytes`) | Yes | None | Reject empty or oversized payload as `InvalidRequest` |
| `ExecutionRequest.limits` | Execution bounds | `ExecutionLimits` | No | `ExecutionLimits::default()` | Validate all limit invariants before launch |
| `ExecutionState::Pending` | Initial state before first chunk | Unit state | Yes at start | `Pending` | Transitions to `Streaming` or any terminal state |
| `ExecutionState::Streaming` | Active state after sequence `0` | Unit state | No | N/A | Transitions only to a terminal state |
| `ExecutionState::Completed` | Terminal success state | Terminal unit state | No | N/A | Drains queued events, delivers completion, rejects late writes |
| `ExecutionState::Failed` | Terminal error state | Terminal unit state | No | N/A | Drains queued events, delivers error, rejects late writes |
| `ExecutionState::Cancelled` | Terminal caller or drop abort | Terminal unit state | No | N/A | Drops buffered events, emits `Cancellation`, rejects late writes |
| `ExecutionState::TimedOut` | Terminal deadline or idle expiry | Terminal unit state | No | N/A | Drops buffered events, emits `Timeout`, rejects late writes |

- **Valid example**: A valid request starts in `Pending`, moves to `Streaming` on sequence `0`, and finishes in `Completed`.
- **Rejected example**: A missing `auth_mode: None` returns `ErrorCategory::Authentication` before creating a `Pending` execution.

## Model definition for `StreamEvent` and `StreamEventPayload`

`StreamEvent` represents one ordered item on the bounded execution queue.
The runtime assigns `sequence` starting at `0` and increments by `1` for every delivered event.
All text fields and metadata values pass through secret redaction before reaching the consumer.

- **Create**: Adapter emit operation creates a candidate payload; runtime validates size, redacts secrets, and assigns `sequence`.
- **Read**: Stream consumer pops events in strict first-in, first-out (FIFO) order.
- **Change**: Immutable once queued.
- **Remove**: Popped by consumer or dropped immediately on `Cancelled` or `TimedOut`.

| Field or variant | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| `StreamEvent.sequence` | Zero-based contiguous index | `u64` (`0, 1, 2, ...`) | Yes | Assigned by runtime | Reject out-of-order or forged handles as `AdapterRuntime` |
| `StreamEvent.payload` | Typed event content | `StreamEventPayload` | Yes | None | Reject malformed or oversized payload as `AdapterRuntime` |
| `StreamEvent.metadata` | Redacted auxiliary attributes | `BTreeMap<String, String>` | No | Empty map | Redact secrets and sensitive keys above `min_redaction_secret_len` |
| `TextChunk { text }` | Incremental text delta | `String` | Yes for variant | None | Redact secrets before delivery |
| `ToolCall { id, name, arguments }` | Incremental or complete tool call | `String`, `String`, `String` | Yes for variant | None | Redact secrets in arguments before delivery |
| `UsageUpdate { input_tokens, output_tokens, total_tokens }` | Token counters | `u64`, `u64`, `u64` | Yes for variant | None | Reject negative or non-integer values during decode |
| `Completion { stop_reason }` | Final success marker | `String` | Yes for variant | None | Enqueues via reserved slot and transitions state to `Completed` |

- **Valid example**: Sequence `0` carries `TextChunk { text: "Hello" }`, and sequence `1` carries `Completion { stop_reason: "end_turn" }`.
- **Rejected example**: A payload exceeding `max_event_bytes` transitions the execution to `Failed` with `ErrorCategory::AdapterRuntime`.

## Model definition for `StructuredError` and `ErrorCategory`

`StructuredError` represents one failure across eleven closed categories without consuming a stream sequence number.
Its `message` field passes through raw, Uniform Resource Locator (URL)-encoded, Base64-encoded, and JSON-escaped secret redaction.

- **Create**: Pre-start validator, permission check, or runtime bridge constructs `StructuredError`.
- **Read**: Caller receives error directly on rejected start or as the single terminal item on the stream.
- **Change**: Immutable once constructed.
- **Remove**: Dropped after consumer receives the terminal stream item.

| Field or category | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| `category` | Closed error classification | `ErrorCategory` (11 variants) | Yes | None | Closed enum; unknown mappings become `AdapterRuntime` |
| `retry_after_ms` | Whole-ms retry delay for rate limits | `Option<u64>` | No | `None` | Present only on `RateLimit` with positive integer delay; omit negative or malformed delays |
| `message` | Sanitized human-readable summary | Redacted `String` | Yes | None | Must pass secret, header, and query redaction |
| `retryable` | Safe retry signal for routers | `bool` | Yes | Derived from category | `true` for `RateLimit`, `NetworkTransport`, `UpstreamProvider`, `Timeout` |
| `InvalidRequest` | Invalid limits, provider id, or payload | Category 1 | N/A | N/A | Pre-start validation failure |
| `UnknownProvider` | Unregistered provider identifier | Category 2 | N/A | N/A | Pre-start lookup failure |
| `Authentication` | Missing, disallowed, malformed, or rejected auth | Category 3 | N/A | N/A | Pre-start or upstream 401/403 failure |
| `PermissionDenial` | Blocked host, IP, redirect, env, CLI store, or API | Category 4 | N/A | N/A | Sandbox guard failure |
| `RateLimit` | Upstream throttling response | Category 5 | N/A | N/A | Carries `retry_after_ms: Option<u64>` |
| `NetworkTransport` | Socket, TLS, or max redirect chain fault | Category 6 | N/A | N/A | Transport layer failure |
| `UpstreamProvider` | Upstream 5xx or service fault | Category 7 | N/A | N/A | Vendor service error |
| `AdapterRuntime` | Protocol violation, oversize event, unhandled rejection | Category 8 | N/A | N/A | Adapter or bridge error |
| `ResourceLimit` | Memory, log cap, or execution resource exhaustion | Category 9 | N/A | N/A | Resource bound exceeded |
| `Timeout` | Total deadline or idle-chunk expiry | Category 10 | N/A | N/A | Watchdog or cooperative abort expiry |
| `Cancellation` | Caller cancel or consumer stream drop | Category 11 | N/A | N/A | Explicit abort or drop |

- **Valid example**: `StructuredError { category: ErrorCategory::RateLimit, retry_after_ms: Some(2500), message: "rate limited".into(), retryable: true }`.
- **Rejected example**: Passing a negative delay (`-5`) yields `retry_after_ms: None` instead of underflowing.

## Model definition for `DiagnosticLog` and `ResourceSnapshot`

`DiagnosticLog` stores redacted adapter console lines and runtime diagnostics within `max_diagnostic_bytes`.
`ResourceSnapshot` records live resource counters to prove zero leaks after every terminal transition.

- **Create**: Runtime creates one `DiagnosticLog` and one `ResourceSnapshot` tracker per runtime instance.
- **Read**: Tests and operators inspect redacted log lines and `ResourceSnapshot` counts after execution teardown.
- **Change**: Runtime appends redacted log entries up to `max_diagnostic_bytes` and updates counters on acquire and release.
- **Remove**: Reclaimed with the execution handle after inspection.

| Model and field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| `DiagnosticLog.entries` | Redacted diagnostic records | `Vec<String>` | Yes | Empty `Vec` | Redact secrets, headers, and query params before append |
| `DiagnosticLog.total_bytes` | Current byte footprint | `usize` (`<= max_diagnostic_bytes`) | Yes | `0` | Enforce cap or emit `ResourceLimit` on overflow |
| `DiagnosticLog.max_bytes` | Configured byte limit | `usize` (from `ExecutionLimits`) | Yes | `65_536` | Must be `> 0` |
| `ResourceSnapshot.active_executions` | Running execution count | `usize` | Yes | `0` | Must return to `0` on terminal teardown |
| `ResourceSnapshot.open_network_handles` | In-flight HTTP request count | `usize` | Yes | `0` | Must return to `0` on terminal teardown |
| `ResourceSnapshot.active_timers` | Active deadline and idle timers | `usize` | Yes | `0` | Must return to `0` on terminal teardown |
| `ResourceSnapshot.stream_closed` | Stream closure flag | `bool` | Yes | `false` | Must become `true` on terminal teardown |
| `ResourceSnapshot.isolate_reclaimed` | Isolate or worker cleanup flag | `bool` | Yes | `false` | Must become `true` on terminal teardown |

- **Valid example**: After cancellation, `ResourceSnapshot` reports `active_executions: 0`, `open_network_handles: 0`, `active_timers: 0`, `stream_closed: true`, `isolate_reclaimed: true`.
- **Rejected example**: Appending unredacted `Authorization: Bearer secret-token` fails the invariant and must store `Authorization: <redacted>`.

## Relationships and model diagram

```mermaid
erDiagram
    ProviderConfig ||--o{ AllowedHost : permits
    ProviderConfig ||--|| PermissionProfile : owns
    ProviderConfig ||--o{ ExecutionRequest : validates
    ExecutionRequest ||--|| AuthMode : carries
    ExecutionRequest ||--|| ExecutionLimits : carries
    ExecutionRequest ||--|| ExecutionState : initializes
    ExecutionState ||--o{ StreamEvent : emits
    ExecutionState ||--o| StructuredError : terminates_with
    ExecutionState ||--|| DiagnosticLog : records
    ExecutionState ||--|| ResourceSnapshot : tracks
```

*Each provider execution binds one immutable snapshot of `PermissionProfile`, one `AuthMode`, one `ExecutionLimits`, ordered `StreamEvent` items, optional `StructuredError`, `DiagnosticLog`, and `ResourceSnapshot`.*

## State transitions

```mermaid
stateDiagram-v2
    [*] --> Pending : Valid request starts execution
    Pending --> Streaming : First non-completion event queued
    Pending --> Completed : Immediate completion queued
    Pending --> Failed : Failure or exit without completion
    Pending --> Cancelled : Caller cancel or consumer drop
    Pending --> TimedOut : Deadline or idle timeout expires
    Streaming --> Completed : Completion drains queued events
    Streaming --> Failed : Failure drains queued events
    Streaming --> Cancelled : Cancel drops unread buffer
    Streaming --> TimedOut : Timeout drops unread buffer
    Completed --> Completed : Late writes dropped
    Failed --> Failed : Late writes dropped
    Cancelled --> Cancelled : Repeat cancel ignored
    TimedOut --> TimedOut : Repeat cancel ignored
```

*First-terminal-state arbitration commits one terminal state atomically, drains prior events on `Completed` or `Failed`, drops buffers on `Cancelled` or `TimedOut`, and keeps terminal states permanent.*

## Compatibility requirements

- Adding a new `AuthModeKind` or `ErrorCategory` variant in future stories requires explicit matching in `foundation_ai` routers without breaking existing variants.
- Adding new fields to `ExecutionLimits` must keep `ExecutionLimits::default()` backward compatible through builder methods.
- `StreamEventPayload` serialization must stay identical between native `#[op2]` messages and `wasm-bindgen` edge messages.

## Owner approval

- **Reviewed feature revision**: `ac6704b035c53a317ddfc174f0355efcc6c58fd22277ac305231bf596710c1b5` ([the runtime feature](../../features/01-js-provider-runtime.md))
- **Decision**: Approved by owner
- **Approval quote**: `"Approved, just build the providers and test it properly"`
- **Session identifier**: `bf40b5cc-a465-4b0e-be36-168790bad0d7`
