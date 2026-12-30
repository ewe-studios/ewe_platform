# Learnings

## Index

| ID | Topic | Unit | Date |
| --- | --- | --- | --- |
| L1 | PR #3061 uses a slash branch name that requires a matching worktree branch | setup | 2026-12-30 |
| L2 | GitHub OAuth rejects `.github/workflows/` updates without `workflow` scope | setup | 2026-12-30 |
| L3 | `deno_crypto` pins `aes =0.8.3` and conflicts with `turso` `aes ^0.8.4` | task-01 | 2026-12-30 |
| L4 | Valtron test macro is `#[valtron_test]`, not `#[valtron::test]` | task-01 | 2026-12-30 |
| L5 | Outbound HTTP and SSE clients live in `foundation_netio`, not `foundation_http` | task-01 | 2026-12-30 |

An agent reads the index first. It reads only the rows that the current unit needs.

## L1

Pull Request (PR) #3061 uses branch `workbench/ai-sdk-and-protocol-providers` → `letsagent` requires a linked worktree `.worktrees/ai-sdk-and-protocol-providers` on branch `ai-sdk-and-protocol-providers`, so the coordinator imports commit `3fb912ff8f` onto the matching branch from `master`.

Source: PR #3061 (`3fb912ff8f`) and `letsagent` worktree rules.

## L2

The GitHub OAuth credential lacks `workflow` scope → pushing `.github/workflows/letsbegin-acceptance.yml` fails with remote rejection, so commit `.workbenches/scenario_gate.py` and workbench checks without that workflow file unless the owner pushes it.

Source: `git push` rejection on `origin/ai-sdk-and-protocol-providers` and sibling branch `foundation-lakehouse`.

## L3

`deno_crypto` pins `aes =0.8.3` while `turso` requires `aes ^0.8.4` (`0.8.4` in `Cargo.lock`) → adding `deno_runtime` fails Cargo resolution without patching `deno_crypto`, whereas `backends/foundation_testbed` composes `deno_core` `0.414.0` with `deno_web`, `deno_fetch`, `deno_net`, and `deno_permissions` cleanly.

Source: `backends/foundation_testbed/Cargo.toml`, `Cargo.lock`, and `tasks/01-map-the-feature-matrix/feature-matrix.md`.

## L4

`foundation_core::valtron` exports the asynchronous test macro as `#[valtron_test]` (`foundation_core::valtron::valtron_test`) → using `#[valtron::test]` fails to compile unless aliased.

Source: `backends/foundation_core/src/valtron/` and `tasks/01-map-the-feature-matrix/feature-matrix.md`.

## L5

`foundation_http` owns Hypertext Transfer Protocol (HTTP) server routing while `foundation_netio` owns outbound HTTP and Server-Sent Events (SSE) clients (`HttpClient`, `HttpClientBuilder`, `send_async`, `send_sse_async`) → Agent2Agent (A2A) outbound transport must pair `foundation_connectrpc` with `foundation_netio`.

Source: `backends/foundation_http/src/`, `backends/foundation_netio/src/`, and `tasks/01-map-the-feature-matrix/feature-matrix.md`.
