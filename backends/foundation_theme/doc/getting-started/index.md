# Getting started

[Manual](../index.md)

## Use it in an application

Use the [Todo token builder](../../README.md#share-todos-color-and-spacing) in a source module shared by your build script and native bridge.
On the web, generate a stylesheet with `todo_theme().to_css()` and stage it as a resource. Todo stages `theme.css`.
On mobile, enable `native-manifest` and pass `todo_theme().native_manifest()` to the renderer through the native bridge.
Change the primary color or one spacing value and rebuild the selected package to see the new value in its output.
[Todo build script](../../../foundation_ui_native/examples/ui_todo/build.rs) · [Todo native entry](../../../foundation_ui_native/examples/ui_todo/src/mobile.rs)

The sample below lets you inspect the stylesheet before you package it.

## Build a small theme

Define one color in light and dark appearance. Add a spacing token and inspect the generated declaration.

Create a directory for the example. Copy the framework checkout's `rust-toolchain.toml` into it.
Replace `/path/to/ewe_platform` with your checkout location. Save this manifest as `Cargo.toml`.

```toml
[package]
name = "first-theme"
version = "0.1.0"
edition = "2024"

[profile.uat]
inherits = "dev"

[dependencies]
foundation_theme = { path = "/path/to/ewe_platform/backends/foundation_theme" }
```

Save this program as `src/main.rs`.

```rust
use foundation_theme::Theme;

fn main() {
    let theme = Theme::new()
        .color("primary", "#3b82f6", Some("#60a5fa"))
        .spacing("md", "16px")
        .build();
    assert!(theme.to_css().contains("--color-primary: #3b82f6;"));
    assert!(theme.to_css().contains("--spacing-md: 16px;"));
    println!("{}", theme.to_css());
}
```

Add the output as a stylesheet or pass the theme to `App::theme` in the browser runtime.

Run `cargo run --profile uat`. The stylesheet contains `--color-primary: #3b82f6;` and `--spacing-md: 16px;`.
