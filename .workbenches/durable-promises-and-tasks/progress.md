# Progress

## Active unit

Story 5 (`05-child-steps-and-handles`) — Complete and verified across macOS, Kiri PostgreSQL 16, and WebAssembly (WASM).

## Pull Request Status

1. **Story 1 (Pull Request (PR) #3042)**: **MERGED** into `master`.
2. **Story 2 (PR #3044)** and **`foundation_db` restructure (PR #3043)**: **MERGED** into `master`.
3. **Story 3 (PR #3046)**: `feat/story-03-durable-task-client` -> `master` (`OPEN`, `MERGEABLE`).
4. **Story 4**: `feat/story-04-task-authoring-and-workers` — Complete.
5. **Story 5**: `feat/story-05-child-steps-and-handles` — Complete (`ChildExecutionBuilder`, `ChildScheduleBuilder`, `ChildHandle`, non-detached ancestor deadline expansion, `max_deadline_duration_ms` 24-hour default with `effective_start`, taskless-child crash resurrection via `lock_task`, `settled_by` audit field, `child_steps_and_replay` Structured Query Language (SQL) driver suite, and `durable_promises_workflow` example).

## Completed Verification (Story 5)

- `foundation_core` WebAssembly (`wasm32-unknown-unknown`): `5/5` valid feature sets pass (`--no-default-features --features std`, `--features valtron`, `--no-default-features --features std,multi`, `--no-default-features --features std,js-foundation-wasm`, and `--no-default-features --features std,js-wasmbindgen`). Bare `--no-default-features` intentionally fails with `compile_error!` because `foundation_core` requires `std`.
- `foundation_db` WebAssembly (`wasm32-unknown-unknown`): `9/9` valid feature sets pass (`--no-default-features`, `do-sql`, `d1`, `d1,do-sql`, `wasm`, `wasm-bindgen-storage`, `browser-storage`, `rusqlite-browser`, and `rusqlite-worker`). All `10/10` Continuous Integration (CI) `wasm-runs` across `foundation_core` and `foundation_db` pass.
- `foundation_macros`: `cargo clippy --offline -p foundation_macros --all-targets -- -D warnings` passes with `0` warnings.
- Live Kiri PostgreSQL 16 (`postgres:16-alpine`): `15/15` tests in `sql_promise_store_tests` (`postgres_driver_tests`, including `child_steps_and_replay`) pass in `4.33s`.

## Upcoming Roadmap

1. **Story 6**: Append-Only Audit Log and History Queries (`durable_promise_audit_events`).
2. **Story 7**: Authoritative Promise Server in a new `foundation_promise` crate. This crate supports Hypertext Transfer Protocol (HTTP) 1.1, HTTP/2, HTTP/3, Connect Remote Procedure Call (ConnectRPC), Cloudflare Workers, and Cloudflare Durable Objects.
