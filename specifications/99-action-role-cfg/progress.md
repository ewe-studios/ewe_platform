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
7. Migrate `ui_todo` to app-local role cfgs.
   Remove `HostRole`, `HostCache`, and `ActiveRole`.
   The app build script calls `emit_action_roles_with`.
   The browser role is `CARGO_FEATURE_WEB` or `CARGO_FEATURE_BROWSER_TESTS`.
   `ClientState` is always defined. Its host fields have `#[cfg(ewe_action_host)]`.
   `StoreState.client` has type `ClientState` in every build.
   `snapshot` reads `self.client.filter.clone()`.
   `install_cache` gates the host calls with `#[cfg(ewe_action_host)]` on each statement.
   Every other role gate uses `#[cfg(ewe_action_*)]` on the item.
8. Align the test features.
   The manifest removes the all-roles dev-dependency.
   The `browser-tests` feature enables the runtime browser role.
   The `actions` test requires `browser-tests`.
9. Add the CI runs for `ui_todo`.
   `runs` and `clippy-runs` are `["", "browser-tests"]`.
   The empty run keeps the non-host server path covered.
   The `browser-tests` run keeps the `actions` test covered.
10. Keep the behavior and the wire format.
   Add no Cargo feature.
11. Refresh the nested lockfiles.
   A new build-dependency changes every nested lockfile that depends on the runtime.
   Run `cargo metadata --offline` in each nested package.

## Files changed

- `backends/foundation_buildtools/src/action_roles.rs` (new)
- `backends/foundation_buildtools/src/lib.rs`
- `backends/foundation_buildtools/tests/action_roles_tests.rs` (new)
- `backends/foundation_ui_runtime/src/action/roles.rs`
- `backends/foundation_ui_runtime/build.rs`
- `backends/foundation_ui_runtime/Cargo.toml`
- `Cargo.lock`
- `examples/ui_todo/Cargo.toml`
- `examples/ui_todo/build.rs`
- `examples/ui_todo/src/shared/mod.rs`
- `examples/ui_todo/src/shared/countdown.rs`
- `examples/ui_todo/src/shared/countdown/host/mod.rs`
- `examples/ui_todo/src/shared/pending/mod.rs`
- `examples/ui_todo/src/shared/pending/host.rs`
- `ci/packages.toml`
- The nested lockfiles under `backends/foundation_ui_runtime/tests/fixtures`, `backends/foundation_wasm_ui`, and `examples/platform_*`.
- `integration/durable_transport_matrix/tests/transport_matrix.rs`

## Verification

- `cargo test -p foundation_buildtools --test action_roles_tests`: 6 passed.
- `cargo check -p foundation_ui_runtime`: pass.
- `cargo check -p foundation_ui_runtime --features action-server`: pass.
- `cargo check -p foundation_ui_runtime --features action-browser`: pass.
- `cargo check -p foundation_ui_runtime --features action-mobile`: pass.
- `cargo test -p ui_todo --features browser-tests --test actions`: 16 passed.
- `cargo check -p ui_todo --features browser-tests --lib`: pass.
- `cargo check -p ui_todo --features mobile --lib`: pass.
- `cargo check -p ui_todo --lib`: pass.

## CI blocker

The full CI run exposed a pre-existing feature-gate bug in
`integration/durable_transport_matrix`. Its test imports the native
drivers without the `native-drivers` gate.
The test now gates on that feature. Issue 1668.

The full CI run also enabled the `do-driver` feature in the feature powerset.
That test needs `wrangler` and `worker-build`, which the package job lacks.
The package entry now disables the powerset and runs the two meaningful
feature sets explicitly. Issue 1672.

The standalone wasm examples do not inherit the root `uat` profile.
The `examples` package now sets `CARGO_PROFILE_UAT_INHERITS=dev`. Issue 1673.

The `foundation_ai` powerset enabled the CUDA features, which need `nvcc`.
The package now disables the powerset. Issue 1674.

## Environment note

Run `ewe_ui browser-prepare` before a `ui_todo` build.
The receipt tracks each source file and the manifest.
Run `browser-prepare` again after each source or manifest edit.

A manifest change needs a lock update.
Run `cargo metadata --offline` before the next `--locked` command.

The worktree checkout had about 200 corrupt tracked files.
The corrupt files were under `foundation_auth` through `foundation_ci`.
I restored them from the git index.
The corrupt files did not include the files that I edited.

The `/Volumes/Outside` volume unmounted during the work.
It is an external HFS disk.
I mounted it again with `diskutil mount /dev/disk4s1`.

After the remount, the resource publisher swap rename fails with
`Operation not supported (os error 45)` when a destination exists.
Remove `/Volumes/Outside/cargo-target/debug/public/ui_todo` before each
`ui_todo` feature set.
The publisher then uses the plain rename fallback.
