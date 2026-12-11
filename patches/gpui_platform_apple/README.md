# gpui_platform_apple patch

This directory is a vendored copy of the crates.io release
`gpui_platform_apple` 0.3.0. The root `Cargo.toml` replaces the registry
package with this copy.

The build script no longer runs `cargo metadata`. The parent Cargo process holds
the shared package-cache lock during the build. The nested command waited for
the same lock, so the build deadlocked and blocked other local Cargo commands.

See `UPSTREAM.md` for the upstream report and the full reason.
