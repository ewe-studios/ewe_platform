---
approved: true
approved-by: user
approval-quote: "just finish them all, dont wait for my approval, its all approved"
session-id: bf40b5cc-a465-4b0e-be36-168790bad0d7
content-sha256: 2416a3e2c9ef6ff59704d401636ec454a41475a389417668331865f81641a678
---

# Story 03 Agent Client Protocol (ACP) architecture notes

## Owner decision

The owner approved Story 03 for direct implementation with quote `"just finish them all, dont wait for my approval, its all approved"` in session `bf40b5cc-a465-4b0e-be36-168790bad0d7`.
This note records the settled pure-Rust ACP design inside `backends/foundation_ai/src/backends/acp/`.

## Protocol and transport architecture

- **Pure-Rust JSON-RPC 2.0 codec**: `jsonrpc.rs` compiles on both native targets and WebAssembly (`wasm32-unknown-unknown`) with zero platform dependencies.
- **Framing modes**: `AcpFramingMode` supports newline-delimited JSON (`Ndjson`) and Language Server Protocol (LSP)-style `Content-Length` headers through one bounded `IncrementalFrameDecoder`.
- **Native `stdio` process isolation**: `StdioProcessTransport` runs behind `#[cfg(not(target_family = "wasm"))]` using `std::process::Command::env_clear()` and explicit environment allowlists.
- **WebAssembly target compatibility**: `UnsupportedWasmStdioTransport` compiles under `#[cfg(target_family = "wasm")]` and returns `AcpError::UnsupportedPlatform` cleanly.
- **Zero-zombie lifecycle**: Every spawned child process increments `active_processes`, sends `session/cancel` on cancel or timeout, kills after `cancel_grace_ms`, waits on exit, and decrements `active_processes` only after reaping.

## Valtron streaming and injected side effects

- **Incremental streaming**: Incoming `session/update` notifications push directly into a bounded Valtron `EventQueue<AcpStreamItem>` and fire `WakeRegistry`.
- **ModelStreamBox compatibility**: `AcpModelStream` implements `Iterator<Item = Stream<Messages, ModelState>>` and `WakeableStream`, cancelling the session on `Drop` if still active.
- **Injected context**: Timestamps come from `ctx.clock().wall_now()` and message identifiers come from `ctx.env().ids()`, avoiding global clocks or random generators.

## Compliance and redaction

- **Zero credential scraping**: Preflight validation rejects missing `AcpAuthMode`, empty API keys, and any environment key, value, or argument referencing local CLI credential files or operating system (OS) keychains.
- **Multi-encoding redaction**: `AcpRedactor` scrubs raw, URL-encoded, Base64-encoded, and JSON-escaped secrets plus sensitive headers and query parameters from errors and captured `stderr`.

## Database decision

Story 03 requires no database persistence (`plans/db/` omitted).
All session state, frame buffers, and stderr diagnostics live in memory for the lifetime of one harness execution.
