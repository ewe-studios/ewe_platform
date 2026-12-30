---
id: task-01
status: completed
depends-on: []
blocks: [story-01]
checks: [01-feature-map]
---

# Map the feature matrix

## Outcome

The workbench contains a verified inventory of `foundation_ai`, Valtron, Hypertext Transfer Protocol (HTTP), Connect Remote Procedure Call (ConnectRPC), TypeScript (TS) tooling, workspace dependencies, and host test commands.

## Why this is not a story

This task maps existing crates, Cargo features, dependency versions, and test commands for the coordinator and workers.
It delivers no end-user behaviour with narratives, laws, and scenarios.

## Dependencies

- None.
- Blocks Story 01 (`01-js-provider-runtime`).

## Steps

1. Inspect root `Cargo.toml`, `ci/packages.toml`, and `backends/foundation_ai/` traits, providers, router, streaming, and error types.
2. Inspect `backends/foundation_core/` Valtron primitives (`EventQueue`, `WakeableStream`, `StreamIterator`, `TaskIterator`, `#[valtron::test]`).
3. Inspect `backends/foundation_http/` and `backends/foundation_connectrpc/` client and streaming abstractions relevant to Agent2Agent (A2A).
4. Inspect existing TypeScript (`package.json`, `tsconfig.json`, `mise.toml`) and WebAssembly (WASM) / `wasm-bindgen` setups in the repository.
5. Check workspace dependency versions and `deno_runtime` `0.270.0` / `deno_crypto` `aes` compatibility notes so new crates follow Rule 17.
6. Record exact format, lint, build, test, and telemetry check commands for Linux, macOS, and Windows.
7. Save the inventory to `.workbenches/ai-sdk-and-protocol-providers/tasks/01-map-the-feature-matrix/feature-matrix.md`.

## Checks

| Check | Command | Expected |
| --- | --- | --- |
| 01-feature-map | `test -s .workbenches/ai-sdk-and-protocol-providers/tasks/01-map-the-feature-matrix/feature-matrix.md` | exit 0; non-empty feature matrix exists |

## Done when

- The feature matrix covers `foundation_ai`, Valtron, `foundation_http`, `foundation_connectrpc`, workspace dependencies, TypeScript tooling, and host test commands.
- Every check passes in a fresh agent.
- `progress.md` and `learnings.md` are current.

## Risks and rollback

- Risk: Missing a workspace dependency version creates duplicate crate versions in `Cargo.lock`. Mitigation: Inspect root `Cargo.toml` `[workspace.dependencies]` directly.
- Rollback: Remove `feature-matrix.md` and revert the task entry.
