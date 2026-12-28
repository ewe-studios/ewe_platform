# Progress

## Active unit

Story 3 (`03-durable-task-client`) — Complete and verified across macOS, Kiri Linux, and WebAssembly.

## Pull Request Status

1. **Story 1 (PR #3042)**: **MERGED** into `master` (`91eb4f043`).
2. **Story 2 (PR #3044)**: **MERGED** into `refactor/foundation-db-store-layout`.
3. **`foundation_db` restructure + Story 2 (PR #3043)**: **OPEN & `MERGEABLE`** (`refactor/foundation-db-store-layout` -> `master`, `ebaf00e25`).
4. **Story 3 (new PR)**: `feat/story-03-durable-task-client` -> `refactor/foundation-db-store-layout` — `PromiseTransport`, `LocalStoreTransport<S>`, `DurableAction`, `DurableTaskClient<T>`, `ExecutionBuilder`, `RemoteScheduleBuilder`, `TaskHandle<T>`, versioned `CompactId`, and `foundation_errstacks::ErrorTrace<ClientError>`.

## Completed Verification (Story 3)

- `foundation_core`: `137/137` tests pass on macOS and Kiri Linux (`19` Story 3 `promise_client` + `17` Story 2 + `101` Story 1), `2/2` WebAssembly checks pass, `0` Clippy warnings.
- `foundation_db`: `26/26` Rusqlite + Turso, `26/26` Libsql + Turso on macOS; `100/100` on Kiri Linux (`26` `sql_promise_store_tests` including `durable_task_client`); `6/6` WebAssembly checks pass; `0` Clippy warnings.
- `cargo fmt --check` passes across `foundation_core` and `foundation_db`.

## Next

- Review and merge PR #3043 -> Story 3 PR, or start Story 4 (`#[valtron::durable_task(version = ...)]` proc macro, `TaskContext`, and version-locked worker dispatch).
