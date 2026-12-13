# foundation_ui_traits

## Why

I treat markup as a shared description so a template and a reusable component can work together.
`Html`, `IntoHtml`, and the template parts give them a shared description of elements, text, attributes, and events.
I can compose a view and give the same description to a renderer.

### Build Todo's named footer

Todo returns an `Html` tree for the footer. The caller supplies the number of incomplete items.

```rust
use foundation_ui_runtime::html;
use foundation_ui_traits::Html;

fn open_count(count: usize) -> Html {
    let unit = if count == 1 { "todo" } else { "todos" };
    let label = format!("{count} open {unit}");
    html! { <ListFooter id="open-count">{label}</ListFooter> }
}
```

This combines Todo's count and label helpers. The macro converts the string to an `Html` child through `IntoHtml`. The identifier stays on the footer when the view lowers it to rendering operations. With an input of `1`, the rendered footer reads `1 open todo`. The traits crate needs no host feature. Add the traits and runtime crates as direct dependencies to use the same macro.
[Todo footer and use sites](../foundation_ui_native/examples/ui_todo/src/shared/mod.rs) · [Template tree types](src/html.rs)

[Manual](doc/index.md)

This crate defines the markup tree, names and reactive parts for the Ewe user interface (UI).
It uses Rust allocation types and works without the standard library.
The template macro creates these values. The renderer lowers them to generated wire operations.
The wire package guide explains the binary format, action messages, signed fixtures and hand-written frames. [Wire package guide](../foundation_ui_wire/README.md)

## `Html` + `IntoHtml`

The `html!` macro produces an `Html` tree. The tree describes the elements, text, and properties of a view.

```rust
use foundation_ui_traits::{Html, IntoHtml};

let el = Html::text("hello");          // a text node
let el = Html::new();                  // an empty tagless / grouping node
let _ = (el.is_text(), el.is_element());
```

```rust
pub struct Html {
    pub tag: Option<HtmlTag>,                          // None = text or grouping node
    pub attributes: Vec<(AttrName, HtmlText)>,
    pub children: Vec<Html>,
    pub text: Option<HtmlText>,
    pub parts: Vec<Part>,                              // dynamic-slot descriptors (below)
    pub runtime_id: Option<u32>,                       // Some once mounted reactively
}
```

`HtmlText` holds source text and retains its author message when available.
Use `.into()` to assign a string or a `Cow<'static, str>` to `text` or `attributes`.
Use `Html::message` or pass a complete `foundation_i18n::Message` into a child slot to defer resolution to the renderer.
Use `Html::text` for file names, user input, styles and other literal data.

The `html!` macro marks complete author text and static presentation attributes for translation.
In browser markup, use `translate="yes"` on each independent label when adjacent inline elements would otherwise form one text region.
Use `translate="no"` to keep an element and its children literal.
Mixed inline sentences keep their source text. Write one complete message with named arguments when values form a sentence with author text.

A child slot holds the output of an expression. The macro calls `IntoHtml` to convert that output to a tree.

```rust
pub trait IntoHtml {
    fn into_html(self) -> Html;
}
```

| type | becomes |
|------|---------|
| `Html` / `&Html` | itself (clone for `&Html`) |
| `Vec<Html>` | a tagless node whose children are the items |
| `Option<Html>` | the element, or an empty node (`None`) |
| `&str` / `String` | a text node |
| `Cow<'static, str>` | a text node that keeps its source bytes |
| `foundation_i18n::Message` | a text node with a complete authored message |
| `usize`/`isize`/`u8`…`u64`/`i8`…`i64`/`bool`/`f32`/`f64` | a text node via `Display` |

`foundation_signals` implements the trait for `SignalGetter<T>` and `ComputedGetter<T>`. Each conversion reads the value with `.get()`.

---

## `IntoAttrValue` — the `{}`/`[]` attribute trait

The macro uses this trait for `attr={expr}` and `attr=[expr]`. It converts the expression to `Option<Cow<'static, str>>`.

```rust
pub trait IntoAttrValue {
    /// `None` removes/omits the attribute; `Some` sets it to the value.
    fn into_attr_value(self) -> Option<Cow<'static, str>>;
}
```

The contract:

- **`Some(v)` ⇒ set the attribute** to `v` (`SetAttribute`);
- **`None` ⇒ remove it** (`RemoveAttribute`), or omit it in the pure/SSR form.

A **presence attribute** exists only when its condition is true. `[data-checked]` in Cascading Style Sheets (CSS) matches whenever the attribute exists. Return `None` to remove the attribute when the condition is false.

```rust
use std::borrow::Cow;
use foundation_ui_traits::IntoAttrValue;

assert_eq!("card".into_attr_value(), Some(Cow::from("card")));        // &str  → always Some
assert_eq!(true.into_attr_value(),   Some(Cow::from("true")));        // bool  → always "true"/"false"
assert_eq!(Option::<&str>::None.into_attr_value(), None);             // None  → remove/omit
assert_eq!(true.then_some("").into_attr_value(), Some(Cow::from(""))); // presence: Some("") when on
```

