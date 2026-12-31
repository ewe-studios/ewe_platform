# Progress

## Active unit

Story 18 on branch `feat/story-18-comprehensive-examples` completes Steps 1 and 2.
All 18 stories in this workbench are complete and verified.
Stories 1 through 7 are merged to `master`, and Stories 8 through 18 are complete on their feature branches.

## Pull Request Status

1. **Story 1 (Pull Request (PR) #3042)**: **MERGED** into `master`.
2. **Story 2 (PR #3044)** and **`foundation_db` restructure (PR #3043)**: **MERGED** into `master`.
3. **Story 3 (PR #3046)**: **MERGED** into `master`.
4. **Story 4**: **MERGED** into `master`.
5. **Story 5**: **MERGED** into `master` (`ChildExecutionBuilder`, `ChildScheduleBuilder`, `ChildHandle`, ancestor deadline expansion, `max_deadline_duration_ms` 24-hour default, taskless-child crash resurrection, `settled_by` audit field, Structured Query Language (SQL) driver suite, and `durable_promises_workflow` example).
6. **Story 6**: **MERGED** into `master`. This unit adds the append-only `durable_promise_audit_events` table with `seq BIGINT PRIMARY KEY`, deterministic `event_id`, `ON DELETE RESTRICT`, cursor pagination, and atomic batch writes across SQLite, Turso, Libsql, and PostgreSQL.
7. **Story 7**: **MERGED** into `master` and verified live on Cloudflare Edge (29 December 2026). This unit adds the authoritative server, Connect Remote Procedure Call (ConnectRPC) and Hypertext Transfer Protocol (HTTP) JavaScript Object Notation (JSON) routers, Cloudflare Workers `PromiseServerDo`, `PromiseWorkerDo`, `PromiseEdgeRouter`, `examples/cf-promise`, Durable Object (DO) migration forwarding in `foundation_sandbox`, and the Cloudflare deployment guide.
8. **Story 8 (PR #3057)**: `feat/story-08-delayed-promises-and-schedules` — Complete. This unit adds delayed promises (`start_at`), recurring cron schedules, `tick_schedules`, lossless wire errors, native Valtron scheduling (`PromiseSchedulerTask`), and Cloudflare DO `alarm()` wakeups.
9. **Story 9 (PR #3057)**: `feat/story-09-retries-and-quarantine` — Complete. This unit adds `ErrorTrace` retryability, `RetryPolicy` deterministic backoff, per-`(action_name, version, root_scope)` quarantine across stores, Protocol Buffers (Protobuf) and ConnectRPC bindings, HTTP JSON `/v1/quarantines` routes, `RemotePromiseTransport` quarantine methods, and DO alarm sync on `SettleTask`.
10. **Story 10 (PR #3057)**: `feat/story-10-ancestry-group-id` — Complete. This unit adds flat `ancestry_group_id`, `AncestrySnapshot`, `get_ancestry_latest`, `TaskContext::ancestry_latest`, SQLite and PostgreSQL partial indexes, Protobuf and ConnectRPC bindings, HTTP JSON `/v1/ancestry/:group_id` routes, and `RemotePromiseTransport::get_ancestry_latest`.
11. **Story 11**: `feat/story-11-durables-streams` — Step 1 (scaffolding and frozen acceptance tests) and Step 2 (full runtime implementation) are complete. This unit adds `foundation_durables::streams::{core, native, worker, client}` over `DurableService`, `DurableHandler`, `DurableWsHandler`, `ConnectRpcAdapter`, `DoSqlExecutor`, `D1Executor`, `R2BlockStore`, `NetioTransport`, `WasmFetchStreamTransport`, and `StubStreamTransport`.
12. **Story 12**: `feat/story-12-cron-calendars-and-windows` — Steps 1, 2, and 3 are complete. This unit adds `HolidayCalendar`, `HolidayPolicy`, `HolidayRule`, `ObservedRule`, `CalendarDate`, `DateRange`, and `Weekday` in `foundation_compact::cron`, wires schedule calendar limits and evaluation into `foundation_core` and `foundation_db`, and exposes lossless Protocol Buffers (Protobuf), Connect Remote Procedure Call (ConnectRPC), and plain Hypertext Transfer Protocol (HTTP) JavaScript Object Notation (JSON) support in `foundation_durables`.
13. **Story 13**: `feat/story-13-external-triggers-and-metrics` — Steps 1, 2, and 3 are complete. This unit adds `CalendarDate::utc_day_bounds_ms`, trigger-gated promises and tasks, signed `trigger_promise`, operational metrics, dead-letter listing, SQLite and PostgreSQL schema and store support, Protocol Buffers (Protobuf), ConnectRPC, plain HTTP/JSON routes, Cloudflare Durable Object (DO) alarm sync, and `TriggerStreamReader`.
14. **Story 14**: `feat/story-14-hooks-and-event-streams` — Steps 1, 2, and 3 are complete. This unit adds `PromiseStore::{list_promises_page, list_audit_page, delete_audit_logs}` with monotonic `durable_promise_audit_seq`, type-erased `PromiseServerHandle`, `QuarantineAlertBridge`, segment-safe `PrefixRouter`, per-stream `DurableStreamVfs` wiring, serialized audit-tail pumping, and Valtron `EventQueue`-backed `StreamEventHookDriver` and `QuarantineAlertDrainer`.
15. **Story 15**: `feat/story-15-content-addressable-storage` — Step 3 is complete. This unit wires opt-in `PromiseDocument::Cas(CasDocumentRef)` into `foundation_core`, `foundation_db`, and `foundation_durables` using only lightweight `foundation_storage`.
16. **Story 16**: `feat/story-16-action-routing-scope-and-auth` — Steps 1, 2, and 3 are complete. This unit adds `ActionRoutingTable`, `Promise.scope`, worker scope isolation, `foundation_auth::Authorizer`, WebAssembly-safe `foundation_cedar::CedarAuthorizer`, SQLite and PostgreSQL approval and guard-audit tables, the `"approval-requests"` durable stream, `decide_approval` and `get_approval`, fail-closed mutation auditing, and optional durable stream server authorization.
17. **Story 17**: `feat/story-17-agentic-v2` — Steps 1 and 2 are complete. This unit implements `foundation_ai::agentic_v2` (`AgenticHandle`, scoped sub-handles, BLAKE3 bound approvals, atomic `Private` session lock, `ConversationFactory`, `ConversationHandle`, `AgenticSession`, `TurnStream`, `ToolActionRegistry`, and durable orchestration and built-in tool actions) and `foundation_ai_agentrpc::v2` (`AgentRpcV2Service` behind the `v2` feature without `foundation_sandbox`).
18. **Story 18**: `feat/story-18-comprehensive-examples` — Steps 1 and 2 are complete. Step 1 adds `durable_promises_full`, `durable_streams_basic`, `promise_server_hooks_and_auth`, and `stream_server_native`. Step 2 adds `agentic_v2_durable` in `foundation_ai` and extends `cf-promise` client subcommands and documentation for Stories 8 through 16.

## Completed Verification (Story 18 Step 2)

- Formatting (`foundation_ai`): `cargo fmt -p foundation_ai -- --check` passes cleanly.
- Linting (`foundation_ai`): `cargo clippy --offline -p foundation_ai --no-default-features --features multi,testing --example agentic_v2_durable -- -D warnings` passes with zero warnings.
- Runnable example (`foundation_ai`): `cargo run --offline -p foundation_ai --no-default-features --features multi,testing --example agentic_v2_durable` executes all 6 demonstrations and exits `0`.
- Cloudflare Worker release build (`cf-promise`): `worker-build --release -- --offline` builds `examples/cf-promise` cleanly.
- Native client check (`cf-promise`): `cargo check --offline --manifest-path backends/foundation_durables/examples/cf-promise/Cargo.toml --bin client` passes cleanly.
- Formatting (`cf-promise`): `cargo fmt --manifest-path backends/foundation_durables/examples/cf-promise/Cargo.toml -- --check` passes cleanly.
- Lockfile verification: `cargo run --offline --locked -p foundation_ci -- check-lockfiles` passes across all workspace manifests.

## Completed Verification (Story 17 Step 2)

- Formatting: `cargo fmt -p foundation_ai -p foundation_ai_agentrpc -- --check` passes cleanly.
- Linting (`foundation_ai`): `cargo clippy --offline -p foundation_ai --no-default-features --features multi,testing --test agentic_v2 -- -D warnings` passes with zero warnings.
- Frozen acceptance suite: `6/6` scenarios pass in `foundation_ai` (`--test agentic_v2`) with zero test weakening.
- WebAssembly (Wasm) check: `RUSTFLAGS="-D warnings" cargo check --offline -p foundation_ai --target wasm32-unknown-unknown --no-default-features` passes cleanly.
- Linting (`foundation_ai_agentrpc`): `cargo clippy --offline -p foundation_ai_agentrpc --no-default-features --features v2 --all-targets -- -D warnings` passes with zero warnings and zero `foundation_sandbox` dependency.
- Service tests (`foundation_ai_agentrpc`): `2/2` tests pass in `v2_service_tests` under `--no-default-features --features v2`.
- Lockfile verification: `cargo run --offline --locked -p foundation_ci -- check-lockfiles` passes across all workspace manifests.

## Completed Verification (Story 16 Step 3)

- Formatting: `cargo fmt -p foundation_durables -- --check` passes cleanly.
- Linting: `cargo clippy --offline -p foundation_durables --features h3,testing,native-file-vfs,native-object-vfs --all-targets -- -D warnings` passes with zero warnings.
- Promise server acceptance suite: `55/55` tests pass in `tests/promise_server/`, including `5` new Story 16 scenarios covering `PromiseServer::routing()`, Connect Remote Procedure Call (ConnectRPC) worker scope isolation, `ScopeAuthorizer` and `CedarAuthorizer` precedence, opaque `Deny` and `AuthorizationDenied` probing audit, `"approval-requests"` stream hooks, orphan-free rollback, `Human`-only `decide_approval` and single-use consumption, and fail-closed mutation auditing.
- Stream server acceptance suite: `9/9` tests pass in `tests/stream_server/`, including `2` new `stream_auth` scenarios covering unguarded stream access, attached `ScopeAuthorizer` opaque `403` responses, and fail-closed write audit gating.
- WebAssembly (Wasm) checks: `wasm-client`, `worker`, and `worker-r2` pass `cargo check --target wasm32-unknown-unknown` with `RUSTFLAGS="-D warnings"`.
- Cloudflare Worker release build: `worker-build --release -- --offline` builds `examples/cf-promise` cleanly (`index.js 33.5kb`).
- Lockfile verification: `cargo run --offline --locked -p foundation_ci -- check-lockfiles` passes across all `47` manifests.

## Completed Verification (Story 15 Step 3)

- Formatting: `cargo fmt -p foundation_core -p foundation_db -p foundation_durables -- --check` passes cleanly.
- Linting: `cargo clippy --offline` passes with `-D warnings` across `foundation_core` (`valtron,test-clock`), `foundation_db` (`rusqlite,postgres,do-sql`), and `foundation_durables` (`h3,testing,native-file-vfs,native-object-vfs`).
- Core promises suite: `228/228` tests pass in `foundation_core` (`--test promises`), including `6` new `cas_documents` acceptance scenarios.
- SQLite promise store suite: `sql_promise_store_tests` passes under both `rusqlite,turso` and `libsql,turso` with `PromiseDocument::Cas` round-trips and `DocumentUpdated` audit hashes.
- Live PostgreSQL 16 suite: `44/44` tests pass against live Kiri `postgres:16-alpine` (`ewe-pg-story15-step3` on port `15438`) and Turso.
- Promise and stream server suites: `49/49` tests pass in `promise_server` (including `2` new ConnectRPC and HTTP/JSON `cas_documents` scenarios) and `7/7` tests pass in `stream_server`.
- WebAssembly (Wasm) checks: all `4` `foundation_core` `wasm-runs` (`std`, `std,multi`, `std,js-foundation-wasm`, `std,js-wasmbindgen`) and all `3` `foundation_durables` Wasm features (`wasm-client`, `worker`, `worker-r2`) pass with `RUSTFLAGS="-D warnings"`.
- Cloudflare Worker release build: `worker-build --release -- --offline` builds `examples/cf-promise` cleanly (`index.js 33.5kb`).
- Lockfile verification: `cargo run --offline --locked -p foundation_ci -- check-lockfiles` passes across all `47` manifests.

## Completed Verification (Story 14 Step 3)

- Formatting: `cargo fmt -p foundation_durables -- --check` passes cleanly.
- Linting: `cargo clippy --offline -p foundation_durables --features h3,testing,native-file-vfs,native-object-vfs --all-targets -- -D warnings` passes with zero warnings.
- Promise server acceptance suite: `47/47` scenarios pass in `tests/promise_server/`, including `4` new `hooks_and_event_streams` scenarios covering invalid subscription rejection, per-stream VFS routing and offset resume, background audit pruning, and zero-overhead operation.
- Stream server acceptance suite: `7/7` scenarios pass in `tests/stream_server/`.
- WebAssembly (Wasm) checks: `wasm-client`, `worker`, and `worker-r2` compile cleanly for `wasm32-unknown-unknown` with `RUSTFLAGS="-D warnings"`.
- Cloudflare Worker release build: `worker-build --release -- --offline` builds `examples/cf-promise` cleanly.
- Lockfile verification: `cargo run --offline --locked -p foundation_ci -- check-lockfiles` passes across all checked manifests.

## Completed Verification (Story 13 Step 3)

- Formatting: `cargo fmt -p foundation_durables -- --check` passes cleanly.
- Linting: `cargo clippy --offline -p foundation_durables --features h3,testing,native-file-vfs,native-object-vfs --all-targets -- -D warnings` passes with zero warnings.
- Promise server acceptance suite: `43/43` scenarios pass in `tests/promise_server/`, including `7` new `external_triggers_and_metrics` scenarios over in-process ConnectRPC, HTTP/1.1, plain HTTP/JSON, and `TriggerStreamReader`.
- Stream server acceptance suite: `7/7` scenarios pass in `tests/stream_server/`.
- WebAssembly (Wasm) checks: `wasm-client`, `worker`, and `worker-r2` compile cleanly for `wasm32-unknown-unknown` with `RUSTFLAGS="-D warnings"`.
- Cloudflare Worker release build: `worker-build --release -- --offline` builds `examples/cf-promise` cleanly.
- Lockfile verification: `cargo run --offline --locked -p foundation_ci -- check-lockfiles` passes across all checked manifests.

## Completed Verification (Story 12 Step 3)

- Formatting: `cargo fmt -p foundation_durables -- --check` passes cleanly.
- Linting: `cargo clippy --offline -p foundation_durables --features h3,testing,native-file-vfs,native-object-vfs --all-targets -- -D warnings` passes with zero warnings.
- Promise server acceptance suite: `36/36` scenarios pass in `tests/promise_server/`, including `7` new `cron_calendars` scenarios over in-process ConnectRPC, HTTP/1.1, and plain HTTP/JSON.
- Stream server acceptance suite: `7/7` scenarios pass in `tests/stream_server/`.
- WebAssembly (Wasm) checks: `wasm-client`, `worker`, and `worker-r2` compile cleanly for `wasm32-unknown-unknown` with `RUSTFLAGS="-D warnings"`.
- Cloudflare Worker release build: `worker-build --release -- --offline` builds `examples/cf-promise` cleanly.
- Lockfile verification: `cargo run --offline --locked -p foundation_ci -- check-lockfiles` passes across all checked manifests.

## Completed Verification (Story 11 Step 2)

- Formatting: `cargo fmt -p foundation_durables -- --check` passes cleanly.
- Linting: `cargo clippy --offline -p foundation_durables --features h3,testing,native-file-vfs,native-object-vfs --all-targets -- -D warnings` passes with zero warnings.
- Stream server acceptance suite: `7/7` frozen scenarios pass in `tests/stream_server/` with zero test edits.
- Promise server acceptance suite: `29/29` scenarios pass in `tests/promise_server/`.
- WebAssembly (Wasm) checks: `wasm-client`, `worker`, and `worker-r2` compile cleanly for `wasm32-unknown-unknown` with `RUSTFLAGS="-D warnings"`.
- Cloudflare Worker release build: `worker-build --release -- --offline` builds `examples/cf-promise` cleanly.
- Lockfile verification: `cargo run --offline --locked -p foundation_ci -- check-lockfiles` passes across all checked manifests.

## Completed Verification (Stories 8 through 10, PR #3057)

- Formatting: `cargo fmt` check passes cleanly.
- Linting: `cargo clippy --offline --all-targets -- -D warnings` passes with zero warnings.
- Server acceptance suite: `29/29` scenarios pass across in-process ConnectRPC, HTTP/1.1, HTTP/2, HTTP/3, and plain HTTP JSON.
- WebAssembly (WASM) checks: `wasm-client` and `worker` targets compile cleanly for `wasm32-unknown-unknown`.
- Cloudflare Worker release build: `worker-build --release -- --offline` builds `examples/cf-promise` cleanly.
- Live Cloudflare Edge proof: `ewe_sandbox deploy --host promise-demo --name cf-promise` deploys `PromiseServerDo` and `PromiseWorkerDo` with SQLite migration `v1`, registers three worker DOs, settles `order-100` to `Resolved`, and returns all 10 SQLite audit events.
- Lockfile verification: `cargo run --offline --locked -p foundation_ci -- check-lockfiles` passes across all checked manifests.
