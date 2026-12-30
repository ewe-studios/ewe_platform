# Progress

Updated: 2026-12-30

## Active unit

Story 01 (`01-js-provider-runtime`) — verified, locking specification, and delivering to Pull Request (PR) #3063.

## Current step

Commit Story 01 (`backends/foundation_ai_js_providers`, tests, plans, and records), generate and verify `.workbenches/ai-sdk-and-protocol-providers/spec-lock.json`, push to `origin/ai-sdk-and-protocol-providers`, and confirm moving into Story 02 (`02-official-js-sdk-providers`).

## Done

- Passed fresh independent verification agent `story-01-verifier` with `PASS` verdict and zero gaps across all 15 checks:
  - `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` (default and `--no-default-features`), and `cargo check --target wasm32-unknown-unknown --no-default-features`: all exit `0`.
  - Determinism: two consecutive full `cargo test -p foundation_ai_js_providers` runs pass (`114` acceptance + `45` unit + `9` real V8 integration = `168` passed, `0` failed, `0` ignored crate tests).
  - Non-native suite: `cargo test -p foundation_ai_js_providers --no-default-features` passes (`57` edge acceptance + `45` unit = `102` passed, `0` failed).
  - Zero `thread::sleep`, `time::sleep`, `#[ignore]`, `println!`, `eprintln!`, `dbg!`, `todo!`, `unimplemented!`, or inline `#[cfg(test)]`.
  - Telemetry verified across `lib.rs`, `host.rs`, `edge_worker.rs`, `native_deno.rs`, `permissions.rs`, `state.rs`, and `stream.rs`.
  - Workbench checks pass: `02-docs` (`5` files, `0` problems), `03-scenario-parity` (`1` feature file, `0` problems), `05-placement` (`0` problems), `research-approval` SHA-256 match, and `Cargo.lock` adds only `foundation_ai_js_providers`.

## Next

- Commit and lock Story 01 specification in `spec-lock.json`, push to `origin/ai-sdk-and-protocol-providers`, and run `letsagent verify-remote`.
- Start Story 02 (`02-official-js-sdk-providers`): wire native `rustls` Transport Layer Security (TLS) into `NativeHttpTransport` and validate the real bundled `openai`, `@anthropic-ai/sdk`, and `@google/genai` Software Development Kits (SDKs) on embedded V8 and Cloudflare `miniflare`.

## Blockers

- None.

## Last check report

- Check: story-01-verifier (15-gate fresh verification)
- Result: PASS
- Evidence: 168/168 tests pass across two consecutive runs; 102/102 no-default-features tests pass; `wasm32-unknown-unknown` check, Clippy `-D warnings`, fmt, docs, placement, telemetry, and scenario parity all exit `0`.
