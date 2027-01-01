---
status: completed
completed: 2026-12-31
---

# Run subscription coding harnesses through Agent Client Protocol

## Product goals

- [North star](../../GOAL.md#north-star)
- [What we want](../../GOAL.md#what-we-want)
- [Hard compliance rules](../../GOAL.md#hard-compliance-rules)

## Context

`foundation_ai` needs uniform access to external subscription Command Line Interface (CLI) coding harnesses such as Gemini CLI, Claude Code, Codex, and custom tools.
Each CLI harness runs as an external child process speaking JavaScript Object Notation Remote Procedure Call (JSON-RPC) 2.0 over standard input and output (`stdio`).
The pure-Rust Agent Client Protocol (ACP) provider executes `initialize`, `session/new`, `session/prompt`, incremental `session/update` streaming, and `session/cancel`.
The provider enforces explicit authentication preflight checks and never reads local CLI credential files or operating system (OS) keychains.
Story 03 has no visual user interface (UI) and requires no `design/` directory.

## Rust runtime

Valtron

## Owner's outcome

As an Artificial Intelligence (AI) platform developer, I want a pure-Rust ACP `stdio` provider in `foundation_ai`.
I can then run subscription CLI coding harnesses uniformly through `ModelProvider`, `Model`, and `ProviderRouter` without scraping local tokens.

## Start

A caller configures an `AcpConfig` with a harness kind, explicit `AcpAuthMode`, bounded limits, and an explicit environment allowlist.
The caller initializes `AcpProvider` with an injected `Ctx` and requests a model handle.

## Behaviours

- B1: Preflight validation requires an explicit `AcpAuthMode`, positive configuration limits, and zero references to local CLI credential stores or keychains.
- B2: The JSON-RPC 2.0 codec frames and decodes newline-delimited JSON (`Ndjson`) and `Content-Length` messages incrementally on native and WebAssembly (`wasm32`) targets.
- B3: The decoder rejects frames exceeding `max_frame_bytes` before unbounded buffering occurs.
- B4: `StdioProcessTransport` clears ambient environment variables and injects only the explicit allowlist plus optional `PATH` and explicit API key variable.
- B5: The provider runs `initialize`, `session/new`, and `session/prompt`, pushing `session/update` text deltas, tool calls, and usage into Valtron `EventQueue` and `WakeableStream`.
- B6: Cancellation, stream drop, or timeout forwards `session/cancel`, kills lingering processes after grace expiry, waits on the child, and leaves zero zombie processes.
- B7: Structured errors and captured `stderr` diagnostics redact configured secrets, sensitive headers, and sensitive query parameters.
- B8: `AcpProvider` implements `ModelProvider` and `RoutableProvider` so `ProviderRouter` resolves ACP harness models seamlessly.

## Examples

### Example: Stream incremental output from a subscription harness

I configure `AcpConfig` with `AcpAuthMode::HarnessManagedSubscription` and bounded limits.
I start a prompt stream through `AcpModel::stream`.
The provider completes `initialize` and `session/new`, sends `session/prompt`, and streams text deltas, tool calls, and usage before completion.

#### Narratives

1. I configure an ACP harness with `HarnessManagedSubscription` and bounded frame and queue caps.
2. I initialize `AcpProvider` and obtain an `AcpModel` handle.
3. I call `stream` and read incremental `Messages` from `ModelStreamBox`.
4. The stream finishes cleanly and leaves zero active child processes.

#### Activities

- Validate preflight: Verify explicit authentication and positive limits before spawning.
- Stream updates: Read incremental text deltas, tool calls, and usage updates from `EventQueue`.

### Example: Cancel or time out a stalled harness with zero zombies

I start a prompt against a harness that stalls mid-turn.
I cancel the stream or let the prompt timeout expire.
The provider sends `session/cancel`, terminates the child process if needed, reaps the child, and reports zero active processes.

#### Narratives

1. I start an active ACP session on a slow harness.
2. I cancel the session or trigger the prompt timeout.
3. The transport sends `session/cancel`, kills and waits on the child, and closes the queue.
4. Active process count returns to zero.

#### Activities

- Cancel session: Forward `session/cancel` and close the stream.
- Reap process: Wait on the child so zero zombie processes remain.

## Entities and aggregates

- **ACP configuration**: Holds harness kind, command overrides, explicit environment allowlist, framing mode, auth mode, timeouts, and byte limits.
- **JSON-RPC 2.0 codec**: Encodes and incrementally decodes framed requests, responses, and notifications.
- **ACP session handle** (aggregate): Coordinates child process lifecycle, bounded `EventQueue`, `WakeRegistry`, cancellation, and zero-zombie reaping.
- **ACP provider**: Implements `ModelProvider` and `RoutableProvider` over an injected `AcpTransport` and `Ctx`.

## End

Every completed, failed, cancelled, or timed-out ACP session closes its `EventQueue`, wakes parked consumers, redacts secrets from diagnostics, and reaps its child process.

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | research-approval | during-writing | Research note carries owner approval and matching body hash. |
| 02 | 02-docs | after-writing | Every local link resolves and every fence balances. |
| 03 | 03-scenario-parity | after-story | Every Gherkin scenario maps cleanly to `acp_acceptance.rs`. |

## Authority and boundaries

- This story owns `backends/foundation_ai/src/backends/acp/` and its acceptance, unit, and integration tests.
- This story does not own JavaScript provider runtimes, Agent2Agent (A2A) remote agents, or multi-layer router presets.
- Story 03 has no visual user interface (UI) and requires no `design/` directory.
