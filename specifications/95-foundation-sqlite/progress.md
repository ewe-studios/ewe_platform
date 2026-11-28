# Progress. Specification 95. Foundation SQLite

_Written in Simplified Technical English (STE)._

## Status

The specification is a draft. No implementation has started.
The branch is `spec/95-foundation-sqlite`. The worktree is `.worktrees/foundation-sqlite`.

## What landed

1. A review of `sqlite-wasm-rs` 0.6.3, `rsqlite-vfs` 0.2.0 and `sqlite-wasm-vfs` 0.3.0.
2. A review of the `foundation_db` traits, wasm module, SQL stores, migrations and test harnesses.
3. The design in [requirements](requirements.md), with 11 recorded decisions.
4. Four feature files with contracts, error rules and test tables.
5. The [learnings](learnings.md) record, including the rejected native engine option.

## Owner decisions

| Date | Decision |
|---|---|
| 2026-11-29 | Scope is `wasm32-unknown-unknown` only. Native hosts keep libsql and Turso. |
| 2026-11-29 | Persistence ships in two stages: snapshots to IndexedDB, then OPFS in a dedicated worker. |

## Next

1. The owner approves the specification.
2. A worker starts feature 1 on the `spec/95-foundation-sqlite` branch.
3. Feature 2 starts after feature 1 passes its wasm suites.
4. Features 3 and 4 follow in order.

## Feature status

| Feature | Status | Remaining |
|---|---|---|
| 1. Wrapper crate | Not started | The crate, the FFI layer, and the Deno and Chromium suites. |
| 2. Store backend | Not started | The store, four traits, documents, provider arm, and contract suites. |
| 3. Snapshots | Not started | Byte operations, the snapshot store, the policy, and the user interface provider. |
| 4. OPFS worker | Not started | OPFS install, the worker host, the client, and the browser suites. |
