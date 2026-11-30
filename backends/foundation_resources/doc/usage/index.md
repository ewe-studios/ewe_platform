# Build and read application resources

## Select build inputs

Use `path` for a file that exists inside the package. Use `generated` for a file or bytes that the build script supplies.
Register those bytes with `generated()` before you build a target that needs them.
Call `build_with_files()` when another tool writes files and gives you their paths.
See the [build example](../../README.md#build-the-package) for manifest and environment options.

In `browser.toml`, list the script that starts the browser and the page it uses.
Enable `browser-package` when the server build includes prepared browser files.
Use [browser preparation](../../../../bin/ewe_ui/doc/usage/index.md#prepare-a-browser-package) to create the receipt before the host build.
Add `server` for resource delivery routes. Add `mobile-launch` for launcher and splash files.

## Stream one file

Keep the default `runtime` feature. Add the `foundation_context` and `futures-util` dependencies to your Rust package.
Pass the directory with the prepared files to this function. [First example](../getting-started/index.md)
Call the function with `.await` from an asynchronous caller.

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
If the file does not exist, `open` returns `ResourceError::Missing`. Handle errors from later reads too.
To set the chunk size for a native reader, use `ReadConfig::with_chunk_bytes`. [Reader code](../../src/runtime.rs)

Browser code can use `BrowserResources` with the `browser-bindings` feature.
The native framework uses an installed [host resource source](../../../foundation_ui_native/src/resources.rs) to read packaged assets.

[Resource manual](../index.md)
