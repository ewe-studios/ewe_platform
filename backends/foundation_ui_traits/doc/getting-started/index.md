# Getting started

[Manual](../index.md)

## Use it in an application

Start with the [Todo footer](../../README.md#build-todos-named-footer). Pass the number of incomplete items and return the result as `Html`.
A surrounding template can put that tree in a child slot. The runtime can also pass it to `place` when the count changes.
For an input of `1`, the footer reads **1 open todo**. The identifier `open-count` gives later actions a stable target.
[Todo footer composition](../../../foundation_ui_native/examples/ui_todo/src/shared/mod.rs) · [Named replacement](../../../foundation_ui_runtime/doc/getting-started/index.md)

Use the following smaller example to construct a tree directly without a renderer.

## Return a short text tree

Use `IntoHtml` to turn values into the tree a component or view returns.

Create a directory for the example. Copy the framework checkout's `rust-toolchain.toml` into it.
Replace `/path/to/ewe_platform` with your checkout location. Save this manifest as `Cargo.toml`.

```toml
[package]
name = "first-ui-traits"
version = "0.1.0"
edition = "2024"

[profile.uat]
inherits = "dev"

[dependencies]
foundation_ui_traits = { path = "/path/to/ewe_platform/backends/foundation_ui_traits" }
```

Save this program as `src/main.rs`.

```rust
use foundation_ui_traits::{Html, IntoHtml};

fn title() -> Html {
    vec!["Field notes".into_html(), 2u32.into_html()].into_html()
}

fn main() {
    let markup = title();
    assert!(markup.tag.is_none());
    assert_eq!(markup.children[0].text.as_deref(), Some("Field notes"));
    assert_eq!(markup.children[1].text.as_deref(), Some("2"));
}
```

A vector becomes a tagless group. A numeric child becomes text.

Run `cargo run --profile uat`. The program exits successfully when the group contains `Field notes` and `2`.
