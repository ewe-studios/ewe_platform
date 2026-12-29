# Progress

## Active unit

Story 10 (`10-ancestry-group-id`) on branch `feat/story-10-ancestry-group-id` is complete. All core, Structured Query Language (SQL), server, Connect Remote Procedure Call (ConnectRPC), Hypertext Transfer Protocol (HTTP) JavaScript Object Notation (JSON), WebAssembly (WASM), Cloudflare Worker, and lockfile checks pass.

## Pull Request Status

1. **Story 1 (Pull Request (PR) #3042)**: **MERGED** into `master`.
2. **Story 2 (PR #3044)** and **`foundation_db` restructure (PR #3043)**: **MERGED** into `master`.
3. **Story 3 (PR #3046)**: `feat/story-03-durable-task-client` -> `master` (`OPEN`, `MERGEABLE`).
4. **Story 4**: `feat/story-04-task-authoring-and-workers` — Complete.
5. **Story 5**: `feat/story-05-child-steps-and-handles` — Complete (`ChildExecutionBuilder`, `ChildScheduleBuilder`, `ChildHandle`, non-detached ancestor deadline expansion, `max_deadline_duration_ms` 24-hour default with `effective_start`, taskless-child crash resurrection via `lock_task`, `settled_by` audit field, `child_steps_and_replay` Structured Query Language (SQL) driver suite, and `durable_promises_workflow` example).
6. **Story 6**: `feat/story-06-audit-log-and-history` — Complete. This unit adds the append-only `durable_promise_audit_events` table with `seq BIGINT PRIMARY KEY`, deterministic `event_id`, and `ON DELETE RESTRICT`. It defaults `audit_heartbeats` to `false` and `max_audit_page_size` to `100`. It adds `root_scope` and `promise_id` queries with cursor pagination. It executes mutations and audit inserts atomically through `execute_batch_statements` across SQLite, Turso, Libsql, and PostgreSQL.
7. **Story 7**: `feat/story-07-foundation-promise-server` — Implementation and local verification complete; live Cloudflare Edge proof pending. This unit adds `foundation_promise` (authoritative server, Connect Remote Procedure Call (ConnectRPC) and Hypertext Transfer Protocol (HTTP) JavaScript Object Notation (JSON) routers, Cloudflare Workers `PromiseServerDo`, `PromiseWorkerDo`, `PromiseEdgeRouter`, and `examples/cf-promise`), forwards `wrangler.toml` DO bindings and `new_sqlite_classes` migrations in `foundation_sandbox`, and adds the Cloudflare deployment guide.
8. **Story 8**: `feat/story-08-delayed-promises-and-schedules` — Complete. This unit adds delayed promises (`start_at`), recurring cron schedules, `tick_schedules`, lossless wire errors, native Valtron scheduling (`PromiseSchedulerTask`), and Cloudflare DO `alarm()` wakeups.
9. **Story 9**: `feat/story-09-retries-and-quarantine` — Complete. This unit adds `ErrorTrace` retryability, `RetryPolicy` deterministic backoff, per-`(action_name, version, root_scope)` quarantine across in-memory and SQL stores, Protocol Buffers (Protobuf) and ConnectRPC wire bindings, plain HTTP/JSON `/v1/quarantines` routes, `RemotePromiseTransport` quarantine methods, and DO alarm sync on `SettleTask`.
10. **Story 10**: `feat/story-10-ancestry-group-id` — Complete. This unit adds flat `ancestry_group_id`, `AncestrySnapshot`, `get_ancestry_latest`, `TaskContext::ancestry_latest`, SQLite and PostgreSQL partial indexes, Protobuf and ConnectRPC wire bindings, plain HTTP/JSON `/v1/ancestry/:group_id` and create-time `"ancestry"` responses, and `RemotePromiseTransport::get_ancestry_latest`.

## Completed Verification (Story 10 Step 3)

- Formatting: `cargo fmt -p foundation_promise -- --check` passes cleanly.
- Linting: `cargo clippy --offline -p foundation_promise --features h3,testing --all-targets -- -D warnings` passes with zero warnings.
- Server acceptance suite: `cargo test --offline -p foundation_promise --features h3,testing --test promise_server` passes `29/29` scenarios across in-process ConnectRPC, HTTP/1.1, HTTP/2, HTTP/3, and plain HTTP/JSON.
- WebAssembly (WASM) client check: `cargo check --offline -p foundation_promise --target wasm32-unknown-unknown --no-default-features --features wasm-client` passes cleanly.
- WASM worker check: `cargo check --offline -p foundation_promise --target wasm32-unknown-unknown --no-default-features --features worker` passes cleanly.
- Cloudflare Worker release build: `worker-build --release -- --offline` builds `backends/foundation_promise/examples/cf-promise` cleanly.
- Lockfile verification: `cargo run --offline --locked -p foundation_ci -- check-lockfiles` passes across all `47` checked manifests.

## Completed Verification (Story 9 Step 3)

- Formatting: `cargo fmt -p foundation_promise -- --check` passes cleanly.
- Linting: `cargo clippy --offline -p foundation_promise --features h3,testing --all-targets -- -D warnings` passes with zero warnings.
- Server acceptance suite: `cargo test --offline -p foundation_promise --features h3,testing --test promise_server` passes `22/22` scenarios across in-process ConnectRPC, HTTP/1.1, HTTP/2, HTTP/3, and plain HTTP/JSON.
- WebAssembly (WASM) client check: `cargo check --offline -p foundation_promise --target wasm32-unknown-unknown --no-default-features --features wasm-client` passes cleanly.
- WASM worker check: `cargo check --offline -p foundation_promise --target wasm32-unknown-unknown --no-default-features --features worker` passes cleanly.
- Cloudflare Worker release build: `worker-build --release -- --offline` builds `backends/foundation_promise/examples/cf-promise` cleanly.
- Lockfile verification: `cargo run --offline --locked -p foundation_ci -- check-lockfiles` passes across all `47` checked manifests.

## Completed Verification (Story 8)

- Formatting: `cargo fmt -p foundation_promise -p foundation_core -p foundation_db -- --check` passes cleanly.
- Linting: `cargo clippy --offline -p foundation_promise --features h3,testing --all-targets -- -D warnings` passes with zero warnings.
- Server acceptance suite: `cargo test --offline -p foundation_promise --features h3,testing --test promise_server` passes `17/17` scenarios across in-process ConnectRPC, HTTP/1.1, HTTP/2, HTTP/3, and plain HTTP/JSON.
- WebAssembly (WASM) client check: `cargo check --offline -p foundation_promise --target wasm32-unknown-unknown --no-default-features --features wasm-client` passes cleanly.
- WASM worker check: `cargo check --offline -p foundation_promise --target wasm32-unknown-unknown --no-default-features --features worker` passes cleanly.
- Cloudflare Worker release build: `worker-build --release -- --offline` builds `backends/foundation_promise/examples/cf-promise` cleanly and exports `PromiseServerDo` and `PromiseWorkerDo`.
- Lockfile verification: `cargo run --offline --locked -p foundation_ci -- check-lockfiles` passes across all `47` checked manifests after updating `33` nested lockfiles for `jiff`.

## Completed Verification (Story 7)

- Lockfile verification: `cargo run --offline --locked -p foundation_ci -- check-lockfiles` passes across all `46` checked manifests (including `backends/foundation_promise/examples/cf-promise/Cargo.toml`).
- `ewe_sandbox` operator build: `cargo build --offline -p foundation_sandbox --features deploy-cloudflare-cli --bin ewe_sandbox` passes cleanly on Apple Silicon macOS.
- `worker-build` `0.8.7` release build: `worker-build --release -- --offline` builds `backends/foundation_promise/examples/cf-promise` cleanly into `build/index.js` (`34 KB`), `build/index_bg.wasm` (`5.8 MB`), and `build/worker/shim.mjs` after adding `js-sys = "0.3"` to `cf-promise/Cargo.toml`.
- `foundation_sandbox` DO forwarding test: `project_snapshot_forwards_durable_object_bindings_and_migrations` confirms `wrangler.toml` DO bindings and `new_sqlite_classes` migrations forward into `PreparedWorkloadModules` and pass `DeploymentPlan` validation.

## Remaining / Blockers (Story 7)

1. **No registered Cloudflare control plane on this Mac**: `ewe_sandbox hosts` lists only `dark-tower` (`https://192.168.128.24:7070`, HTTPS bearer). Registering or provisioning a personal Cloudflare control plane requires the owner's email and authorization.
2. **Wrangler not installed locally**: `wrangler` is not present on this Mac (`which wrangler` returns not found), so Pathway 2 (`FROM Cloudflare/wrangler:<version>`) cannot run here.
3. **Interactive approval needed for live Cloudflare publish**: A direct `FoundationCloudflareDeployer` live proof run timed out waiting for unsandboxed command approval. Re-run with interactive approval or a registered Cloudflare `--host` alias to record live Edge output.
