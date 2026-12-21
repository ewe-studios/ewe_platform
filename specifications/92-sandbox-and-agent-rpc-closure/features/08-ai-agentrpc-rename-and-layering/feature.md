---
feature: "The ai_agentrpc rename and the model runtime out of the sandbox"
status: "merged layering verified; current full audit pending"
priority: "high"
model: "sonnet"
phase: "1"
depends_on: ["00-live-proof"]
crates: ["foundation_ai_agentrpc", "foundation_ai_agentrpc_dst", "foundation_sandbox"]
---

# Feature 08: `foundation_ai_agentrpc`, and no models inside the sandbox crate

_Written in ASD-STE100 Simplified Technical English (STE)._

**Abbreviations.** Application programming interface (API); Durable Object (DO); remote
procedure call (RPC).

## 1. Goal

Make the names say what the code does, and remove model code from the crate that owns
sandboxes.

| Name before | Name after |
|---|---|
| crate `foundation_agent_rpc` | crate `foundation_ai_agentrpc` |
| binary `agent-rpc` (`src/bin/agent-rpc.rs`) | binary `ai_agentrpc` (`src/bin/ai_agentrpc.rs`) |
| crate `foundation_agent_rpc_dst` | crate `foundation_ai_agentrpc_dst` |

The three processes then read clearly:

| Program | Job | Models |
|---|---|---|
| `agent-sandbox` | The sandbox master: `SandboxService` (create, exec, list, stop, kill) | no |
| `agent-slave` | Inside one sandbox: `SlaveService` (prepare, exec, files, stop) | no |
| `ai_agentrpc` | The model and agent server: instances, turns, `GetCapabilities` | yes, through `foundation_ai` |

## 2. The layering defect

`foundation_sandbox` contains model code: `shared/cloudflare/model_slave.rs` defines
`ModelSlave` (a `SlaveService` whose `exec` answers a model turn), `ModelBackend`
(`OpenRouter`, `CloudflareAi`), `ModelClient`, `open_router_delta` and `ModelSecrets`. The
crate does not depend on `foundation_ai`, so it repeats provider calls instead of using the
one provider stack.

Decision **D16 is superseded**. Its useful part stays: a model runtime can be a DO with no
operating-system isolation. Its wrong part goes: a model runtime is not a sandbox, and a turn
does not travel on `exec`.

## 3. Tasks

| Task | Work |
|---|---|
| T1 | Rename the crates and the binary. Update every dependency, `use`, path, `ci/packages.toml` entry, workflow reference and nested `Cargo.lock`. No behaviour change. |
| T2 | Delete the model code from `foundation_sandbox`: `ModelSlave`, `ModelBackend`, `ModelClient`, `open_router_delta`, `ModelSecrets`, their tests and their re-exports. The sandbox crate must have no model concept. |
| T3 | Move the Cloudflare model runtime up: the DO class in `infrastructure/sandbox_worker` hosts the `foundation_ai_agentrpc` service with `foundation_ai` providers (Workers AI, OpenRouter). It answers `CreateInstance`, `ChatStream` and `GetCapabilities`, not `exec`. |
| T4 | Add `ai_agentrpc serve`: start `NativeHost` with a model source (`Gguf` from a file path, or an API provider), an endpoint and a token policy, with every value from the manifest or the environment. Today the binary exposes only `keys`. |
| T5 | The capability report is the one channel. A caller reads `GetCapabilities` (`ModelKind::{Api,Gguf,Candle}`, `Device::{Cpu,Gpu,Metal}`) from `ai_agentrpc`; `SlaveInfo` gains no model field. |

### Implementation order

1. Rename the Cargo packages and executable. Update callers, package checks, and lock files.
2. Preserve the protocol package and procedure paths so existing clients can still make calls.
3. Route model calls to a separate Durable Object that uses the shared agent service.
4. Remove the model driver and model client from the sandbox crate.
5. Add the native serve command and exercise its configuration and capability report.

Keep the existing Cloudflare class migrations. Add a class rename for the
retired model class and for the separate agent proof. The mixed demo keeps
its sandbox namespace and copies agent rows to the new object before serving.
The source keeps its rows. A retired sandbox record reports a typed error
and stays in storage.

```mermaid
flowchart LR
    Client -->|SandboxService| SandboxDo
    SandboxDo -->|SlaveService| Container
    Client -->|AgentService| AgentDo
    AgentDo --> Provider
    Client -->|AgentService| NativeHost
    NativeHost --> Catalog
```

The sandbox and model services have separate hosts.

## 4. Behaviour the tests must prove

| # | Scenario | Given | When | Then |
|---|---|---|---|---|
| B1 | The master serves sandboxes | an `agent-sandbox serve` process | a caller sends `Create` | a sandbox starts; no model is loaded |
| B2 | The slave runs a program | a prepared `agent-slave` | the caller sends `Exec` | output streams; the exit status arrives last |
| B3 | The model server reports what it can run | `ai_agentrpc serve` with one GGUF | the caller sends `GetCapabilities` | it answers `Gguf` on `Cpu` with the model name |
| B4 | A DO hosts the model runtime | the Worker with the DO class | the caller creates an instance and starts a turn | the turn streams; no `exec` call is made |
| B5 | The sandbox crate has no models | the `foundation_sandbox` dependency tree | a build runs | the tree has no `foundation_ai` edge and no model type |
| B6 | The old name is gone | the workspace | a search runs | no `foundation_agent_rpc` path and no `agent-rpc` binary remains |

## 5. Tests, drivers and oracles

| Test | Kind | Driver | Oracle |
|---|---|---|---|
| the B1 to B6 scenarios | BDD, one test per row | a fake substrate for B1 and B2; a real `ai_agentrpc` host with a tiny fake provider for B3 and B4 | expected outcome |
| `capability_report_matches_the_catalog` | property (proptest) | a catalog generated from arbitrary `(kind, device, model)` sets | identity: the report equals the catalog, in every order |
| `serve_reads_every_value_from_the_manifest` | property (proptest) | generated service configs | identity: the started host matches the config |
| `turn_stream_is_unchanged` | model-based | the existing scripted turn | stateful model: events and final state follow the model |
| `rename_is_complete` | static check | a workspace scan | conservation: no old path, binary or lock entry remains |
| the existing `foundation_ai_agentrpc` suites | no regression | — | every test passes after the rename |

Proptests use `proptest` with a fixed seed file in the repository, so a failure replays.

## 6. Verify

```bash
cargo test -p foundation_ai_agentrpc --profile uat
cargo test -p foundation_ai_agentrpc_dst --profile uat
cargo test -p foundation_sandbox --features "testing cloudflare" --profile uat
cargo check -p foundation_sandbox --target wasm32-unknown-unknown --features cloudflare
cargo run --profile uat -p foundation_ci -- check-lockfiles
cargo clippy -p foundation_ai_agentrpc -p foundation_sandbox --all-targets --profile uat --no-deps -- -D warnings
cargo fmt --all -- --check
```

## 7. Done when

- The crate and binary carry the new names everywhere, with lockfiles current.
- `foundation_sandbox` has no model code, and its dependency tree has no `foundation_ai`.
- `ai_agentrpc serve` starts a host from a manifest entry and answers `GetCapabilities`.
- The DO class hosts the agent-rpc service with `foundation_ai` providers.
- The BDD, property and model tests above pass, and the old suites pass unchanged.
