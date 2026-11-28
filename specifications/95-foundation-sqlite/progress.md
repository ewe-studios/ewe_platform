# Progress. Specification 95. Foundation SQLite

_Written in Simplified Technical English (STE)._

## Status

The specification is a draft. No implementation has started.
The branch is `spec/95-foundation-sqlite`. The worktree is `.worktrees/foundation-sqlite`.

## What landed

1. A review of `sqlite-wasm-rs` 0.6.3, `rsqlite-vfs` 0.2.0 and `sqlite-wasm-vfs` 0.3.0.
2. A review of `@sqlite.org/sqlite-wasm` 3.54.1-build1 and its database interface.
3. A review of the `foundation_db` traits, wasm module, SQL stores, migrations and test harnesses.
4. A review of the `foundation_wasm` host ABI and the `foundation_wasm_ui` runtime bundle.
5. The design in [requirements](requirements.md), with 14 recorded decisions.
6. Four feature files with contracts, error rules and test tables.
7. The [learnings](learnings.md) record, including the rejected native engine option.

## Owner decisions

| Date | Decision |
|---|---|
| 2026-11-29 | Scope is `wasm32-unknown-unknown` only. Native hosts keep libsql and Turso. |
| 2026-11-29 | Provide two engines: static `sqlite-wasm-rs` and browser `sqlite-wasm`. |
| 2026-11-29 | Track both upstream projects as git submodules under `tools/`. |

## Next

1. The owner approves the specification.
2. A worker starts feature 1 on the `spec/95-foundation-sqlite` branch.
3. Feature 2 starts after feature 1 passes its Wasm suites.
4. Feature 3 is independent and can run in parallel with feature 2.
5. Feature 4 starts after features 1 and 3 pass.

## Feature status

| Feature | Status | Remaining |
|---|---|---|
| 1. Static wrapper | Not started | The crate, the FFI layer, and the Deno and Chromium suites. |
| 2. Store backend | Not started | The store, four traits, documents, provider arm, and contract suites. |
| 3. Browser runtime | Not started | The adapter, the vendored library, and the bundle entries. |
| 4. Browser wrapper | Not started | The host-function call, the async reply, and the Node and browser suites. |
