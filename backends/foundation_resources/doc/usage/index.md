# Build and read application resources

## Select build inputs

Use `path` for package-relative files. Use `generated` for bytes registered by the build script or for files in Cargo's output directory.
Call `generated()` before building any target that uses the file.
Use `build_with_files()` when a custom producer returns named output paths.
See the [build example](../../README.md#build-the-package) for manifest and environment options.

For a browser package, declare the browser entry and page in `browser.toml`.
A server build with prepared browser files needs the `browser-package` build feature.
Use [browser preparation](../../../../bin/ewe_ui/doc/usage/index.md#prepare-a-browser-package) to create the receipt before the host build.
Add `server` for resource delivery routes. Add `mobile-launch` for launcher and splash files.

## Stream one file

Enable the default `runtime` feature and add `foundation_context` and `futures-util` to a native Rust example.
Pass the path to the staged directory from the [first example](../getting-started/index.md).
An asynchronous caller can await this function.

```rust
use foundation_context::Ctx;
use foundation_resources::{DirectoryReader, ReadConfig, ResourceError, Resources};
use futures_util::StreamExt;
use std::{path::PathBuf, sync::Arc};

async fn show_title(root: PathBuf) -> Result<(), ResourceError> {
    let ctx = Ctx::host();
    Resources::install(&ctx, Arc::new(DirectoryReader::new(root, ReadConfig::default())));
    let resources = Resources::from_context(&ctx);
    let mut file = resources.open("title.txt").await?;
    while let Some(chunk) = file.next().await {
        print!("{:?}", chunk?);
    }
    Ok(())
}
```

For the file containing `FieldNotes` with no final line break, the example prints `[70, 105, 101, 108, 100, 78, 111, 116, 101, 115]`.
Open a missing name to get `ResourceError::Missing`. A read error can also arrive after a successful open.
Use the [runtime tests](../../tests/runtime.rs) to check chunk sizes and read failures.

Browser code can use `BrowserResources` with the `browser-bindings` feature.
The native framework uses an installed [host resource source](../../../foundation_ui_native/src/resources.rs) to read packaged assets.

[Resource manual](../index.md)
