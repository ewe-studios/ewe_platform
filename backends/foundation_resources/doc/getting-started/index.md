# Stage one named resource

Add `foundation_resources` as a build dependency with default features disabled and `features = ["build"]`.
In the application package, create `assets/title.txt` containing `FieldNotes`.
Put this `resources.toml` next to the package's `Cargo.toml`.

```toml
targets = ["desktop"]

[desktop]
destination = "$OUT_DIR/resources/desktop"

[[resource]]
name = "title.txt"
path = "assets/title.txt"
```

In that package, use this `build.rs`.

```rust
fn main() -> std::io::Result<()> {
    let resources = foundation_resources::ResourceBundler::from_manifest("resources.toml")?;
    let staged = resources.desktop()?.build()?;
    println!("cargo:warning=Staged resources in {}", staged.directory.display());
    Ok(())
}
```

Run `cargo build` from the application package. The build log prints the staged directory.
Read `title.txt` in that directory. It contains `FieldNotes`.
Use the [staging test](../../tests/bundler.rs) for a manifest that selects four targets.

Use a separate destination for each target when you add web or mobile packaging.
The resource target `desktop` selects a file layout. The [application generator](../../../../bin/ewe_ui/doc/index.md) lists its supported project targets.

[Resource manual](../index.md)
