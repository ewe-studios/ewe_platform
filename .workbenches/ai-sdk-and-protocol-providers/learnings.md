# Learnings

## Index

| ID | Topic | Unit | Date |
| --- | --- | --- | --- |
| L1 | PR #3061 uses a slash branch name that requires a matching worktree branch | setup | 2026-12-30 |
| L2 | GitHub OAuth rejects `.github/workflows/` updates without `workflow` scope | setup | 2026-12-30 |
| L3 | `deno_crypto` pins `aes =0.8.3` and conflicts with `turso` `aes ^0.8.4` | task-01 | 2026-12-30 |
| L4 | Valtron test macro is `#[valtron_test]`, not `#[valtron::test]` | task-01 | 2026-12-30 |
| L5 | Outbound HTTP and SSE clients live in `foundation_netio`, not `foundation_http` | task-01 | 2026-12-30 |
| L6 | `03-scenario-parity/check.py` rejects Gherkin `Background:` blocks | story-01 | 2026-12-30 |
| L7 | `deno_core 0.414.0` aborts V8 with `SIGABRT` unless `tokio::Runtime::enter()` precedes `JsRuntime::new` | story-01 | 2026-12-30 |
| L8 | Check `Array.isArray` before `typeof x.forEach === "function"` when normalizing JavaScript Fetch `HeadersInit` | story-01 | 2026-12-30 |
| L9 | Gate non-`Send` `SendWrapper` wake callbacks to `cfg(all(not(feature = "multi"), target_family = "wasm"))` | story-03 | 2026-12-30 |
| L10 | Escape trailing whitespace in minified `esbuild` template literals so `git diff --check` passes | story-02 | 2026-12-30 |
| L11 | Real `agy acp` wire protocol requires `session/set_model`, operating system locators, and non-fatal metadata updates | post-story-05 | 2026-12-31 |
| L12 | `@google/genai` `3.12.0` exposes Antigravity via `ai.interactions.create` and needs `noAmbientEnvPlugin` | post-story-05 | 2026-12-31 |
| L13 | `#[valtron]` skips pool re-initialization when a Valtron pool already runs | post-story-05 | 2026-12-31 |
| L14 | Shared JSON-RPC 2.0 codec and framing live in `foundation_jsonrpc` and re-export via `foundation_connectrpc::jsonrpc` | post-story-05 | 2026-12-31 |
| L15 | New workspace crates invalidate standalone lockfiles checked by `foundation-ci check-lockfiles` | post-story-05 | 2026-12-31 |
| L16 | `WranglerMetadata::validate` rejects non-empty `compatibility_flags` and `prepare_wrangler_project` requires exact Wrangler match | post-story-05 | 2026-12-31 |
| L17 | `WorkerWorkloadDeployer::publish_with_options` reads `--secret` values only from the native client environment | post-story-05 | 2026-12-31 |
| L18 | Worker-only personal Cloudflare control planes require `plan.containers = []` and `Option<DockerClient>` | post-story-05 | 2026-12-31 |
| L19 | macOS Rust nightly `rust-lld` needs Homebrew `ld.lld` and `wasm-ld` for `musl` and `wasm32` | post-story-05 | 2026-12-31 |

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

## L6

