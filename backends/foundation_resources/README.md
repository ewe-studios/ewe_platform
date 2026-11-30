# Application resources

## Why

I give each resource a stable name so the application can open it on any supported target.
The manifest declares the inputs, and the build stages them for the selected package.
Each host supplies its own reader, so I can use the same resource call while it streams the bytes.

[Open the crate manual](doc/index.md).

A resource is a packaged file with a stable relative name.
The build script stages each resource before the host packages it.
Application code opens the same name in web, Apple mobile, Android, and desktop packages.

## Declare the files

Put the declarations in the application package's `resources.toml`.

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

Use `path` for package-relative files and directories.
Use `generated` for registered bytes or files under Cargo's output directory (`OUT_DIR`).
The target names are `web`, `android`, `ios`, and `desktop`. The name `apple` also selects Apple mobile resources.
An entry without a target list applies to each target.

## Build the package

Add this library as a build dependency. Disable its default features and enable `build`.
Enable `browser-package` for a server build with browser bindings and JavaScript.
Declare browser settings in `browser.toml` beside the Cargo manifest.

```toml
entry = "web/app.js"
connect = true
resources = true
```

Run `ewe_ui browser-prepare --manifest-path Cargo.toml` before `cargo build`.
Add `--release` to both commands for a release build.
Prepare the assets again after their inputs change.
Register generated input bytes before you stage a target.
Use a matching manifest declaration to set the file name and target list.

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

The target destination starts in the application package when the manifest uses a relative path.
Start a path with `$OUT_DIR` to use Cargo's output directory for the application and profile.
An explicit `with_destination` or `with_payload` call overrides the settings for that target.
Give each target a separate destination. A target owns the resource directory it prepares.
Use the returned `Staged::directory` to locate the prepared files.
A custom producer can pass its generated file paths to the target builder's `build_with_files` method.

The default application binary is `module.wasm`. Set `module_path = "assets/site.wasm"` in `browser.toml` to change it.
Import `moduleUrl` from `./ewe-app-config.js` in the application entry. It resolves relative to the loaded application script.

Use `companions = [["feature", "directory"]]` for another WebAssembly target from the application crate.
Import its generated JavaScript from that directory. A dynamic import delays binary initialization until the application needs it.
Call `resources.web()?.build()?` to stage web resources from your own producers.
Build scripts can also use `foundation_resources::build::stage_from_cargo()` and `BrowserPackage::build()`.
For programmatic browser settings, call `BrowserPackage::prepare()` before the host Cargo build.

The helper supplies `EWE_STAGED_RESOURCES` to the compiler for release embedding.
Web development builds also stage `public/<package-name>` beside the server executable.
A native packager sets `EWE_RESOURCE_TARGET` and `EWE_RESOURCE_DEST` in the Cargo producer environment.
Use a destination specific to the application, target, and build configuration.
An Apple packager sets `EWE_RESOURCE_PAYLOAD` to its bundle folder name.
It copies only that folder. The staging index stays in the parent directory.
A native packager can set `EWE_RESOURCE_RECEIPT` to receive the absolute path of the prepared folder.
The Todo example registers its producer in both Xcode and Gradle.

## Read one resource

The application host installs a reader in its Foundation context.
Enable the default `runtime` feature to read through that context.

```rust,ignore
use foundation_resources::Resources;
use futures_util::StreamExt;

let mut icon = Resources::from_context(&ctx).open("art/icon.svg").await?;
while let Some(chunk) = icon.next().await {
    destination.write(chunk?).await?;
}
```

Invalid names, missing readers, absent files, and read failures have separate error types.
A read can fail after a successful open. Dropping the stream closes its file or browser body.

The browser application can use `BrowserResources` from the `browser-bindings` build.
It supplies the public base address and reads through `open(name)` and `nextChunk()`.
The Apple host installs `BundleResourceSource`. The Android host installs `AndroidResourceSource`.

### Native launch assets

Enable the `mobile-launch` build feature to compile application artwork.
The project supplies `icon.png`, `splash.png`, and `launch-theme.toml` in its public directory.
Use a square, opaque launcher icon. The splash image can contain transparent pixels.

```toml
[background]
light = "#F8FAFC"
dark = "#101820"
```

The application build script calls `build::launch::stage_from_cargo(public)`.
The host build sets `EWE_LAUNCH_DEST` and selects `android` or `apple` through `EWE_RESOURCE_TARGET`.
Android compiles the generated `res` directory. Apple compiles `Launch.xcassets`.
Cargo tracks each source file. A failed build preserves the previous native resource set.
