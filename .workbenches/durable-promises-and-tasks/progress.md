# Progress

## Active unit

Story 1 (`01-core-durable-promises-and-tasks`) — Core lifecycle, intent-scoped naming + benchmarks, and SQL `PromiseStore` (SQLite family + PostgreSQL) complete and verified.
Pull request: https://github.com/ewe-studios/ewe_platform/pull/3042 (draft, `durable-promises-and-tasks` -> `master`).

## Completed

- **Feature 01 (`01-promise-and-task-lifecycle`)**: complete and verified across macOS, Kiri Linux, WebAssembly, Clippy, and `rustfmt`.
- **Feature 02 (`02-intent-scoped-naming`)**: complete and verified with lowercase name normalization, 26-character lowercase Base32 `CompactId`, backend-owned `NameLimits`, `CreateOutcome` / `BoundCreateOutcome<S>`, `Waker`-backed `wait_settled`, Resonate-inspired conformance matrix (`WF1`–`WF6`, `CS1`–`CS4`, `MT1`–`MT5`), and 9 Criterion benchmarks.
- **SQL `PromiseStore` & PostgreSQL (`foundation_db`)**:
  - Added `SqlDialect` (`Sqlite`, `Postgres`), dialect-aware `MigrationRunner`, and optional non-WASM `PostgresStore` (`postgres 0.19.15`).
  - Added `backends/foundation_db/src/stores/durable_promises/` (`shared/store.rs`, dialect-scoped `sqlite/migrations/files/01-setup-tables.sql` and `postgres/migrations/files/01-setup-tables.sql`, and engine submodules `turso`, `rusqlite`, `libsql`, `d1`, `cf_do`, `postgres`).
  - Verified one shared `PromiseStoreDriver` spec live against Turso (`10/10`), Rusqlite (`10/10`), Libsql (`10/10`), and live Kiri `postgres:16-alpine` (`10/10`).
  - Verified across all targets: `6/6` `foundation_db` WebAssembly checks, `2/2` `foundation_core` WebAssembly checks, `100/100` Kiri Linux `foundation_core` tests, `75/75` Kiri Linux `foundation_db` tests, `clippy --all-targets -- -D warnings` (0 warnings), `cargo fmt --check` (0 diffs), and 0 incomplete-code matches.

## Next

- Mark PR #3042 ready for review and merge Story 1.
- Follow-up PR 1: Restructure remaining existing `foundation_db` stores (`documents`, `auth`, `rate_limit`, `state`, `kv`, `blobs`) into the `stores/<purpose>/{shared/, sqlite/, postgres/}` and `engines/` layout.
- Follow-up Story 2: Attached documents (`document_blob`, `document_metadata`).
