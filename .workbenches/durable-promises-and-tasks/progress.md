# Progress

## Active unit

Story 2 (`02-attached-documents`) — Complete and verified across macOS, Kiri Linux, live PostgreSQL 16, and WebAssembly.

## Pull Request Stack

1. **Story 1 (PR #3042, ready for review)**: `durable-promises-and-tasks` -> `master` — Core durable promises, lowercase Base32 intent-scoped naming, benchmarks, and SQL/PostgreSQL `PromiseStore`.
2. **Follow-up `foundation_db` restructure (PR #3043, ready for review)**: `refactor/foundation-db-store-layout` -> `durable-promises-and-tasks` — Scopes `foundation_db` into `engines/` and `stores/<purpose>/{shared/, sqlite/, postgres/}` with per-domain SQLite and PostgreSQL migrations.
3. **Story 2 (new PR)**: `feat/story-02-attached-documents` -> `refactor/foundation-db-store-layout` — `PromiseDocument`, `DocumentMetadata`, `document_version` replay protection, `UpdateDocumentRequest`, `PromiseStore::update_document`, and updated `01-setup-tables.sql` (SQLite + PostgreSQL).

## Completed Verification (Story 2)

- `foundation_core`: `117/117` tests pass on macOS and Kiri Linux (`17` Story 2 `promise_documents` + `100` Story 1), `2/2` WebAssembly checks pass, `0` Clippy warnings.
- `foundation_db`: `96/96` tests pass on Kiri Linux (`22` `sql_promise_store_tests` across Rusqlite and Turso), `22/22` Libsql + Turso pass on macOS, `6/6` `postgres_migrations_tests` + `22/22` `sql_promise_store_tests` pass against live Kiri PostgreSQL 16, `6/6` WebAssembly checks pass, `0` Clippy warnings.
- `cargo fmt --check` passes across `foundation_compact`, `foundation_core`, and `foundation_db`; `0` incomplete-code matches.

## Next

- Review and merge PR #3042 -> PR #3043 -> Story 2 PR, or start Story 3 (durable task client and execution modes).
