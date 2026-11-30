# How resource packaging works

1. The build reads the resource file list and chooses the files for the target. [Manifest reader](../../src/bundler.rs)
2. It copies the selected files, keeps their declared names, and records the target. [File staging](../../src/build.rs)
3. The package puts the prepared files in its bundle or includes them in its binary.
4. The host supplies a reader. This reader opens a name and gives the caller chunks or a read error. [Resource reader](../../src/runtime.rs)

The build and reader use the same rules for resource names. Use forward slashes inside a name.
Keep names stable when you change the files for a target.

## Browser preparation and validation

Prepare browser files before Cargo builds the host. Preparation uses the browser features and turns off default features.
It records the project path, build type, tool versions, and options in a receipt.
The receipt also records a checksum for each file so the build can detect changes. [Browser preparation code](../../src/package/browser.rs)

`build_browser_from_manifest()` reads the receipt and checks the inputs and output artifacts.
A missing or changed receipt produces an error with a preparation command.
Repeat the preparation for the same package and build mode. Keep the Cargo target configuration from [build storage](../../../../docs/build-storage.md).

## Extend a producer or reader

- Give files from a new build tool stable names. Put the files for each target in their own directory.
- Verify that the build reads a new receipt. Check both build modes and the errors for changed inputs or outputs.
- Add a reader to the host context. Return errors when the reader opens a file or reads a later chunk.
- Add launch artwork through the [native launch asset settings](../../README.md#native-launch-assets).

Build and run the title example to check the path from the declared name to the bytes read by the program. [Resource walkthrough](../getting-started/index.md)
Use the [Todo build script](../../../../examples/ui_todo/build.rs) as the browser and mobile packaging reference.

[Resource manual](../index.md)
