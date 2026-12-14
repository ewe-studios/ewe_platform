# Application resources

## Why

I give each resource a stable name so the application can open it on any supported target.
The manifest declares the inputs, and the build stages them for the selected package.
Each host supplies its own reader, so I can use the same resource call while it streams the bytes.

### Stage generated files with the application

The Todo build reads `resources.toml`. It gives the files it creates names that match the entries in that file.

```rust
let mut resources = foundation_resources::ResourceBundler::from_manifest("resources.toml")?;
resources.merge_resource_env()?;
resources.generated("app-version.txt", env!("CARGO_PKG_VERSION"))?;
resources.generated("theme.css", theme::todo_theme().to_css())?;
let targets = resources.selected_targets()?;
```

The script supplies the version text and styles. The manifest says what to call them and which packages need them.
The build copies these files and the static files into the directory for that platform. The browser and native packages use those copies.
[Todo build script](../foundation_ui_native/examples/ui_todo/build.rs) · [Todo resource declarations](../foundation_ui_native/examples/ui_todo/resources.toml)

[Open the crate manual](doc/index.md).

A resource is a file the application can open by name.
The build copies each file to a location that the package can use. The name stays the same across the supported platforms.

## Declare the files

List the application files in `resources.toml`.

```toml
targets = ["web", "android"]

[web]
destination = "$OUT_DIR/resources/web"

[android]
destination = "$OUT_DIR/resources/android"

[[resource]]
name = "art"
path = "assets/art"

[[resource]]
name = "version.txt"
generated = "version.txt"

[[resource]]
name = "browser.js"
path = "web/browser.js"
targets = ["web"]
```

Use `path` when the file or directory already exists in the package. Begin at the package directory.
Use `generated` for bytes that the build supplies or files that it writes under Cargo's output directory (`OUT_DIR`).
Choose `web`, `android`, `ios`, or `desktop`. You can use `apple` for Apple mobile files.
To use a file on every selected target, omit its target list.

## Build the package

Add the crate to the build dependencies. Turn off its default features and turn on `build`.
If the server build uses browser bindings and JavaScript, also turn on `browser-package`.
Put `browser.toml` in the same directory as `Cargo.toml` to set the browser inputs.

```toml
entry = "web/app.js"
connect = true
resources = true
```

Run `ewe_ui browser-prepare --manifest-path Cargo.toml` before `cargo build`.
For a release, use `--release` in both commands.
If the browser inputs change, prepare them again.
Give the build the bytes it creates before you stage the files.
Use the manifest entry to choose the output name and the targets that get the file.

```rust
fn main() -> std::io::Result<()> {
    if std::env::var("CARGO_CFG_TARGET_FAMILY").as_deref() == Ok("wasm") {
        return Ok(());
    }
    let mut resources = foundation_resources::ResourceBundler::from_manifest("resources.toml")?;
    resources.merge_resource_env()?;
    resources.generated("version.txt", env!("CARGO_PKG_VERSION"))?;
    let targets = resources.selected_targets()?;
    if targets.web() {
        resources.web()?.build_browser_from_manifest()?;
    }
    if targets.android() {
        resources.android()?.build()?;
    }
    if targets.ios() {
        resources.ios()?.build()?;
    }
    if targets.desktop() {
        resources.desktop()?.build()?;
    }
    Ok(())
}
```

A relative destination begins at the package directory.
Use `$OUT_DIR` at the start of a path to store files in Cargo's output for this build.
Use `with_destination` or `with_payload` to replace the manifest settings for that target.
Give each target its own destination. Read `Staged::directory` to find the prepared files.
If another tool made files, pass their paths to `build_with_files`.

The browser loads the WebAssembly (Wasm) binary, `module.wasm`, by default. Use `module_path` in `browser.toml` to change its location.
In the entry script, import `moduleUrl` from `./ewe-app-config.js`. The address starts from the loaded script's location.

To add another Wasm binary from the same crate, specify its feature and output directory with `companions`.
Import the generated JavaScript from that directory. Put the import in the code path that first needs it to delay startup.
If you build the web files yourself, call `resources.web()?.build()?` to stage them.
A build script can also call `foundation_resources::build::stage_from_cargo()` and `BrowserPackage::build()`.
If code supplies the browser settings, call `BrowserPackage::prepare()` before Cargo builds the host.

