# Specification 99 progress

## 8 December 2026

Status: the implementation is complete.
All listed verification commands pass.

## Completed work

1. Add `backends/foundation_buildtools/src/action_roles.rs`.
   The module has `resolve_roles`, `emit_action_roles`, and `emit_action_roles_with`.
2. Export the three functions from `foundation_buildtools`.
3. Add `backends/foundation_buildtools/tests/action_roles_tests.rs`.
   The file has six focused tests.
4. Add the seven public macros to `foundation_ui_runtime`.
   Add the `@not_items` arm to both copies of `__ewe_action_host!`.
5. Rewrite the runtime build script.
   It keeps `rerun-if-changed` and reads its own `action-*` features.
   It then calls `foundation_buildtools::emit_action_roles_with`.
6. Add `foundation_buildtools` as a path build-dependency.
7. Refactor `ui_todo`.
   Remove `HostRole`, `HostCache`, and `ActiveRole`.
   Put `ClientState` and `type Client` in the role macros.
   Add `client_filter` in one small `impl StoreState` block for each role.
   Define `install_cache` once for each role.
   Rename the hidden macro uses to `host!` and `mobile!`.
   Add a `dead_code` allow with a reason to the non-host client field.
8. Keep the behavior and the wire format.
   Add no Cargo feature.

## Files changed

- `backends/foundation_buildtools/src/action_roles.rs` (new)
- `backends/foundation_buildtools/src/lib.rs`
- `backends/foundation_buildtools/tests/action_roles_tests.rs` (new)
- `backends/foundation_ui_runtime/src/action/roles.rs`
- `backends/foundation_ui_runtime/build.rs`
- `backends/foundation_ui_runtime/Cargo.toml`
- `Cargo.lock`
- `examples/ui_todo/src/shared/mod.rs`
- `examples/ui_todo/src/shared/countdown.rs`
- `examples/ui_todo/src/shared/countdown/host/mod.rs`
- `examples/ui_todo/src/shared/pending/mod.rs`
- `examples/ui_todo/src/shared/pending/host.rs`

## Verification

- `cargo test -p foundation_buildtools --test action_roles_tests`: 6 passed.
- `cargo check -p foundation_ui_runtime`: pass.
- `cargo check -p foundation_ui_runtime --features action-server`: pass.
- `cargo check -p foundation_ui_runtime --features action-browser`: pass.
- `cargo check -p foundation_ui_runtime --features action-mobile`: pass.
- `cargo test -p ui_todo --features server --test actions`: 16 passed.
- `cargo check -p ui_todo --features mobile --lib`: pass.
- `cargo check -p ui_todo --lib` (default server features, non-host path): pass.

## Environment note

Run `ewe_ui browser-prepare` before a `ui_todo` server build.
Without the browser receipt, the `ui_todo` build script stops.

The worktree checkout had about 200 corrupt tracked files.
The corrupt files were under `foundation_auth` through `foundation_ci`.
I restored them from the git index.
The corrupt files did not include the files that I edited.

The `/Volumes/Outside` volume unmounted during the work.
It is an external HFS disk.
I mounted it again with `diskutil mount /dev/disk4s1`.

After the remount, the resource publisher swap rename fails with
`Operation not supported (os error 45)` when a destination exists.
Remove the stale `debug/public/ui_todo` and `debug/build/ui_todo/*/out/resources`
directories before a `ui_todo` build.
The publisher then uses the plain rename fallback.
