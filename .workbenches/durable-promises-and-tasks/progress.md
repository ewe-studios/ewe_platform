# Progress

## Active unit

Story 11 on branch `feat/rename-foundation-durables` moves Durable Streams into `foundation_core::durable::streams` and renames `backends/foundation_promise` to `backends/foundation_durables` with `foundation_durables::promises`.

## Pull Request Status

1. **Story 1 (Pull Request (PR) #3042)**: **MERGED** into `master`.
2. **Story 2 (PR #3044)** and **`foundation_db` restructure (PR #3043)**: **MERGED** into `master`.
3. **Story 3 (PR #3046)**: `feat/story-03-durable-task-client` -> `master` (`OPEN`, `MERGEABLE`).
4. **Story 4**: `feat/story-04-task-authoring-and-workers` — Complete.
5. **Story 5**: `feat/story-05-child-steps-and-handles` — Complete (`ChildExecutionBuilder`, `ChildScheduleBuilder`, `ChildHandle`, ancestor deadline expansion, `max_deadline_duration_ms` 24-hour default, taskless-child crash resurrection, `settled_by` audit field, Structured Query Language (SQL) driver suite, and `durable_promises_workflow` example).
6. **Story 6**: `feat/story-06-audit-log-and-history` — Complete. This unit adds the append-only `durable_promise_audit_events` table with `seq BIGINT PRIMARY KEY`, deterministic `event_id`, `ON DELETE RESTRICT`, cursor pagination, and atomic batch writes across SQLite, Turso, Libsql, and PostgreSQL.
7. **Story 7**: `feat/story-07-foundation-promise-server` — Complete and verified live on Cloudflare Edge (29 December 2026). This unit adds the authoritative server, Connect Remote Procedure Call (ConnectRPC) and Hypertext Transfer Protocol (HTTP) JavaScript Object Notation (JSON) routers, Cloudflare Workers `PromiseServerDo`, `PromiseWorkerDo`, `PromiseEdgeRouter`, `examples/cf-promise`, Durable Object (DO) migration forwarding in `foundation_sandbox`, and the Cloudflare deployment guide.
8. **Story 8 (PR #3057)**: `feat/story-08-delayed-promises-and-schedules` — Complete. This unit adds delayed promises (`start_at`), recurring cron schedules, `tick_schedules`, lossless wire errors, native Valtron scheduling (`PromiseSchedulerTask`), and Cloudflare DO `alarm()` wakeups.
9. **Story 9 (PR #3057)**: `feat/story-09-retries-and-quarantine` — Complete. This unit adds `ErrorTrace` retryability, `RetryPolicy` deterministic backoff, per-`(action_name, version, root_scope)` quarantine across stores, Protocol Buffers (Protobuf) and ConnectRPC bindings, HTTP JSON `/v1/quarantines` routes, `RemotePromiseTransport` quarantine methods, and DO alarm sync on `SettleTask`.
10. **Story 10 (PR #3057)**: `feat/story-10-ancestry-group-id` — Complete. This unit adds flat `ancestry_group_id`, `AncestrySnapshot`, `get_ancestry_latest`, `TaskContext::ancestry_latest`, SQLite and PostgreSQL partial indexes, Protobuf and ConnectRPC bindings, HTTP JSON `/v1/ancestry/:group_id` routes, and `RemotePromiseTransport::get_ancestry_latest`.
11. **Story 11**: `feat/rename-foundation-durables` — In progress. This unit moves `foundation_core::durable::shared` into `foundation_core::durable::streams` with no compatibility re-exports, updates all workspace and integration imports directly, and renames `backends/foundation_promise` to `backends/foundation_durables` with a `promises` module.

## Completed Verification (Stories 8 through 10, PR #3057)

- Formatting: `cargo fmt` check passes cleanly.
- Linting: `cargo clippy --offline --all-targets -- -D warnings` passes with zero warnings.
- Server acceptance suite: `29/29` scenarios pass across in-process ConnectRPC, HTTP/1.1, HTTP/2, HTTP/3, and plain HTTP JSON.
- WebAssembly (WASM) checks: `wasm-client` and `worker` targets compile cleanly for `wasm32-unknown-unknown`.
- Cloudflare Worker release build: `worker-build --release -- --offline` builds `examples/cf-promise` cleanly.
- Live Cloudflare Edge proof: `ewe_sandbox deploy --host promise-demo --name cf-promise` deploys `PromiseServerDo` and `PromiseWorkerDo` with SQLite migration `v1`, registers three worker DOs, settles `order-100` to `Resolved`, and returns all 10 SQLite audit events.
- Lockfile verification: `cargo run --offline --locked -p foundation_ci -- check-lockfiles` passes across all checked manifests.