`checks/03-scenario-parity/check.py` accepts only `#`, `Feature:`, `Rule:`, `Scenario:`, and `Given`/`When`/`Then`/`And`/`But` lines inside ```gherkin fences → using `Background:` fails scenario parity parsing, so put initial context directly in each scenario's `Given` steps.

Source: `.workbenches/ai-sdk-and-protocol-providers/checks/03-scenario-parity/check.py`.

## L7

Creating `deno_core::JsRuntime::new` outside an entered Tokio runtime causes V8 to abort with `SIGABRT` on any delayed task → hold `let _guard = tokio_rt.enter();` across `JsRuntime::new` through `drop(runtime)`.

Source: `backends/foundation_ai_js_providers/src/native_deno.rs` and `tests/integration.rs`.

## L8

`Array.prototype.forEach` is a function in JavaScript (JS) → checking `typeof headers.forEach === "function"` before `Array.isArray(headers)` corrupts `[name, value]` Fetch `HeadersInit` tuples into index strings; always check `Array.isArray` first.

Source: `backends/foundation_ai_js_providers/src/native_deno.rs`.

## L9

`foundation_compact::SendWrapper<T>` is `!Send` on native targets when `T` is `!Send` → gating local non-`Send` wake callbacks with `cfg(not(feature = "multi"))` alone breaks native `--no-default-features` builds; gate with `cfg(all(not(feature = "multi"), target_family = "wasm"))`.

Source: `backends/foundation_ai/src/backends/acp/transport.rs`.

## L10

Minified `esbuild` output from `openai` includes a raw space before a newline inside a template literal → `git diff --check` rejects trailing whitespace, so `js/scripts/build.mjs` rewrites `` ` \n `` to `` `\x20\n `` and enforces zero trailing-whitespace lines.

Source: `backends/foundation_ai_js_providers/js/scripts/build.mjs`.

## L11

The real Agent Client Protocol (ACP) subcommand `agy acp` ignores `model` in `session/new` and requires `session/set_model`.
Under `env_clear()`, `agy acp` requires only non-secret operating system (OS) runtime locators (`PATH`, `HOME`, `USER`, `TMPDIR`).
It emits `agent_thought_chunk` and `usage_update` (with `_meta.antigravity.turnUsage`).
It also emits informational metadata notifications (`available_commands_update`, `session_info_update`, `config_option_update`) that must not stop the stream.

Source: `backends/foundation_ai/src/backends/acp/` and live `agy acp` verification.

## L12

Google `@google/genai` `3.12.0` exposes Antigravity agents natively through the Interactions Application Programming Interface (API) call `ai.interactions.create({ agent: "antigravity-preview-09-2026", stream: true })`.
Its internal `env()` helper reads ambient environment variables.
`noAmbientEnvPlugin` in `js/scripts/build.mjs` neutralizes `env()` so embedded V8 never invokes `Deno.env.toObject()`.
Live checks confirm `antigravity-preview-09-2026` streams over the configured Interactions environment with explicit remote-sandbox timeout limits.

Source: `backends/foundation_ai_js_providers/js/scripts/build.mjs` and `GeminiJsProvider`.

## L13

Nested or repeated `#[valtron]` entry points fail if they re-initialize an active Valtron pool.
`backends/foundation_macros/src/valtron_entry.rs` now checks pool state before initialization and skips setup when a pool already runs.

Source: `backends/foundation_macros/src/valtron_entry.rs` and `backends/foundation_core/tests/valtron_entry_standalone.rs`.

## L14

Agent Client Protocol (ACP) and Agent2Agent (A2A) both need pure-Rust JavaScript Object Notation Remote Procedure Call (JSON-RPC) 2.0 protocol types and framing.
Extracting these types into `backends/foundation_jsonrpc` keeps both native and WebAssembly (`wasm32-unknown-unknown`) builds lean.
`foundation_ai` adapts ACP errors and dialects to `foundation_jsonrpc`, and `foundation_connectrpc` re-exports the crate as `foundation_connectrpc::jsonrpc`.

Source: `backends/foundation_jsonrpc/`, `backends/foundation_ai/src/backends/acp/jsonrpc.rs`, `backends/foundation_ai/src/backends/a2a/types.rs`, and `backends/foundation_connectrpc/src/lib.rs`.

## L15

Adding a new workspace crate (`foundation_jsonrpc`) to `foundation_ai` or `foundation_connectrpc` invalidates standalone example and infrastructure `Cargo.lock` files.
The `foundation-ci check-lockfiles` gate checks those lockfiles.
Run `cargo run -p foundation_ci -- check-lockfiles` before you open a PR.

Source: `60b244152e` and `foundation-ci check-lockfiles`.

## L16

`WranglerMetadata::validate` in `backends/cloudflare/deployment/src/deploy/wrangler_output.rs` rejects non-empty `compatibility_flags` arrays.
`prepare_wrangler_project` requires exact equality between `wrangler --version` and `Sandboxfile`.
Omit `compatibility_flags` when `compatibility_date` (such as `2026-05-12`) covers them, and align local Wrangler with `Sandboxfile`.

Source: `backends/cloudflare/deployment/src/deploy/wrangler_output.rs`, `e3903e09e9`, and `examples/cloudflare_worker/Sandboxfile`.

## L17

`WorkerWorkloadDeployer::publish_with_options` (`#3084`) reads declared `--secret` values only from the native client environment.
It rejects `CLOUDFLARE_API_TOKEN` so secret values never enter the control plane or build subprocesses.

Source: `1b2c774a4a` and `backends/foundation_sandbox/`.

## L18

Worker-only personal Cloudflare control planes (`#3088`) require `plan.containers = []` and an optional `DockerClient` (`Option<DockerClient>`).
This design lets users publish Workers without running Kiri or building Linux guest images.

Source: `36693c0727` and `backends/foundation_sandbox/`.

## L19

On macOS, Rust nightly `rust-lld` fails to load `libLLVM.dylib` for `x86_64-unknown-linux-musl` or `wasm32` sandbox artifacts.
Point the linker to Homebrew `ld.lld` and `wasm-ld` to build those artifacts cleanly.

Source: macOS local sandbox build verification.
