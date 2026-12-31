# Feature: Drive coding harnesses with Agent Client Protocol

## Context

`foundation_ai` drives external Command Line Interface (CLI) coding harnesses over standard input and output (`stdio`) using JavaScript Object Notation Remote Procedure Call (JSON-RPC) 2.0.
Callers configure explicit authentication modes, bounded timeouts, frame size caps, queue capacities, and explicit environment variable allowlists.
The provider never scrapes local CLI credential files or operating system (OS) keychains.
Incremental updates flow through a bounded Valtron event queue and wakeable stream without buffering full responses.

## Scenarios

```gherkin
Feature: Drive coding harnesses with Agent Client Protocol

  Rule: Every ACP provider validates explicit authentication, positive limits, and zero local credential scraping before spawning

    Scenario: Harness managed subscription starts an ACP session
      Given an ACP harness configuration uses harness managed subscription auth mode
      When the caller initializes the ACP provider and opens a prompt session
      Then the provider accepts the configuration and starts the ACP session

    Scenario: Missing or empty authentication rejects before spawning
      Given an ACP harness configuration omits auth mode or sets an empty explicit API key
      When the caller validates and initializes the ACP provider
      Then the provider rejects initialization with an invalid auth error
      And the transport spawns zero child processes

    Scenario: Forbidden local CLI credential store path rejects at preflight
      Given an ACP configuration references a local CLI credential file or keychain marker
      When the caller validates and initializes the ACP provider
      Then the provider rejects initialization with a forbidden credential read error
      And the transport spawns zero child processes

    Scenario: Zero configuration bounds reject before spawning
      Given an ACP configuration sets a zero timeout, frame cap, queue capacity, or stderr cap
      When the caller validates and initializes the ACP provider
      Then the provider rejects initialization with an invalid config error
      And the transport spawns zero child processes

  Rule: The ACP protocol codec frames messages incrementally and isolates child environment variables

    Scenario: Chunked NDJSON and Content-Length frames decode incrementally
      Given an incremental JSON-RPC decoder is configured for NDJSON and Content-Length framing
      When the caller feeds split partial byte chunks for valid JSON-RPC messages
      Then the decoder emits every complete JSON-RPC message in exact order

    Scenario: Oversized JSON-RPC frame rejects without unbounded buffering
      Given an incremental JSON-RPC decoder enforces a strict maximum frame byte limit
      When the caller feeds a frame exceeding that byte limit
      Then the decoder rejects the frame with a frame too large error

    Scenario: Child process receives only explicit environment allowlist
      Given an ACP configuration declares explicit environment bindings while unrelated secrets exist
      When the provider prepares the child process environment map
      Then the child environment contains only the declared allowlist entries and zero unrelated secrets

    Scenario: ACP session streams text deltas tool calls and usage into model stream
      Given an initialized ACP provider is connected to a conforming harness transport
      When the caller streams a prompt turn emitting text deltas, a tool call, usage, and completion
      Then the model stream delivers ordered text and tool messages and records usage before finishing

  Rule: Cancellation, timeouts, secret redaction, and routing keep resources clean and safe

    Scenario: Cancelling or timing out a session kills child process with zero zombies
      Given an active ACP session runs against a stalled harness process
      When the caller cancels the session or the prompt timeout expires
      Then the transport forwards session cancel, terminates the process, and leaves zero active processes

    Scenario: Errors and stderr redact secrets and provider routes through router
      Given an ACP provider with an explicit secret API key is registered in a provider router
      When the router resolves the harness model and handles a secret-bearing diagnostic error
      Then the router returns the ACP model and the error text redacts every configured secret
```

## Verbs (actions)

| Verb | Kind | Trigger | Effect |
| --- | --- | --- | --- |
| Validate preflight | Entity | Caller initializes `AcpProvider` or opens a prompt stream. | Checks explicit auth, positive limits, and zero credential scraping markers. |
| Decode frame | Entity | Wire bytes arrive over `stdio`. | Incrementally parses `Ndjson` or `Content-Length` JSON-RPC 2.0 messages within `max_frame_bytes`. |
| Stream prompt | Behaviour | Caller invokes `AcpModel::stream` or `generate_async`. | Runs `initialize`, `session/new`, and `session/prompt`, pushing `session/update` items into `EventQueue`. |
| Cancel session | Behaviour | Caller cancels handle, drops stream, or hits timeout. | Sends `session/cancel`, kills lingering process, waits on exit, and closes queue. |
| Redact diagnostics | Entity | Transport constructs an error or captures child `stderr`. | Replaces raw, encoded, and escaped secrets plus sensitive headers and query values with `<redacted>`. |

## Scope

### Inside

- `AcpHarnessKind` presets (`GeminiCli`, `ClaudeCode`, `Codex`, `Custom`).
- `AcpAuthMode` (`HarnessManagedSubscription`, `ExplicitApiKey`) with preflight anti-scraping validation.
- Configurable bounds on `AcpConfig` with documented defaults and zero hard-coded limits.
- Pure-Rust JSON-RPC 2.0 codec and `IncrementalFrameDecoder` compiling on native and `wasm32`.
- `AcpTransport` trait and native `StdioProcessTransport` with environment clearing, bounded `stderr` capture, `session/cancel`, timeout watchdog, and zero-zombie reaping.
- `AcpProvider`, `AcpModel`, and `AcpModelStream` implementing `ModelProvider`, `Model`, `RoutableProvider`, and Valtron `WakeableStream`.

### Outside

- JavaScript provider runtime and vendor Software Development Kit (SDK) adapters.
- Remote Agent2Agent (A2A) HTTP discovery and task delegation.
- Visual user interface (UI) elements.

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Ordering | Every ACP session validates configuration, explicit authentication, and anti-scraping rules before spawning a process. |
| L2 | Bound | Every incoming or outgoing JSON-RPC frame obeys `max_frame_bytes` and every stderr capture obeys `max_stderr_bytes`. |
| L3 | Bound | Child processes receive only explicit environment allowlist entries plus optional `PATH` and explicit API key variable. |
| L4 | Ordering | ACP lifecycle always executes `initialize`, `session/new`, `session/prompt`, incremental `session/update`, and terminal completion or error in order. |
| L5 | Atomicity | Cancellation, stream drop, or timeout forwards `session/cancel`, reaps the child process, and returns active process count to zero. |
| L6 | Bound | Structured errors and stderr diagnostics never expose configured secrets above `min_redaction_secret_len`. |

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | Zero child processes spawn when configuration, limits, auth mode, or anti-scraping preflight fails. |
| I2 | `IncrementalFrameDecoder` produces identical JSON-RPC messages regardless of input byte chunk boundaries. |
| I3 | Active child process count returns to `0` after every completed, failed, cancelled, or timed-out session. |
| I4 | Raw, URL-encoded, Base64-encoded, and JSON-escaped secrets never appear in errors or stderr diagnostics. |
