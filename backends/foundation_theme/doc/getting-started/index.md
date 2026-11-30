# Getting started

[Manual](../index.md)

## Use it in an application

Use the [Todo token builder](../../README.md#share-todos-color-and-spacing) in a source module shared by your build script and native bridge.
On the web, generate a stylesheet with `todo_theme().to_css()` and stage it as a resource. Todo stages `theme.css`.
On mobile, enable `native-manifest` and pass `todo_theme().native_manifest()` to the renderer through the native bridge.
Change the primary color or one spacing value and rebuild the selected package to see the new value in its output.
[Todo build script](../../../../examples/ui_todo/build.rs) · [Todo native entry](../../../../examples/ui_todo/src/mobile.rs)

The sample below lets you inspect the stylesheet before you package it.

## Build a small theme

Define one color in light and dark appearance. Add a spacing token and inspect the generated declaration.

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
Run the [theme cases](../../tests/theme_tests.rs) from the repository root.

```sh
cargo test --locked --profile uat -p foundation_theme --test theme_tests
cargo test --locked --profile uat -p foundation_theme --features native-manifest --test theme_tests native_manifest_uses_the_same_tokens_in_both_appearances
```

The first command checks web properties, utilities, and dark values. The second checks the matching native color and spacing entries.
