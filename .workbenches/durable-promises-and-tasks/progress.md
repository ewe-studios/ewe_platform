# Progress

## Active unit

Story 6 (`06-audit-log-and-history`) — Complete and verified across macOS, Kiri PostgreSQL 16, WebAssembly (WASM), and lockfiles.

## Pull Request Status

1. **Story 1 (Pull Request (PR) #3042)**: **MERGED** into `master`.
2. **Story 2 (PR #3044)** and **`foundation_db` restructure (PR #3043)**: **MERGED** into `master`.
3. **Story 3 (PR #3046)**: `feat/story-03-durable-task-client` -> `master` (`OPEN`, `MERGEABLE`).
4. **Story 4**: `feat/story-04-task-authoring-and-workers` — Complete.
5. **Story 5**: `feat/story-05-child-steps-and-handles` — Complete (`ChildExecutionBuilder`, `ChildScheduleBuilder`, `ChildHandle`, non-detached ancestor deadline expansion, `max_deadline_duration_ms` 24-hour default with `effective_start`, taskless-child crash resurrection via `lock_task`, `settled_by` audit field, `child_steps_and_replay` Structured Query Language (SQL) driver suite, and `durable_promises_workflow` example).
6. **Story 6**: `feat/story-06-audit-log-and-history` — Complete. This unit adds the append-only `durable_promise_audit_events` table with `seq BIGINT PRIMARY KEY`, deterministic `event_id`, and `ON DELETE RESTRICT`. It defaults `audit_heartbeats` to `false` and `max_audit_page_size` to `100`. It adds `root_scope` and `promise_id` queries with cursor pagination. It executes mutations and audit inserts atomically through `execute_batch_statements` across SQLite, Turso, Libsql, and PostgreSQL.

## Completed Verification (Story 6)

- Live Kiri PostgreSQL 16 (`postgres:16-alpine`): `16/16` tests in `sql_promise_store_tests` (`postgres_driver_tests`, including `audit_log_and_history`) pass in `2.79s`.
- `foundation_core` WebAssembly (`wasm32-unknown-unknown`): `2/2` targets pass (`--no-default-features --features std` and `--features valtron`).
- `foundation_db` WebAssembly (`wasm32-unknown-unknown`): `4/4` targets pass (`--no-default-features`, `do-sql`, `d1`, and `d1,do-sql`).
- Lockfile verification: `cargo run --locked -p foundation_ci -- check-lockfiles` passes across all `45` checked manifests.

## Next

1. **Story 7**: Authoritative Promise Server in the new `foundation_promise` crate. This server supports Hypertext Transfer Protocol (HTTP) 1.1, HTTP/2, HTTP/3, Connect Remote Procedure Call (ConnectRPC), Cloudflare Workers, and Cloudflare Durable Objects.
