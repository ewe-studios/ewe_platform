# Build the Apple Local language fixture

The fixture runs the Explorer actions on the device for [Story 01](../../stories/01-read-in-my-language/STORY.md).
This build starts from checkout `3b988b055486` on an Apple Silicon Mac with macOS 27.2.1 and Xcode 27.2 (27B52).
The iPhone simulator build is separate from the [language checks](apple-language.md).

## Prepare the fixture

Use the [Apple guide][guide] to generate the on-device starter.
Run the following commands from the assigned worktree.

```sh
workspace=$(git rev-parse --show-toplevel)
fixture="$workspace/.artefacts/apple-local-build"
mkdir -p "$fixture/tmp"
CARGO_HOME=/Volumes/MacSSD/worktrees/foundation_ui/cache TMPDIR="$fixture/tmp/" \
  "$workspace/target/debug/ewe_ui" new --name component_explorer --target ios \
  --app-id io.ewe.examples.componentexplorer.local --host on-device --output "$fixture"
```

1. Use the checkout Explorer crate with its default features disabled.
2. Point the generated Rust dependencies at their checkout packages.
3. Copy the checkout `Cargo.lock` into `application` and `native-core` as the starting resolution.
4. Link each generated package's `target` directory to the worktree `target`.
5. Copy the [Rust entry points][core] and [Swift launcher][launcher] into the generated project.
6. Append the [speech observer][observer] to the launcher.
7. Point the generated Xcode project at the checkout Swift package.

Use the exact `uniffi_bindgen` 0.32.2 crate source from the shared Cargo registry.
In the generated `native-core/Cargo.toml`, add a patch for its physical path.
This path avoids the registry link that triggers the Askama template include error in [issue 2101][issue].

```toml
[patch.crates-io]
uniffi_bindgen = { path = "/Volumes/MacSSD/rust/cache/registry/src/index.crates.io-1949cf8c6b5b557f/uniffi_bindgen-0.32.2" }
```

The fixture uses the configured worktree Cargo home, locks and target.
The patch affects only the generated fixture manifest. The cached source remains intact.

## Build without installing

The generated build script runs these commands from the worktree.
Its fixture-local `xcodebuild` wrapper adds `-jobs 2` for the Xcode project build.
The native preparation command builds bindings and both Apple library slices before Xcode packages the simulator app.

```sh
cd "$fixture/component_explorer"
CARGO_HOME=/Volumes/MacSSD/worktrees/foundation_ui/cache \
  CARGO_BUILD_JOBS=2 CARGO_NET_OFFLINE=true \
  DEVELOPER_DIR=/Applications/Xcode.app/Contents/Developer \
  TMPDIR="$fixture/tmp/" PATH="$fixture/bin:$PATH" \
  "$workspace/target/debug/ewe_ui" build --target ios
```

## Build results

| Stage | Result |
| --- | --- |
| Resource preparation | Pass, 5.91 seconds. |
| UniFFI generator build | Pass, 1 minute 18 seconds. The exact-path dependency bypasses issue 2101. |
| Host library build | Pass, 29.20 seconds. |
| Apple device library build | Pass, 3 minutes 36 seconds. |
| Apple simulator library build | Pass, 5 minutes 45 seconds, including the shared Cargo build lock wait. |
| Native framework packaging | Pass. The framework contains separate `arm64` device and simulator libraries. |
| Xcode packaging | Pass. Xcode reports `BUILD SUCCEEDED` and the application build exits with status 0. |

The build log is in `.artefacts/apple-local-build/build.log` in the assigned worktree.

## Verify the application bundle

The bundle identifier is `io.ewe.examples.componentexplorer.local`.
The bundle path is relative to the assigned worktree.

```text
.artefacts/apple-local-build/component_explorer/ios/build/Build/Products/Debug-iphonesimulator/component_explorer.app
```

- `plutil` validates the bundle property list.
- `lipo` reports `arm64` for the executable and the simulator Rust library.
- `vtool` reports the `IOSSIMULATOR` platform and minimum operating system version 17.0.
- `vtool` reports software development kit (SDK) version 27.2.
- `codesign --verify --strict` accepts the bundle signature.
- `cmp` verifies the packaged title and version against the payload from `ios/build/resource-inputs/debug/dev/payload-path`.
- The generated Swift bindings export `createExplorerCore` and `initialExplorerFrame`.

| File | Secure Hash Algorithm 256-bit (SHA-256) checksum |
| --- | --- |
| `component_explorer` | `1d5babdd029321acefc5d0498e961642f6d3a62faaef9cb112e75c4f32a94c8e` |
| `component_explorer.debug.dylib` | `e588b1af5c31dbfa442e7e637ddeb36c1d311efb672e7324eee5247093ec4164` |
| `ios/generated/CounterFFI.xcframework/ios-arm64-simulator/libcounter_app.a` | `1e7e491b84ec30072eff5dd60694e10921a47ad5b6dc9a246a59b9c37e3f5a04` |

The full bundle check is in `.artefacts/apple-local-build/verification.log`.
The simulator test owner receives the bundle for installation and [language checks](apple-language.md).

[core]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/ios/fixtures/local_core.rs
[launcher]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/ios/fixtures/LocalLanguageApp.swift
[observer]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/ios/fixtures/VoiceOverObservation.swift
[guide]: ../../../../backends/foundation_ui/examples/component_explorer/ios/README.md#prepare-the-local-test-application
[issue]: https://github.com/ewe-studios/ewe_platform/issues/2101
