# Progress

## Active unit

Story 4 (`04-task-authoring-and-workers`) — Complete and verified across macOS, Kiri Linux, and WebAssembly.

## Pull Request Status

1. **Story 1 (PR #3042)**: **MERGED** into `master`.
2. **Story 2 (PR #3044)** & **`foundation_db` restructure (PR #3043)**: **MERGED** into `master`.
3. **Story 3 (PR #3046)**: `feat/story-03-durable-task-client` -> `master` (open).
4. **Story 4 (new PR)**: `feat/story-04-task-authoring-and-workers` -> `feat/story-03-durable-task-client` — `#[valtron::durable_task]`, `TaskContext`, `ActionRegistry`, `DurableWorker`, `DurableWorkerBuilder`, `TaskExecutor`, `ValtronTaskExecutor`, and `DurableTaskClient::task::<T>(payload)`.

## Completed Verification (Story 4)

- `foundation_core`: `151/151` tests pass on macOS and Kiri Linux (`14` Story 4 `promise_worker` + `19` Story 3 + `17` Story 2 + `101` Story 1), `2/2` WebAssembly checks pass, `0` Clippy warnings.
- `foundation_db`: `28/28` Rusqlite + Turso and `28/28` Libsql + Turso on macOS; `101/101` on Kiri Linux (`28` `sql_promise_store_tests` including `durable_worker_and_macro`); `6/6` WebAssembly checks pass; `0` Clippy warnings.
- `foundation_macros`: `0` Clippy warnings; `cargo fmt --check` passes across `foundation_macros`, `foundation_core`, and `foundation_db`.

## Next

- Move to Story 5 (child steps & handles: `ctx.create(...).execute()` / `.schedule()`, detached children, and idempotent replay) and then add runnable end-to-end examples.