The build supplies `EWE_STAGED_RESOURCES` so the compiler can include the files in a release.
A development web build also writes `public/<package-name>` beside the server program.
For a native package, set `EWE_RESOURCE_TARGET` and `EWE_RESOURCE_DEST` before Cargo runs.
Choose a separate destination for the app, target, and build settings.
On Apple platforms, set `EWE_RESOURCE_PAYLOAD` to the bundle folder. Copy that folder. Leave the staging index in its parent directory.
Set `EWE_RESOURCE_RECEIPT` to write the prepared folder's full path to a file.
Todo sets up these builds for Xcode and Gradle.

## Read one resource

The host supplies a reader through its context, the place where it shares services with application code.
Use the default `runtime` feature to get the reader and open a file.

This example uses the asynchronous writer from `futures-lite`. It writes each complete chunk before it reads the next one.

```rust
use foundation_context::Ctx;
use foundation_resources::Resources;
use futures_lite::{AsyncWrite, AsyncWriteExt, StreamExt};

async fn copy_icon(
    ctx: &Ctx,
    destination: &mut (impl AsyncWrite + Unpin),
) -> Result<(), Box<dyn std::error::Error>> {
    let mut icon = Resources::from_context(ctx).open("art/icon.svg").await?;
    while let Some(chunk) = icon.next().await {
        destination.write_all(&chunk?).await?;
    }
    destination.flush().await?;
    Ok(())
}
```

The error shows whether the name is invalid, the reader or file is missing, or the read fails.
A read can fail after the file opens. Drop the stream to close the file or browser response.

Enable `browser-bindings` to use `BrowserResources`. It gives the base address and provides `open(name)` and `nextChunk()`.
Use `BundleResourceSource` on Apple platforms and `AndroidResourceSource` on Android.

### Native launch assets

Turn on `mobile-launch` to prepare the launcher icon and startup image.
Put `icon.png`, `splash.png`, and `launch-theme.toml` in the public directory.
Use a square icon with no transparency. The startup image can use transparency.

```toml
[background]
light = "#F8FAFC"
dark = "#101820"
```

Call `build::launch::stage_from_cargo(public)` in the build script.
The host sets `EWE_LAUNCH_DEST` and uses `EWE_RESOURCE_TARGET` to choose `android` or `apple`.
Android reads the result from `res`. Apple reads it from `Launch.xcassets`.
Cargo tracks changes to the source files. If staging fails, it keeps the last successfully built files.

## Doc

- [Resource overview](doc/index.md)
  - [Choose the build and read features](doc/index.md#choose-the-build-and-read-features)
- [Package and open a title file](doc/getting-started/index.md)
  - [Declare the file and its target](doc/getting-started/index.md#declare-the-file-and-its-target)
  - [Open the file from the host](doc/getting-started/index.md#open-the-file-from-the-host)
  - [Follow the same flow in Todo](doc/getting-started/index.md#follow-the-same-flow-in-todo)
- [Select, stage, and read files](doc/usage/index.md)
  - [Select build inputs](doc/usage/index.md#select-build-inputs)
  - [Stream one file](doc/usage/index.md#stream-one-file)

### Use a Foundation runtime without an application entry script

Declare `[bindings]` in `browser.toml` when the host serves its own runtime.
The producer prepares the application bindings and Wasm binary.
Add a workspace companion for a separate worker package.

```toml
module_path = "gallery.wasm"

[bindings]
output = "bindings.js"

[[workspace_companion]]
package = "foundation_db_sqlite_worker"
output_name = "rusqlite"
destination = "."
```

The companion publishes `rusqlite.js`, `rusqlite_bg.wasm` and any binding support files.
Use `feature` to enable a Cargo feature on the companion package.
Use a relative directory for `destination`, or `.` for the output root.
Select `entry` or `[bindings]` for the application.
Use the same preparation command and build script for both modes.

A host build can expose paths relative to its Cargo workspace.

```rust
let workspace = resources.workspace()?;
workspace.emit_root("APP_WORKSPACE")?;
workspace.emit_path("APP_FIXTURES", "tests/fixtures")?;
```

The host can set `APP_FIXTURES` before the build to use another directory.
