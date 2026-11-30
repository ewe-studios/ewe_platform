# How resource packaging works

1. The [bundler](../../src/bundler.rs) reads the manifest and selects the target and inputs.
2. The [stager](../../src/build.rs) maps stable resource names to staged files and records the target.
3. The application embeds or copies the staged files into the host package.
4. The host installs a [resource reader](../../src/runtime.rs). The reader opens each name and returns chunks or a read error.

Build and runtime code share the resource name rules. Use forward slashes for names within the package.
Changing a target must preserve the resource names that callers use.

## Browser preparation and validation

The [browser package code](../../src/package/browser.rs) prepares each browser artifact before the outer Cargo build.
It selects browser Cargo features with defaults disabled. The preparation stores the files and prints the receipt path.
It uses the selected package's canonical path, build mode, tool versions, options, and file checksums to identify the result.

`build_browser_from_manifest()` reads the receipt and checks the inputs and output artifacts.
A missing or changed receipt produces an error with a preparation command.
Repeat the preparation for the same package and build mode. Keep the Cargo target configuration from [build storage](../../../../docs/build-storage.md).

## Extend a producer or reader

- Register producer files under stable names. Keep each target's staging destination separate.
- Keep the receipt valid across preparation and consumption. Check changed inputs, changed artifacts, and the development and release modes.
- Install a new reader in the host context. Return open errors and later read errors to the caller.
- Add launch artwork through the [native launch asset settings](../../README.md#native-launch-assets).

Use the [bundler tests](../../tests/bundler.rs), [staging tests](../../tests/staging.rs), and [runtime tests](../../tests/runtime.rs).
Use the [Todo build script](../../../../examples/ui_todo/build.rs) as the browser and mobile packaging reference.

[Resource manual](../index.md)
