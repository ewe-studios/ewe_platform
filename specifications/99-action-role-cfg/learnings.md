# Specification 99 learnings

## 8 December 2026

A build-script cfg stays inside its package. A consumer cannot read it.
A `macro_rules!` macro keeps complete items only. It cannot keep a struct field.
The runtime's role set can be wider than the app's features when a dev-dependency enables extra roles.
For that reason, `ui_todo` keeps the runtime macros as its single source of the decision.

The `@not_items` arm gives the `not_host!` gate.
The enabled copy removes the items. The disabled copy keeps them.

`server!` and `not_host!` differ when a build enables both the host role and the server role.
`server!` depends on `ewe_action_server`.
`not_host!` depends on the absence of `ewe_action_host`.

`emit_action_roles` reads `CARGO_FEATURE_WEB`, not `CARGO_FEATURE_BROWSER`.
The runtime build script passes explicit booleans to `emit_action_roles_with`.

The `ui_todo` build script needs a browser preparation receipt.
Run `ewe_ui browser-prepare` before a server build in a fresh worktree.
The receipt tracks each package source file.
Run `browser-prepare` again after each source edit.

A fresh worktree can hold corrupt tracked files.
Compare each file with its index blob to find them.
Restore a corrupt file from its index blob with `git cat-file blob`.
A contiguous block of corrupt files can mean a disk or volume fault.
Check the volume mount before a long build.

The HFS volume returns `ENOTSUP` for `renameatx_np` with `RENAME_SWAP`.
The resource publisher uses that call when the destination exists.
Remove the stale resource destinations to use the plain rename fallback.
