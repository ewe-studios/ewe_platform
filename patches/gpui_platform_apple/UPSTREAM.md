# Upstream patch for gpui_platform_apple 0.3.0

Status: not yet filed upstream. File it before the patch is removed.

- Upstream: https://github.com/zed-industries/gpui
- Release: `gpui_platform_apple` 0.3.0, published 2026-12-09.
- Version control commit in the package archive:
  `531fd5df2f7fb9c6f8406f885c5254dfa5755ba9`.

The patch changes `build.rs` and removes the `serde_json` build dependency.
Nothing reads the metadata output after the change.
The crate sources, the other manifest dependencies, and the license are the same
as the crates.io release.

## Issue text

**Title:** The `gpui_platform_apple` build script deadlocks the shared Cargo
package-cache lock

`build.rs` calls `find_gpui_crate_dir`. If no sibling `../gpui` checkout exists,
the function runs `cargo metadata` as a child process. The parent Cargo process
holds the package-cache lock for the whole build. The child waits for the same
lock. The build stops with no progress, and every local Cargo command that uses
the same package cache waits too.

One observed wait tree: `cargo test` 63417, build script 83771, nested
`cargo metadata` 83788. The lock stayed held for more than 20 minutes.

A registry source tree already contains the `gpui` package. Cargo unpacks it as
a sibling of this crate in `<cargo-home>/registry/src/<registry>/`. A patched
copy of the crate sits outside that tree, so the patch also searches the
registry source roots under `CARGO_HOME` and `HOME`.

**Fix:** read the `gpui` source path from Cargo's environment variables and the
registry directory layout. Do not start a nested Cargo command from a build
script.

## Removal

The patch applies only inside this workspace. A user of a published crate gets
the unpatched registry package.

Bump `gpui`, `gpui_platform`, and `gpui_platform_apple` together when upstream
publishes a release without the nested call. Remove this directory and the
`[patch.crates-io]` entry in the same change.
