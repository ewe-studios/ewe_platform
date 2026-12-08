# Specification 99 learnings

## 8 December 2026

A build-script cfg stays inside its package. A consumer cannot read it.
A `macro_rules!` macro keeps complete items only. It cannot keep a struct field.
The runtime's role set can be wider than the app's features when a dev-dependency adds roles.
For that reason, the app now writes its own role cfgs and gates its fields.

The app build script must read the same features as the runtime build script.
`ui_todo` sets browser for `web` and `browser-tests`.
It sets mobile for `mobile` and server for `server`.
The runtime sees the same set through the feature graph.

The `browser-tests` feature must enable `foundation_ui_runtime/action-browser`.
Without it, the app and the runtime disagree on the host role.
The all-roles dev-dependency hides that disagreement. Remove it.

A manifest change needs a lock update.
Run `cargo metadata --offline` before the next `--locked` command.

A test with `required-features` does not run under the default `runs` entry.
Add the required feature to `runs` and `clippy-runs` to keep CI coverage.

A new build-dependency changes every nested lockfile that depends on the crate.
Run `cargo metadata --offline` in each nested package.
The `check-lockfiles` CI step lists each stale lockfile.

`cargo hack --mutually-exclusive-features` needs two or more features.
A one-feature group is an error. Disable the powerset and list the runs.

A standalone workspace does not inherit the root `[profile.uat]`.
Set `CARGO_PROFILE_UAT_INHERITS=dev` for its commands.

A feature powerset can enable a toolchain feature that the image lacks.
Disable the powerset for a package with an optional toolchain feature.

`#[action(host, mobile)]` selects the mobile gate, not the host gate.
So `pending::restore` stays behind `ewe_action_mobile`.

The `ui_todo` build script needs a browser preparation receipt.
Run `ewe_ui browser-prepare` before a build in a fresh worktree.
The receipt tracks each source file and the manifest.
Run `browser-prepare` again after each source or manifest edit.

A fresh worktree can hold corrupt tracked files.
Compare each file with its index blob to find them.
Restore a corrupt file from its index blob with `git cat-file blob`.
A contiguous block of corrupt files can mean a disk or volume fault.
Check the volume mount before a long build.

The HFS volume returns `ENOTSUP` for `renameatx_np` with `RENAME_SWAP`.
The resource publisher uses that call when the destination exists.
Remove the stale public resource destination to use the plain rename fallback.
