# Stage and open one named resource

Build a small native application that packages a title and prints it by name.
The resource build feature stages the file. The runtime feature opens the staged file through a reader that the host installs.

## Declare the file and its target

Create a directory named `note-assets` outside the Ewe checkout. Add this `Cargo.toml`.
Substitute the absolute path to your checkout in all three path dependencies.

```toml
[package]
name = "note-assets"
version = "0.1.0"
edition = "2024"

[dependencies]
foundation_context = { path = "/path/to/ewe_platform/backends/foundation_context" }
foundation_resources = { path = "/path/to/ewe_platform/backends/foundation_resources", features = ["build", "runtime"] }
futures-lite = "2"

[build-dependencies]
foundation_resources = { path = "/path/to/ewe_platform/backends/foundation_resources", features = ["build", "runtime"] }

[workspace]
```

Create `assets/title.txt` containing `FieldNotes`. Put this `resources.toml` next to `Cargo.toml`.

```toml
targets = ["desktop"]

[desktop]
destination = "$OUT_DIR/resources/desktop"

[[resource]]
name = "title.txt"
path = "assets/title.txt"
```

The manifest gives the file its name in the package. The destination puts it in Cargo's output directory.
Add `build.rs` to read the manifest and stage the selected files.

```rust
fn main() -> std::io::Result<()> {
    let resources = foundation_resources::ResourceBundler::from_manifest("resources.toml")?;
    let staged = resources.desktop()?.build()?;
    println!("cargo:rustc-env=NOTE_RESOURCE_DIR={}", staged.directory.display());
    Ok(())
}
```

## Open the file from the host

Put this code in `src/main.rs`. The build script gives the host the path to its staged resources.

```rust
use foundation_context::Ctx;
use foundation_resources::{DirectoryReader, ReadConfig, Resources};
use futures_lite::{future::block_on, StreamExt};
use std::{error::Error, io::Write, path::PathBuf, sync::Arc};

fn main() -> Result<(), Box<dyn Error>> {
    let root = PathBuf::from(env!("NOTE_RESOURCE_DIR"));
    let ctx = Ctx::host();
    Resources::install(&ctx, Arc::new(DirectoryReader::new(root, ReadConfig::default())));
    block_on(async {
        let mut title = Resources::from_context(&ctx).open("title.txt").await?;
        let mut output = std::io::stdout().lock();
        while let Some(chunk) = title.next().await {
            output.write_all(&chunk?)?;
        }
        output.flush()?;
        Ok(())
    })
}
```

The context supplies the reader to application code. The name selects the file. Each stream item supplies the next bytes or a read error.
The application writes each chunk to the terminal as it arrives.

From `note-assets`, run `cargo run`. The program prints `FieldNotes`.
Change `assets/title.txt` to `Garden Notes` and run the command again. The new title appears.

## Follow the same flow in Todo

The Todo build registers generated version text and theme styles before it selects the target builder.
Its host uses the staged files when it serves the web package or supplies a native resource reader.
See [the Todo build](../../../foundation_ui_native/examples/ui_todo/build.rs), [its resource declarations](../../../foundation_ui_native/examples/ui_todo/resources.toml), and [the Android reader setup](../../../foundation_ui_native/examples/ui_todo/android/todo_on_device/app/src/main/kotlin/ewe/todo/local/MainActivity.kt).

Use a separate destination for each target. The resource target `desktop` selects a file layout.
See the [application generator manual](../../../../bin/ewe_ui/doc/index.md) for project targets.
Check that the output directory contains the expected named files for each target you select.

[Resource manual](../index.md)
