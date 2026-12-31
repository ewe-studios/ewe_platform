---
status: completed
completed: 2026-12-31
---

# Run JavaScript provider adapters safely

## Product goals

- [North star](../../GOAL.md#north-star)
- [What we want](../../GOAL.md#what-we-want)
- [Hard compliance rules](../../GOAL.md#hard-compliance-rules)

## Context

The Artificial Intelligence (AI) platform runs official model vendor Software Development Kit (SDK) adapters inside an isolated JavaScript (JS) provider runtime.
Each provider adapter executes inside either a native host environment or an edge worker environment.
Callers submit execution requests with an explicit authentication mode and positive runtime limits, then read streamed events as they arrive.
Each provider defines allowed authentication modes, explicit environment key-value bindings, and a deny-by-default permission profile.
Story 01 defines runtime execution, isolation, streaming, backpressure, structured error mapping, cancellation, timeout handling, and cross-environment parity.
Story 01 has no visual user interface (UI) and requires no `design/` directory.

## Rust runtime

Valtron

## Owner's outcome

As an AI platform developer, I want a deny-by-default JS provider runtime that enforces explicit authentication modes and per-provider permissions.
I can then run official vendor SDK adapters safely across native hosts and edge workers with isolated executions and clean error mapping.

## Start

The JS provider runtime is ready.
A provider configuration defines allowed explicit authentication modes, explicit environment bindings, and a permission profile for network hosts.
A caller holds an execution request with valid bounded limits and an explicit authentication mode for that provider.

## Behaviours

- B1: A caller starts an isolated provider execution with an allowed explicit authentication mode and receives a contiguous ordered event stream.
- B2: The runtime rejects invalid requests, out-of-bounds limits, unknown providers, missing authentication, and disallowed or malformed credentials before starting the adapter.
- B3: The runtime blocks all reads against local command line interface (CLI) credential stores, keychains, and ambient operating system (OS) environment variables.
- B4: The runtime restricts each execution to an immutable snapshot of declared Hypertext Transfer Protocol Secure (HTTPS) hosts and explicit environment bindings.
- B5: The runtime blocks undeclared hosts, unsafe redirects, files, subprocesses, sockets, Foreign Function Interface (FFI), persistent storage, shared memory, and dynamic code evaluation.
- B6: The runtime delivers events in contiguous zero-based order through a bounded queue and drains prior queued events before completion or failure.
- B7: The runtime maps failures into eleven structured categories and redacts secrets from errors, logs, and stream event payloads and metadata.
- B8: A caller cancels a pending or streaming execution to preempt work, drop unread buffered events, emit cancellation, and release resources.
- B9: The runtime stops an execution on deadline or idle-chunk timeout, drops unread buffered events, emits timeout, and releases resources.
- B10: Native host and edge worker environments enforce identical rules, except edge platforms terminate synchronous Central Processing Unit (CPU) loops via platform limits.

## Examples

### Example: Stream incremental events with an explicit authentication mode

I configure a provider with allowed authentication modes, one declared HTTPS host, and one explicit environment binding.
I submit a valid execution request using an explicit application programming interface (API) key mode.
The runtime delivers text chunks, tool call events, usage updates, and completion in zero-based order before the response ends.

#### Narratives

1. I register a provider with explicit authentication modes, explicit environment bindings, and an isolated permission profile.
2. I submit an execution request with valid positive limits and an explicit API key credential.
3. The runtime snapshots the profile and starts an isolated adapter execution.
4. The runtime delivers each text chunk, tool call, usage update, and completion in contiguous order.

#### Activities

- Configure provider: I register allowed authentication modes, declared HTTPS hosts, and explicit environment key-value bindings.
- Execute request: I submit a valid execution request with an explicit API key mode.
- Stream output: I read contiguous zero-based events as they arrive before completion.

### Example: Reject invalid limits, missing authentication, and local credential reads

Local CLI credential files, OS keychains, and ambient OS environment tokens exist on the machine.
The runtime rejects invalid limits or missing authentication before starting any adapter.
If a running adapter tries to read local CLI credential stores, keychains, or ambient OS environment variables, the runtime blocks it.

#### Narratives

1. I submit a request with an idle-chunk timeout above the total deadline or missing authentication.
2. The runtime rejects the request before creating an active execution.
3. Next, I start an execution with a valid explicit API key.
4. The running adapter tries to read a local CLI credential file or ambient OS variable.
5. The runtime blocks the read immediately with a permission denial error.

#### Activities

- Validate pre-start: The runtime rejects invalid limits and missing or disallowed authentication before adapter launch.
- Enforce runtime compliance: The runtime blocks local CLI stores, keychains, and ambient OS environment reads with permission denial.

### Example: Block undeclared hosts, unsafe redirects, and forbidden capabilities

I run an adapter for a configured provider whose permission profile allows only canonical declared HTTPS hosts.
The adapter tries to call an undeclared host, follow a Domain Name System (DNS) rebinding address, or use persistent storage.
The runtime blocks every forbidden action with a permission denial and strips sensitive headers across cross-origin redirects.

#### Narratives

1. I start an execution under an isolated provider permission profile.
2. The adapter targets an undeclared host, private Internet Protocol (IP) address, local file, or persistent storage.
3. The runtime blocks the forbidden operation immediately.
4. The runtime emits a permission denial error after queued prior events drain and releases resources.

#### Activities

- Enforce sandbox: The runtime enforces deny-by-default isolation on network calls, DNS resolution, redirects, storage, files, and dynamic code.
- Report denial: The runtime strips sensitive cross-origin redirect headers and reports permission denials cleanly.

### Example: Map a rate limit error without exposing secrets

I submit an execution request using a secret credential, and the provider returns a rate limit with a retry delay.
The runtime emits a rate limit error in whole milliseconds and redacts secrets from errors, logs, and stream events.

#### Narratives

1. I submit an execution request with a secret credential value.
2. The provider returns a rate limit response with a retry delay.
3. The runtime maps the failure to a rate limit error in whole milliseconds.
4. Errors, diagnostic logs, and stream events contain zero secret values above the length threshold.

#### Activities

- Map error: The runtime maps failures to eleven structured categories without consuming a stream sequence number.
- Redact secrets: The runtime strips raw, encoded, and escaped secrets from errors, diagnostic logs, and stream events.

### Example: Cancel an active stream and drop buffered events

I start an execution and read the first text chunk while more chunks wait in the bounded queue.
I cancel the execution before completion.
The runtime preempts native CPU work or aborts edge async work, drops unread buffered events, emits cancellation, and releases resources.

#### Narratives

1. I start an execution and read the initial text chunk.
2. I cancel the active execution while buffered chunks remain unread.
3. The runtime stops the adapter and drops every unread buffered event.
4. The runtime emits a cancellation error and releases all execution resources.

#### Activities

- Cancel execution: I cancel the execution in pending or streaming state.
- Clean up runtime: The runtime stops adapter work, drops buffered events, clears timers, and aborts network handles.

### Example: Time out a stalled execution and release runtime resources

I start an execution with valid total deadline and idle-chunk timeout limits.
While backpressure pauses adapter emission, the idle-chunk timer pauses while the total deadline keeps running.
When either timeout expires, the runtime stops work, drops buffered events, emits a timeout error, and releases resources.

#### Narratives

1. I start an execution with valid total deadline and idle-chunk timeout limits.
2. The adapter loops or stalls until a timeout limit expires.
3. The runtime stops the adapter and drops any unread buffered events.
4. The runtime emits a timeout error and releases all execution resources.

#### Activities

- Enforce timeout: The runtime detects an expired total deadline or active idle-chunk timeout.
- Clean up runtime: The runtime stops adapter work, clears timers, aborts network handles, and closes the stream.

## Entities and aggregates

- **Execution request**: Holds provider identifier, explicit authentication mode, bounded payload, total deadline, idle-chunk timeout, and queue capacity.
- **Authentication mode**: Declares an explicit API key, bearer token, or cloud credentials (secret access key, session token, or private key).
- **Permission profile**: Declares canonical HTTPS hosts with host and port matching plus explicit environment bindings while denying all other capabilities.
- **Stream event**: Represents one incremental text chunk, tool call, usage update, or completion with sequence number and optional secret-free metadata.
- **Structured error**: Represents one sanitized failure across eleven typed categories without consuming a stream sequence number.
- **Diagnostic log**: Captures secret-redacted adapter console and runtime diagnostic entries within a configurable byte cap.
- **Provider execution** (aggregate): Coordinates pre-start validation, profile snapshot, isolated runtime state, bounded streaming, terminal arbitration, and full resource cleanup.

## End

A completed execution drains queued prior events before delivering completion and tears down timers, background tasks, and network handles.
A failed execution drains queued prior events before emitting one sanitized error through a reserved slot, then releases all resources.
A cancelled or timed-out execution drops unread buffered events immediately, emits its terminal error, and releases all runtime resources.

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | research-approval | during-writing | Every research note has the owner's approval. |
| 02 | 01-js-provider-runtime-feature | after-feature | Scenarios, laws, and invariants cover all Story 01 domain requirements. |
| 03 | 01-js-provider-runtime-story | after-story | Both native host and edge worker pass all Story 01 acceptance checks. |

## Authority and boundaries

- This story owns the JS provider runtime contract, explicit authentication enforcement, deny-by-default permission isolation, and per-execution state isolation.
- This story also owns bounded streaming, secret redaction, terminal arbitration, cancellation, timeout cleanup, and cross-environment parity within edge CPU-limit bounds.
- This story does not own individual model vendor adapter implementations, CLI coding harness execution, remote agent delegation, or multi-layer routing presets.
- Story 01 has no visual user interface (UI) and requires no `design/` directory.
