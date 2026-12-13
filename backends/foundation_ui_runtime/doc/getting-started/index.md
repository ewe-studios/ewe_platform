# Getting started

[Manual](../index.md)

## Use it in an application

Start the [Todo example](../../../foundation_ui_native/examples/ui_todo/README.md#run-the-example) and open its web page. Add a new item. The application replaces the footer named `open-count` with the new number of incomplete items.
Follow the [count replacement](../../README.md#replace-todos-open-count) from the action context to the receiving view.
Declare an identifier on the initial tree and use the same identifier on the replacement. Register any new action with the registry for the host that owns it.
[Todo action registration and replacement](../../../foundation_ui_native/examples/ui_todo/src/shared/mod.rs)

For a small application, copy the following counter into a Rust binary with the stated direct dependencies. The binary verifies the queued replacement.

## Replace one named count

Declare a label and a named child in your view. Keep the same name on each replacement.
Add direct dependencies on `foundation_context`, `foundation_ui_runtime`, `foundation_ui_traits`, and `foundation_ui_wire`. The template macro uses the traits crate.
Enable `action-server` for `foundation_ui_runtime` in this example.

Create a directory for the example. Copy the framework checkout's `rust-toolchain.toml` into it.
Replace `/path/to/ewe_platform` with your checkout location. Save this manifest as `Cargo.toml`.

```toml
[package]
name = "first-ui-runtime"
version = "0.1.0"
edition = "2024"

[profile.uat]
inherits = "dev"

[dependencies]
foundation_context = { path = "/path/to/ewe_platform/backends/foundation_context" }
foundation_ui_runtime = { path = "/path/to/ewe_platform/backends/foundation_ui_runtime", features = ["action-server"] }
foundation_ui_traits = { path = "/path/to/ewe_platform/backends/foundation_ui_traits" }
foundation_ui_wire = { path = "/path/to/ewe_platform/backends/foundation_ui_wire" }
```

Save this program as `src/main.rs`.

```rust
use foundation_context::Ctx;
use foundation_ui_runtime::action::{prepare_messages, ActionResult, Context, Interaction};
use foundation_ui_runtime::view::{place, template_types::Html, PlacementKind, Target};
use foundation_ui_runtime::{action, html};
use foundation_ui_wire::{MountSurface, SelectorKind, UiOperationT};

fn counter() -> Html {
    html! { <Stack><Text>Entries</Text><Text id="entry-count">0</Text></Stack> }
}

#[action(server)]
async fn increment(ctx: &Context, _event: Interaction<()>) -> ActionResult {
    replace_count(ctx, 1)
}

fn replace_count(ctx: &Context, next: u32) -> ActionResult {
    place(
        ctx,
        ctx.receiver(),
        PlacementKind::Swap,
        Target::from("#entry-count"),
        None,
        Some(html! { <Text id="entry-count">{next}</Text> }),
        None::<&()>,
    )
}

fn main() {
    let initial = counter();
    assert_eq!(initial.children[0].children[0].text.as_deref(), Some("Entries"));
    assert_eq!(initial.children[1].children[0].text.as_deref(), Some("0"));

    let host = Ctx::host();
    let ctx = Context::for_action(host.clone(), MountSurface::Web, None);
    replace_count(&ctx, 1).expect("queue count update");
    let replies = prepare_messages(&host, ctx.into_receiver().drain()).expect("prepare reply");
    assert_eq!(replies.len(), 1);
    let UiOperationT::Place(update) = &replies[0].operation.as_ref().expect("operation").ui else {
        panic!("expected placement")
    };
    assert_eq!(update.kind, PlacementKind::Swap);
    let target = update.target.as_ref().expect("named selector");
    assert_eq!(target.kind, SelectorKind::Id);
    assert_eq!(target.text.as_deref(), Some("entry-count"));
    assert!(update.operations.as_ref().expect("replacement tree").iter().any(|op| {
        matches!(&op.ui, UiOperationT::SetText(text) if text.text.as_deref() == Some("1"))
    }));
}
```

The in-memory check confirms one swap with the updated text.
A check with the browser frame reader and its test document gives this result.

```text
entry-count: 0 -> 1; sibling: Entries -> Entries
```

[Browser frame application](../../../foundation_wasm_ui/docs/scenarios/apps-and-frame-operations.md)

This action demonstrates one change from `0` to `1`. Use an event or shared state to calculate subsequent values.
Add `on:tap={increment}` to a button in the receiving view and register `increment` with `registry.register(increment)?`.
The leading `#` selects a portable element identifier. A plain string uses the browser selector path.
The swap targets `entry-count` in the receiving view. The separate label stays in place.
[Named target implementation](../../src/view/render.rs) · [Todo update](../../../foundation_ui_native/examples/ui_todo/src/shared/mod.rs)

Run `cargo run --profile uat`. The program exits successfully when the only queued swap updates `entry-count` to `1`.
