# Getting started

[Manual](../index.md)

## Return a short text tree

Use `IntoHtml` to turn values into the tree a component or view returns.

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
Run the conversion and serialization examples from the repository root.

```sh
cargo test --locked --profile uat -p foundation_ui_traits --test html_tests
cargo test --locked --profile uat -p foundation_ui_traits --test markup_tests
```

Check the [conversion cases](../../tests/html_tests.rs) and [serialized markup cases](../../tests/markup_tests.rs).
