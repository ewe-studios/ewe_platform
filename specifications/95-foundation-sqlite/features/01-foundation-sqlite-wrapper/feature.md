---
feature: "Safe SQLite wrapper"
status: "draft"
priority: "high"
model: "sonnet"
crates: ["foundation_sqlite"]
---

# Feature 1. Safe SQLite wrapper

_Written in American Standard Code for Information Interchange (ASCII) Simplified Technical English (STE)._

**Terms.** A wrapper is the safe Rust layer over the C engine. A cursor is the object that reads rows from one prepared statement.

## User flow

A wasm crate author adds one dependency.
The author opens a connection and runs Structured Query Language (SQL).
The author reads typed values and writes no `unsafe` code.
The author writes no JavaScript.

```mermaid
sequenceDiagram
    participant C as Caller
    participant W as foundation_sqlite
    participant E as sqlite-wasm-rs
    C->>W: Connection::open_in_memory()
    W->>E: sqlite3_open_v2
    C->>W: execute(sql, params)
    W->>E: prepare, bind, step, finalize
    C->>W: query(sql, params)
    W-->>C: Rows cursor
    C->>W: next_row()
    W->>E: sqlite3_step and column reads
    W-->>C: Row with copied values
```

One call owns one statement. The cursor reads rows lazily.

**Synchronous by design.** The engine is a direct C call. `wasm32-unknown-unknown` has one thread.
An `async` signature adds no concurrency, so the wrapper has no async method.
A query runs to completion. The caller gets one result and no hidden yield point.

## Package and dependencies

1. Add `tools/sqlite-wasm-rs` as a submodule and pin it at tag `v0.6.3`.
2. Create `backends/foundation_sqlite` with version `0.0.1` and the workspace edition.
3. Declare `sqlite-wasm-rs` once in the root `Cargo.toml`:

```toml
sqlite-wasm-rs = { version = "=0.6.3", default-features = false }
```

3. Add the crate dependency for the target only:

```toml
[target.'cfg(all(target_arch = "wasm32", target_os = "unknown"))'.dependencies]
sqlite-wasm-rs = { workspace = true, features = ["wasm-bindgen"] }
foundation_compact = { workspace = true }
```

4. On every other target, export no items. The crate root carries a module comment that explains the target gate.
5. Reject `target_feature = "atomics"` with `compile_error!`. The engine sets `SQLITE_THREADSAFE=0`, so no shared build is valid.
6. Keep the crate at zero clippy warnings. Add `#![warn(missing_docs)]`.
7. Put every `unsafe` block in this crate only. Add a `// SAFETY:` comment that names the invariant.

## Implementation contract

1. `Connection` owns `Arc<ConnectionInner>`. The inner type holds the `sqlite3*` and closes it in `Drop`.
2. `Connection::open` calls `sqlite3_open_v2` with the configured name and `READWRITE | CREATE | URI`. The default virtual file system (VFS) is `memvfs`.
3. `Connection::open` applies `sqlite3_busy_timeout`, `PRAGMA foreign_keys`, and `PRAGMA journal_mode`.
4. `execute` prepares one statement, binds the values, steps it once, and finalizes it. It returns `sqlite3_changes64`.
5. `query` prepares one statement and returns `Rows`. `Rows` owns the statement and a connection handle.
6. `Rows::next_row` steps once. On `SQLITE_ROW` it copies every value. On `SQLITE_DONE` it returns `None`.
7. `Rows::columns` reads the column names once, on the first call.
8. `Rows` finalizes the statement in `Drop`. It also releases its connection handle.
9. `Iterator for Rows` yields `Result<Row, SqliteError>` and stops at the first error.
10. `execute_batch` loops on `sqlite3_prepare_v2` and its tail pointer. It runs each non-empty statement.
11. `transaction` runs `BEGIN IMMEDIATE`. `commit` runs `COMMIT`. `rollback` runs `ROLLBACK`.
12. A `Transaction` that drops without a finish runs `ROLLBACK` and ignores the result.
13. `Transaction` counts its open cursors. `commit` returns an error when a cursor is open.
14. `Value` maps to `sqlite3_bind_*` and `sqlite3_column_*`. Text uses `SQLITE_UTF8` and `SQLITE_TRANSIENT`.
15. `FromValue` and `ToValue` cover `i64`, `i32`, `u32`, `u64`, `f64`, `bool`, `String`, `&str`, `Vec<u8>`, `&[u8]`, and `Option<T>`.
16. `u64` and `u32` convert through `i64` and fail with `SqliteError` when the value is too large.
17. `SqliteError::Engine` keeps the code, extended code and message. `SqliteError` implements `Display`, `Debug`, `std::error::Error`, and `is_busy`.
18. `export` calls `sqlite3_serialize` for schema `main`, copies the bytes, and frees the buffer with `sqlite3_free`.
19. `import` allocates with `sqlite3_malloc64`, copies the bytes, and calls `sqlite3_deserialize` with `FREEONCLOSE | RESIZEABLE`.
20. `export` returns an error when a transaction is open. The caller must export between operations.
21. `pragma` and `set_pragma` accept only a bare name from `[A-Za-z_][A-Za-z0-9_]*`. They reject every other string.
22. `Config::default` uses `":memory:"`, 5 seconds, foreign keys on, and `JournalMode::Delete`.
23. `journal_mode` accepts `Delete`, `Persist`, `Memory` and `Off`. `Wal` is absent from the type.
24. The crate sets no process-wide state. Two connections are independent.

## Error handling

| Situation | Result |
|---|---|
| SQL text is invalid | `SqliteError` with `SQLITE_ERROR` |
| A unique key repeats | `SqliteError` with `SQLITE_CONSTRAINT` |
| The database is locked | `SqliteError` with `SQLITE_BUSY` and `is_busy() == true` |
| A value has the wrong type | `SqliteError` with `SQLITE_MISMATCH` |
| A column index is absent | `SqliteError` with `SQLITE_RANGE` |
| A row stream is open at commit | `SqliteError` with `SQLITE_BUSY` |

The error message holds the engine text. It never holds a bound value.

## Tests

Place the tests in `tests/sqlite/mod.rs` with child modules. Add a `[[test]]` entry that names that path.

| Module | Cases |
|---|---|
| `connection` | Open, create, insert, select, update, delete, and typed column reads. |
| `params` | Every `Value` variant, `Option`, and binary blobs with a zero byte. |
| `cursor` | Lazy reads, column names, early drop, and a second statement on the same connection. |
| `transaction` | Commit, rollback, drop rollback, and a commit with an open cursor. |
| `batch` | Two statements in one text, an empty statement, and a failing second statement. |
| `errors` | Unique violation, syntax error, bad column index, and a large `u64`. |
| `export` | Export, import, and a row comparison before and after. |
| `config` | Busy timeout, foreign keys, and the journal mode through `pragma`. |

Run the suite in Deno first, then in Chromium. Both hosts supply `crypto` and the memory VFS.

## Done when

- The crate builds for `wasm32-unknown-unknown` and compiles to an empty library elsewhere.
- Every test case passes in Deno and Chromium.
- No caller needs `unsafe`.
- `cargo clippy -p foundation_sqlite --all-targets -- -D warnings` reports no warning.