**Leaf impls** (`&str`, `String`, `Cow<'static, str>`, every integer/float,
`bool`) always return `Some(..)`, so plain `attr={value}` usage is unchanged. One
**blanket impl over `Option<T: IntoAttrValue>`** is what opts into presence
semantics — and there is no overlap, because bare `&str` and `Option<&str>` are
distinct types. Note that bare `bool` is **not** presence (it stringifies to
`"true"`/`"false"`); use `flag.then_some("")` for true presence.

---

## `HtmlTag` / `AttrName` — known-id wire tables

The overwhelmingly common tag and attribute names are assigned `u16` ids so the
wire carries ~3 bytes instead of a string (decisions G12/G13/G14). Each is an
enum: a known id, or an owned name for everything else.

```rust
pub enum HtmlTag  { Id(u16), Name(Cow<'static, str>) }
pub enum AttrName { Id(u16), Name(Cow<'static, str>) }
```

```rust
use foundation_ui_traits::{HtmlTag, AttrName, TAG_DIV, ATTR_CLASS};

let div = HtmlTag::from_static("div");      // -> HtmlTag::Id(TAG_DIV)
assert_eq!(div, HtmlTag::Id(TAG_DIV));
assert_eq!(div.name(), Some("div"));

let custom = HtmlTag::from_name("my-widget"); // unknown -> owned Name
let cls = AttrName::from_static("class");    // -> AttrName::Id(ATTR_CLASS)

// Convert a compact name to its string representation:
assert_eq!(cls.to_wire_string(), "id:1");    // known ids as "id:<n>"
let back = AttrName::from_wire_str("id:1");   // parses back to Id
```

Each type provides `from_name` / `from_static` (prefer the known-id form),
`name() -> Option<&str>`, `to_wire_string()` / `from_wire_str()`, `Display`, and
`From<&'static str>` / `From<String>`.

Known names live in two static tables, `TAG_NAMES` and `ATTR_NAMES`, where
**index + 1 == id** (id 0 is reserved, never assigned). The first four of each
are pinned by spec: `TAG_DIV`/`TAG_SPAN`/`TAG_INPUT`/`TAG_BUTTON` (1–4) and
`ATTR_CLASS`/`ATTR_ID`/`ATTR_STYLE`/`ATTR_VALUE` (1–4).

> **ABI rule:** the JS runtime mirrors these tables. **Order is ABI — append
> only, never reorder.** Inserting or moving an entry silently corrupts every
> already-shipped client.

---

## `Part` descriptors

A `Part` identifies the location of a dynamic expression in the rendered tree. The signal runtime can update that slot alone. They live in `Html::parts`.

```rust
pub enum Part {
    Text(TextPart),        // {signal} text content inside an element
    Attribute(AttrPart),   // class={expr}, id={expr}, …
    Event(EventPart),      // primal:onclick={handler}, …
}

pub struct TextPart  { pub node_id: u32 }
pub struct AttrPart  { pub node_id: u32, pub attr_name: String }
pub struct EventPart { pub node_id: u32, pub event_name: String }
```

`node_id` is the `primal-id` the macro assigned. There is no `ChildPart` — every
child position generates a `Part::Text`, and `Vec<Html>` expressions are handled
at runtime through `IntoHtml`.

---

## The `__macro` re-export module

```rust
#[doc(hidden)]
pub mod __macro {
    pub use alloc::borrow::Cow;
    pub use alloc::string::{String, ToString};
    pub use alloc::vec;
    pub use alloc::vec::Vec;
}
```

The `html!` / `theme!` macros (in `foundation_macros`) generate code that names
alloc types like `Vec`, `String`, and `Cow`. But the **calling** crate might be
`std` *or* `no_std` — a generated `::std::vec::Vec` path would not resolve in a
`no_std` crate. Naming those types through
`::foundation_ui_traits::__macro::Vec` instead makes the generated code neutral:
it works the same whether the consumer is `std` or `no_std`. It is hidden because
it exists only for codegen, not for hand-written use.

---

## Verify the public types

```sh
cargo run -p foundation_wasm_ui --profile uat --example protocol_migration
```

This example shows a host that writes and reads a frame through the current protocol.

## Doc

- [Markup overview](doc/index.md)
  - [Targets and features](doc/index.md#targets-and-features)
  - [Topics](doc/index.md#topics)
- [Return a small markup tree](doc/getting-started/index.md)
  - [Use it in an application](doc/getting-started/index.md#use-it-in-an-application)
  - [Return a short text tree](doc/getting-started/index.md#return-a-short-text-tree)
- [Compose children and attributes](doc/usage/index.md)
  - [Compose children and attributes](doc/usage/index.md#compose-children-and-attributes)
