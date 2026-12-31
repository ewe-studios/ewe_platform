# Feature: Execute isolated JavaScript provider adapters

## Context

The Artificial Intelligence (AI) platform uses a JavaScript (JS) provider runtime to run official Software Development Kit (SDK) adapters.
A caller submits an execution request with positive bounded limits and an explicit authentication mode for a configured provider.
Each provider owns an allowed authentication mode set, explicit environment key-value bindings, and a deny-by-default Hypertext Transfer Protocol Secure (HTTPS) permission profile.
The runtime executes each request in complete isolation across native host and edge worker environments.
Edge worker bridges mediate all network fetch calls and environment reads against the active permission profile.
The runtime streams ordered events through a bounded queue, redacts secrets everywhere, and maps failures into structured errors.

## Scenarios

```gherkin
Feature: Execute isolated JavaScript provider adapters

  Rule: Every execution validates the request, provider configuration, and explicit authentication mode before starting the adapter

    Scenario: Valid explicit authentication mode starts an execution
      Given a configured provider is ready in the JS provider runtime
      And the caller holds an allowed application programming interface (API) key, bearer token, or cloud credentials
      When the caller starts a provider execution
      Then the runtime creates an active execution and opens an ordered stream

    Scenario: Unknown provider rejects before creating an active execution
      Given the request names an unregistered provider identifier
      When the caller starts a provider execution
      Then the runtime rejects the request with an unknown provider error
      And the runtime creates zero active executions

    Scenario: Zero, negative, or oversized total deadline rejects before starting
      Given the caller sets a zero, negative, or above-bound total execution deadline
      When the caller starts a provider execution
      Then the runtime rejects the request with an invalid request error
      And the runtime creates zero active executions

    Scenario: Invalid idle-chunk timeout rejects before starting
      Given the caller sets a zero, negative, above-bound, or above-deadline idle-chunk timeout
      When the caller starts a provider execution
      Then the runtime rejects the request with an invalid request error
      And the runtime creates zero active executions

    Scenario: Invalid event queue capacity or oversized payload rejects before starting
      Given the caller sets an invalid queue capacity or oversized input payload
      When the caller starts a provider execution
      Then the runtime rejects the request with an invalid request error
      And the runtime creates zero active executions

    Scenario: Missing authentication mode rejects before starting
      Given the caller supplies no authentication mode
      When the caller starts a provider execution
      Then the runtime rejects the request with an authentication error
      And the runtime creates zero active executions

    Scenario: Disallowed or malformed authentication mode rejects before starting
      Given the caller supplies a disallowed mode or empty credential or cloud key field
      When the caller starts a provider execution
      Then the runtime rejects the request with an authentication error
      And the runtime creates zero active executions

  Rule: The runtime never reads local command line interface credential stores, keychains, or ambient environment variables

    Scenario: Missing authentication ignores local command line interface credential stores
      Given local command line interface (CLI) credential stores and keychains exist on the machine
      And the caller supplies no explicit authentication mode
      When the caller starts a provider execution
      Then the runtime rejects the request with an authentication error
      And the runtime reads zero local CLI credential files or keychains

    Scenario: Execution reads only explicit provider environment bindings and never ambient environment
      Given ambient operating system (OS) environment variables contain unrelated tokens
      And an active execution runs with explicit provider environment bindings
      When the adapter reads an ambient OS variable name
      Then the runtime blocks the read and emits a permission denial error

    Scenario: Running adapter reading local CLI store or keychain fails with permission denial
      Given an active execution runs with a valid explicit authentication mode
      When the adapter tries to read a local CLI credential store or OS keychain
      Then the runtime blocks the read and emits a permission denial error

  Rule: Every provider execution runs in a deny-by-default sandbox restricted to its immutable permission profile

    Scenario: Declared secure host and explicit environment binding succeed
      Given the caller starts an execution with an allowed explicit authentication mode
      When the adapter reads the explicit environment binding and calls the declared HTTPS host
      Then the runtime permits both operations and streams the response

    Scenario: Undeclared network host fails with permission denial
      Given the caller starts an execution with an allowed explicit authentication mode
      When the adapter calls an undeclared network host
      Then the runtime blocks the call and emits a permission denial error

    Scenario: Plain insecure host without loopback opt-in fails with permission denial
      Given the caller starts an execution without explicit local loopback test opt-in
      When the adapter calls a plain Hypertext Transfer Protocol (HTTP) endpoint
      Then the runtime blocks the call and emits a permission denial error

    Scenario: Canonical host check normalizes case and international domain names and rejects userinfo or wrong ports
      Given the profile allows a canonical Internationalized Domain Name (IDN) HTTPS host on default port
      When the adapter calls a Uniform Resource Locator (URL) with userinfo or a different port
      Then the runtime blocks the call and emits a permission denial error

    Scenario: Wildcard or private Internet Protocol host fails with permission denial
      Given the caller configures or targets a wildcard host or private Internet Protocol (IP) host
      When the adapter calls that target host
      Then the runtime blocks the call and emits a permission denial error

    Scenario: Native host rejects resolved private, loopback, link-local, or metadata addresses
      Given a declared host name resolves at connect time via Domain Name System (DNS)
      When resolution yields a private, loopback, link-local, or cloud metadata IP without loopback opt-in
      Then the native host blocks the connection and emits a permission denial error

    Scenario: Redirect to undeclared or private host fails with permission denial
      Given the declared HTTPS host responds with a redirect to an undeclared or private host
      When the runtime checks the redirect hop against the active permission profile
      Then the runtime blocks the redirect and emits a permission denial error

    Scenario: Cross-origin redirect between declared HTTPS hosts strips sensitive headers
      Given a provider profile declares two distinct HTTPS origins
      When the first declared host redirects to the second declared host
      Then the runtime strips sensitive headers before sending the redirected request

    Scenario: Exceeding maximum redirect hops fails with network transport error
      Given a declared HTTPS host chains redirects past the configured hop limit
      When the runtime tracks the redirect hop count
      Then the runtime aborts the chain and emits a network transport error

    Scenario: Undeclared environment variable fails with permission denial
      Given the caller starts an execution with an allowed explicit authentication mode
      When the adapter reads an undeclared environment variable
      Then the runtime blocks the read and emits a permission denial error

    Scenario: Filesystem operations fail with permission denial
      Given the caller starts an execution with an allowed explicit authentication mode
      When the adapter attempts a filesystem read, write, delete, or metadata lookup
      Then the runtime blocks the operation and emits a permission denial error

    Scenario: Forbidden process, native, and socket capabilities fail with permission denial
      Given the caller starts an execution with an allowed explicit authentication mode
      When the adapter invokes a subprocess, socket, Foreign Function Interface (FFI), system query, or process exit
      Then the runtime blocks the capability and emits a permission denial error

    Scenario: Forbidden storage, shared memory, worker, and dynamic code capabilities fail with permission denial
      Given the caller starts an execution with an allowed explicit authentication mode
      When the adapter uses persistent storage, shared memory, Web Workers, dynamic code evaluation, or remote imports
      Then the runtime blocks the capability and emits a permission denial error

    Scenario: One provider cannot access another provider host or environment binding
      Given a second provider owns its own distinct host and explicit environment binding
      And the caller starts an execution for the first configured provider
      When the first adapter targets the second provider host or environment binding
      Then the runtime blocks the access and emits a permission denial error

    Scenario: Updating a permission profile does not alter active executions
      Given an active execution runs with a snapshotted permission profile
      When the provider configuration changes its allowed hosts after execution starts
      Then the active execution keeps its original snapshotted permission profile

  Rule: Each execution keeps isolated mutable state, timers, credentials, and an unforgeable stream handle

    Scenario: Concurrent and sequential executions share zero mutable state or timers
      Given two executions run concurrently or sequentially on the same provider
      When the first execution sets global adapter state, timers, and credentials
      Then the second execution sees zero global state, timers, or credentials from the first

    Scenario: Execution cannot forge or hijack another execution stream handle
      Given two executions run concurrently with separate stream handles
      When one adapter tries to emit onto or forge another execution stream handle
      Then the runtime rejects the emission and protects the target stream

  Rule: The runtime delivers stream events in contiguous zero-based order with deterministic backpressure

    Scenario: Caller receives text chunks and tool calls before completion arrives
      Given the caller starts an execution with an allowed explicit authentication mode
      When the adapter emits a text chunk and a tool call before completion
      Then the caller receives both events before completion arrives

    Scenario: Stream assigns contiguous zero-based sequence numbers across event types
      Given the caller starts an execution with an allowed explicit authentication mode
      When the adapter emits text, tool call, usage update, and completion events
      Then the caller receives contiguous sequence numbers starting at zero with zero gaps

    Scenario: Full bounded queue suspends emission and pauses idle-chunk timer while deadline runs
      Given an execution runs with a full bounded queue while the consumer pauses reading
      When the adapter attempts another emission during backpressure
      Then the runtime suspends emission and pauses the idle-chunk timer while total deadline runs

  Rule: A terminal execution state never emits more events, accepts post-terminal emissions, or reopens

    Scenario: Pending execution transitions directly to completed on immediate completion event
      Given an execution is in the pending state with zero prior chunks
      When the adapter emits a valid completion event
      Then the runtime transitions directly to completed and delivers the completion event

    Scenario: Completed execution reports end of stream and delivers zero further events
      Given an execution reaches the completed state and drains all events
      When the caller reads from the stream again
      Then the stream reports end of stream and delivers zero events

    Scenario: Failed, cancelled, and timed out executions deliver zero events on subsequent reads
      Given an execution reaches the failed, cancelled, or timed out state after terminal delivery
      When the caller reads from the stream again
      Then the stream delivers zero events after that terminal outcome

    Scenario: Post-terminal emissions and rejections drop without mutating terminal state
      Given an execution already holds a completed, failed, cancelled, or timed out state
      When the adapter emits an event or throws a late rejection
      Then the runtime drops it after teardown and preserves the terminal state

  Rule: First-terminal-state arbitration stops new emissions, drains queued prior events on completion or failure, drops buffers on cancel or timeout, and releases all resources

    Scenario: Completion and failure stop new emissions while draining already-queued prior events via reserved terminal slot
      Given an active execution has unread queued events in a full bounded queue
      When the adapter finishes with completion or fails with an error
      Then the runtime blocks new emissions, drains queued events in order, and delivers the terminal item

    Scenario: Native host preempts synchronous work and async tasks on cancel and drops buffers
      Given an execution runs in pending or streaming state on a native host with unread buffered events
      When the caller cancels that execution during a Central Processing Unit (CPU) loop or async task
      Then the runtime preempts execution, drops unread buffered events, and emits a cancellation error
      And the runtime leaves zero active executions, clears timers, aborts network handles, and closes the stream

    Scenario: Native host preempts synchronous work and async tasks on timeout and drops buffers
      Given an execution runs on a native host with unread buffered events
      When the total execution deadline or idle-chunk timeout expires during a CPU loop or async task
      Then the runtime preempts execution, drops unread buffered events, and emits a timeout error
      And the runtime leaves zero active executions, clears timers, aborts network handles, and closes the stream

    Scenario: Edge worker cancels or times out asynchronous work cooperatively via host abort signals
      Given an active execution waits on asynchronous work inside an edge worker
      When the caller cancels the execution or an asynchronous timeout expires
      Then the runtime fires the abort signal, drops buffered events, emits the terminal error, and releases resources

    Scenario: Dropping the stream consumer triggers cancellation and releases resources
      Given an active execution streams events to a consumer
      When the consumer drops or closes the stream before completion
      Then the runtime cancels the execution and releases all timers, network handles, and runtime resources

    Scenario: Simultaneous completion and cancellation settle atomically with one winner
      Given an active execution finishes while the caller sends a cancellation
      When both terminal transitions race
      Then the runtime commits exactly one terminal state and releases all runtime resources

    Scenario: Completion and failure release all execution resources after drain
      Given an execution reaches the completed or failed state and drains queued events
      When teardown finishes
      Then the runtime leaves zero active executions, clears timers, stops background tasks, aborts network handles, and closes the stream

  Rule: Cancelling any execution already in a terminal state changes nothing

    Scenario: Cancelling a cancelled execution changes nothing
      Given the runtime holds an execution in the cancelled state
      When the caller cancels that execution again
      Then the runtime keeps the cancelled state and emits zero new events

    Scenario: Cancelling a completed, failed, or timed out execution changes nothing
      Given the runtime holds an execution in the completed, failed, or timed out state
      When the caller cancels that execution
      Then the runtime preserves the original terminal state and emits zero new events

  Rule: Every failure maps to its defined structured error category without consuming a stream sequence number

    Scenario: Provider authentication failure maps to an authentication error
      Given the caller starts an execution with an allowed explicit authentication mode
      When the provider rejects the credential
      Then the runtime emits an authentication error without consuming a sequence number

    Scenario: Rate limit with valid delay maps to a rate limit error in whole milliseconds
      Given the caller starts an execution with an allowed explicit authentication mode
      When the provider returns a rate limit with a positive retry delay
      Then the runtime emits a rate limit error carrying that delay in whole milliseconds

    Scenario: Rate limit with absent or malformed delay omits the retry delay
      Given the caller starts an execution with an allowed explicit authentication mode
      When the provider returns a rate limit with no delay or a negative or malformed delay
      Then the runtime emits a rate limit error without a retry delay

    Scenario: Network transport and upstream provider faults map to their structured categories
      Given the caller starts an execution with an allowed explicit authentication mode
      When a network transport failure or upstream provider failure occurs
      Then the runtime emits a network transport error or upstream provider error accordingly

    Scenario: Adapter protocol violations and unhandled rejections map to adapter runtime error
      Given the caller starts an execution with an allowed explicit authentication mode
      When the adapter exits without completion, emits a malformed or oversized event, or leaves an unhandled rejection
      Then the runtime transitions to failed and emits an adapter runtime error

    Scenario: Runtime resource exhaustion maps to a resource limit error
      Given the caller starts an execution with an allowed explicit authentication mode
      When the execution exceeds runtime memory, diagnostic log cap, or execution resource limits
      Then the runtime transitions to failed and emits a resource limit error

    Scenario: Mid-stream failure preserves prior ordered events before the terminal error
      Given an active execution delivers two ordered text chunks with sequences zero and one
      When an adapter runtime error occurs before completion
      Then the caller receives sequences zero and one before receiving the adapter runtime error

  Rule: The runtime redacts configured secrets, sensitive headers, and sensitive query parameters from structured errors, diagnostic logs, and stream events

    Scenario: Structured errors redact raw, encoded, and escaped secrets plus sensitive headers and query parameters
      Given an execution uses explicit credentials, explicit environment secrets, sensitive headers, and sensitive query parameters
      When any structured error occurs with raw, encoded, escaped, or named sensitive header or parameter values
      Then the emitted structured error text redacts every secret and sensitive header or query value

    Scenario: Captured diagnostic logs redact secrets, sensitive headers, and sensitive query parameters
      Given an active execution logs secret credentials, sensitive headers, or sensitive query parameters
      When the runtime captures diagnostic log output within the byte cap
      Then the diagnostic log redacts every configured secret, sensitive header, and sensitive query parameter

    Scenario: Stream event payloads and metadata redact secrets while preserving short unrelated text
      Given an execution uses a secret credential and a configured minimum secret length threshold
      When the adapter emits a stream event containing the secret and short unrelated text below that threshold
      Then the delivered event payload and metadata redact the secret and leave the short text intact

  Rule: Native host and edge worker environments enforce identical permissions, stream ordering, and error categories, except edge synchronous CPU termination

    Scenario: Native host and edge worker emit identical ordered stream events
      Given the same adapter runs in a native host environment and an edge worker environment
      When both environments execute the same valid request
      Then both environments deliver identical zero-based stream event sequences

    Scenario: Native host and edge worker map unsupported capabilities to permission denial
      Given the same adapter runs in a native host environment and an edge worker environment
      When the adapter attempts a filesystem read, subprocess launch, persistent storage, or undeclared network call
      Then both environments block the operation and emit a permission denial error

    Scenario: Native host and edge worker map identical error categories without secrets
      Given the same adapter runs in a native host environment and an edge worker environment
      When both environments hit the same failure condition
      Then both environments emit identical structured error categories with zero secret values

    Scenario: Edge platform CPU limits terminate synchronous infinite loops as the sole platform boundary
      Given a synchronous CPU infinite loop runs inside an edge worker environment
      When the edge platform CPU execution limit expires
      Then the edge platform terminates the isolate rather than the runtime preempting synchronously
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Configure provider | Entity | Caller registers a provider with allowed authentication modes, explicit environment bindings, and a permission profile. | Stores isolated provider rules denying undeclared hosts and forbidden capabilities. |
| Start provider execution | Behaviour | Caller submits an execution request with an explicit authentication mode and valid bounded limits. | Validates inputs, snapshots provider config, launches an isolated adapter, and opens a stream. |
| Emit stream event | Entity | Adapter emits a text chunk, tool call, usage update, or completion. | Assigns the next zero-based sequence or suspends while the bounded queue is full. |
| Read stream event | Entity | Caller requests the next item from an execution stream. | Delivers the next ordered event, completion, or terminal structured error. |
| Map execution error | Entity | Validation, permission check, provider, or adapter hits a failure condition. | Redacts secrets, maps one of eleven error categories, and schedules teardown after drain. |
| Cancel provider execution | Behaviour | Caller cancels an execution or closes the stream consumer. | Stops adapter work, drops unread buffered events, emits `cancellation`, and releases resources. |
| Timeout provider execution | Behaviour | Total execution deadline or active idle-chunk timeout expires. | Stops adapter work, drops unread buffered events, emits `timeout`, and releases resources. |
| Record diagnostic log | Entity | Adapter writes console or diagnostic output during execution. | Redacts configured secrets and appends bounded entries to the diagnostic log. |

## Scope

### Inside

- Execution request validation including positive bounded total deadline, idle-chunk timeout (at most total deadline), queue capacity, and payload size.
- Closed explicit authentication mode taxonomy (`api key`, `bearer token`, `cloud credentials` with named secret fields) and per-provider authentication allowlists.
- Explicit key-value provider environment bindings and complete blocking of local CLI credential stores, keychains, and ambient OS environment variables.
- Deny-by-default sandbox blocking filesystems, subprocesses, sockets, FFI, system info, Web Workers, persistent storage, shared memory, dynamic code evaluation, remote imports, and process exit.
- Immutable profile snapshots and canonical host matching using lowercase, IDN normalization, no userinfo, and host plus port checks.
- Connect-time DNS IP validation, explicit loopback opt-in, cross-origin sensitive header stripping, and configurable redirect hop limits.
- Complete per-execution isolation of mutable state, timers, credentials, and unforgeable stream handles.
- Bounded event queue with deterministic backpressure (pausing idle-chunk timer while total deadline runs), reserved terminal slot, and consumer-drop cancellation.
- Atomic first-terminal arbitration, queued event drain on `completed` or `failed`, and immediate buffer drop on `cancelled` or `timed out`.
- Native CPU preemption, cooperative edge abort signals, and full resource teardown across every terminal state.
- Eleven structured error categories, secret redaction (raw, URL-encoded, Base64-encoded, escaped, named headers/query params with min-length threshold) across errors, bounded diagnostic logs, and stream events.
- Native and edge parity for permissions, streaming, and errors, with edge platform CPU-limit termination documented for synchronous CPU infinite loops.

### Outside

- Vendor-specific request and response payload adapters for individual model vendors (owned by vendor adapter story).
- Local CLI coding harness process execution (owned by harness provider story).
- Remote agent discovery and task delegation (owned by remote agent story).
- Multi-layer provider selection and routing helpers (owned by routing story).
- Visual user interface (UI) components and layouts (not part of this story).

### Execution state transitions

| Current state | Event or trigger | Next state | Observable outcome |
| --- | --- | --- | --- |
| Pre-start | Invalid limits, unknown provider, or invalid authentication | None | Rejects request with `invalid request`, `unknown provider`, or `authentication`. |
| `pending` | First non-completion stream event arrives | `streaming` | Enqueues sequence `0` onto the bounded stream. |
| `pending` | Adapter emits valid completion event | `completed` | Enqueues completion via reserved slot, stops new emissions, runs teardown, closes stream. |
| `pending` | Caller cancels or consumer drops stream | `cancelled` | Stops adapter, drops queue, emits `cancellation`, releases all resources. |
| `pending` | Total deadline or idle-chunk timeout expires | `timed out` | Stops adapter, drops queue, emits `timeout`, releases all resources. |
| `pending` | Failure or adapter exit without completion | `failed` | Emits structured error via reserved slot, runs teardown, releases resources. |
| `streaming` | Adapter emits valid completion event | `completed` | Blocks new emissions, drains queued prior events, delivers completion, releases resources. |
| `streaming` | Caller cancels or consumer drops stream | `cancelled` | Stops adapter, drops unread buffered events, emits `cancellation`, releases resources. |
| `streaming` | Total deadline or active idle-chunk timeout expires | `timed out` | Stops adapter, drops unread buffered events, emits `timeout`, releases resources. |
| `streaming` | Failure, malformed event, or exit without completion | `failed` | Blocks new emissions, drains queued prior events, emits terminal error via reserved slot, releases resources. |
| `completed`, `failed`, `cancelled`, `timed out` | Post-terminal emission, late rejection, or duplicate cancel | Unchanged | Drops late emission or rejection after teardown and preserves the terminal state. |

### One writer per entity

| Entity | Single writer |
| --- | --- |
| Permission profile | Provider configuration registry |
| Authentication mode | Caller before submission; frozen once submitted |
| Execution request | Caller before submission; frozen once submitted |
| Provider execution | JS provider runtime |
| Stream event | JS provider runtime |
| Structured error | JS provider runtime |
| Diagnostic log | JS provider runtime |

### Glossary

- **Authentication mode**: An explicit `api key`, `bearer token`, or `cloud credentials` configuration with non-empty secret fields.
- **Permission profile**: A deny-by-default per-provider allowlist of canonical HTTPS hosts and explicit environment key-value bindings.
- **Provider execution**: One isolated adapter run with an immutable profile snapshot, isolated timers, and an unforgeable stream handle.
- **Stream event**: One incremental chunk, tool call, usage update, or completion with sequence number and optional metadata.
- **Structured error**: One sanitized error across eleven typed categories that consumes no stream sequence number.
- **Diagnostic log**: Bounded, secret-redacted console and runtime diagnostic records owned exclusively by the JS provider runtime.
- **Sensitive headers and parameters**: Headers (`Authorization`, `Proxy-Authorization`, `Cookie`, `x-api-key`, `api-key`) and named secret query parameters.
- **Native host**: An operating system process running the embedded JS provider runtime with synchronous CPU preemption.
- **Edge worker**: A hosted isolate environment mediating fetch and environment reads with cooperative abort and platform CPU limits.

### Data models

| Model | Data and rules | Who controls it |
| --- | --- | --- |
| Execution request | Holds provider identifier, authentication mode, bounded payload, positive total deadline, idle-chunk timeout (at most deadline), and queue capacity within configurable upper bounds; uses runtime defaults when omitted. | Caller before submission |
| Authentication mode | Closed set (`api key`, `bearer token`, `cloud credentials` with secret access key, session token, or private key); rejects empty, malformed, or local CLI modes. | Caller |
| Permission profile | Immutable snapshot listing zero or more canonical HTTPS hosts (lowercase, IDN, no userinfo, host plus port, max redirect hops) and explicit environment bindings; blocks wildcards, private/DNS-rebound IPs, and ambient OS variables. | Provider configuration |
| Provider execution | Tracks six states (`pending`, `streaming`, `completed`, `failed`, `cancelled`, `timed out`), sequence counter, isolated state, paused-on-backpressure idle timer, and unforgeable handle. | JS provider runtime |
| Stream event | Carries contiguous zero-based sequence number, payload (`text chunk`, `tool call`, `usage update`, or `completion`), and optional metadata; redacts secrets above minimum length threshold. | JS provider runtime |
| Structured error | Closed set of eleven categories (`invalid request`, `unknown provider`, `authentication`, `permission denial`, `rate limit`, `network transport`, `upstream provider`, `adapter runtime`, `resource limit`, `timeout`, `cancellation`); `rate limit` carries optional whole-millisecond delay; uses reserved terminal slot. | JS provider runtime |
| Diagnostic log | Holds adapter console and runtime log lines within a configurable byte cap; redacts configured secrets, sensitive headers, and sensitive query parameters. | JS provider runtime |

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Ordering | Every execution validates the request, provider configuration, and explicit authentication mode before starting the adapter. |
| L2 | Bound | The runtime never reads local command line interface credential stores, keychains, or ambient environment variables. |
| L3 | Bound | Every provider execution runs in a deny-by-default sandbox restricted to its immutable permission profile. |
| L4 | Bound | Each execution keeps isolated mutable state, timers, credentials, and an unforgeable stream handle. |
| L5 | Ordering | The runtime delivers stream events in contiguous zero-based order with deterministic backpressure. |
| L6 | Monotone | A terminal execution state never emits more events, accepts post-terminal emissions, or reopens. |
| L7 | Atomicity | First-terminal-state arbitration stops new emissions, drains queued prior events on completion or failure, drops buffers on cancel or timeout, and releases all resources. |
| L8 | Idempotence | Cancelling any execution already in a terminal state changes nothing. |
| L9 | Bound | Every failure maps to its defined structured error category without consuming a stream sequence number. |
| L10 | Bound | The runtime redacts configured secrets, sensitive headers, and sensitive query parameters from structured errors, diagnostic logs, and stream events. |
| L11 | Linkage | Native host and edge worker environments enforce identical permissions, stream ordering, and error categories, except edge synchronous CPU termination. |

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | No adapter starts without valid bounded limits, a known provider, and an allowed explicit authentication mode. |
| I2 | No execution accesses local CLI stores, keychains, ambient OS variables, filesystems, undeclared hosts, unsafe redirects, DNS-rebound private IPs, or forbidden capabilities. |
| I3 | Stream event sequence numbers start at `0` and increase by `1` without gaps; terminal errors consume zero sequence numbers. |
| I4 | No raw, encoded, or escaped secret above minimum threshold, sensitive header, or sensitive query parameter appears in errors, diagnostic logs, or stream events. |
| I5 | Every terminal execution (`completed`, `failed`, `cancelled`, `timed out`) releases all timers, background tasks, and network handles and accepts zero new emissions. |
| I6 | Concurrent and sequential executions share zero mutable adapter state, cached credentials, timers, or stream handles. |
