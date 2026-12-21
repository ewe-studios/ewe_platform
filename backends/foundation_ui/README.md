# Foundation user interface components

Enable `components` to use `foundation_ui::components` in Foundation application views.
Render each component from application state. Connect its input to a named action.
Use `foundation_ui::shared::ui_base` for portable component rules.
See the [Component Explorer](examples/component_explorer/README.md) for runnable examples.
Enable `gpui-inspection` to [inspect a desktop window](docs/gpui-inspection.md) in a test.

## Browser compatibility

Enable `web` for applications that use `foundation_ui::web` and its signal bindings.
The browser examples below use this module.
See the [former browser package changelog](doc/browser-components-changelog.md) for release history.

### Control behavior

When I put together a form or dialog, I start with controls whose behavior I can reuse.
The component functions give me configurable slots, state, and rules for focus and keyboard input.
I can give each product its own visual treatment and keep those interaction rules consistent.

### Build a note form

Use this application function from a browser mount. It takes the application's submit callback and returns a form with a named, accessible input.

```rust
use foundation_signals::{Callback, Context, SignalGetter, SignalSetter};
use foundation_ui::web::{form, input, FormConfig, InputConfig};
use foundation_ui_traits::Html;
use foundation_wasm_ui::SharedInstructionReceiver;

fn note_form(
    ctx: &Context,
    receiver: &SharedInstructionReceiver,
    title: &SignalGetter<String>,
    set_title: SignalSetter<String>,
    on_submit: Callback,
) -> Html {
    let (errors, _) = ctx.signal(Vec::<(String, String)>::new());
    let input = input(
        ctx, receiver,
        InputConfig {
            id: Some("note-title".into()),
            aria_label: Some("Note title".into()),
            required: true,
            ..InputConfig::default()
        },
        title, set_title, None,
    );
    form(ctx, receiver, FormConfig::default(), &errors, on_submit, vec![input.into()])
}
```

Use `app.context()` to obtain the context and receiver. Create the title signal in that context. Capture a clone of its getter in the submit callback. The component passes user edits to the signal setter and invokes the supplied callback on submit. The application owns persistence and error text. This application uses the component functions directly. Todo uses its own shared controls. Add the components, browser runtime, signals, and traits crates to the browser application.
[Input and form implementation](src/web/input.rs) · [Field bindings and validation](docs/forms-and-fields.md) · [Browser mount guide](../foundation_wasm_ui/docs/getting-started.md)

[Manual](doc/index.md)

These controls run with [`foundation_wasm_ui`](../foundation_wasm_ui/README.md). A headless control supplies behavior, accessible names, and data attributes.
The application supplies the Cascading Style Sheets (CSS). A slot holds content supplied by the caller.
Call the component function with its configuration and slots. The crate works without the Rust standard library.

```rust
use foundation_ui::web::{toggle, ToggleConfig, ToggleSlots};

let (pressed, set_pressed) = ctx.signal(false);
let html = toggle(&ctx, &rcv, ToggleConfig::default(), &pressed, set_pressed, ToggleSlots::default());
```

```css
/* you own the look — target the documented data-attributes */
.toggle[data-pressed] { background: var(--color-primary); }
```

---

## Start here

Follow the [component tutorial](./docs/getting-started.md). It covers styles, events, field validation, and overlays.

## The catalog at a glance

Eight families ship (spec-42 feature 05):

| Family | Components |
|--------|-----------|
| **F1 primitives** | `button` · `toggle` · `toggle_group` · `separator` · `avatar` |
| **F2 selection** | `switch` · `checkbox` (+ `checkbox_group`) · `radio_group` |
| **F3 disclosure** | `collapsible` · `accordion` · `tabs` |
| **F4 overlays** | `dialog` · `alert_dialog` · `drawer` · `popover` · `tooltip` · `preview_card` · `toast` |
| **F5 menus** | `menu` · `context_menu` · `menubar` · `navigation_menu` · `toolbar` |
| **F6 pickers** | `select` · `combobox` · `autocomplete` |
| **F7 form** | `field` · `input` · `fieldset` · `form` · `number_field` · `otp_field` |
| **F8 surfaces** | `progress` · `meter` · `slider` · `scroll_area` · `skeleton` |

## Documentation

| Guide | What it covers |
|-------|----------------|
| [Getting started](./docs/getting-started.md) | The zero-to-100 tutorial |
| [Conventions](./docs/conventions.md) | Component shape, config, `[expr]`/`{expr}`, data-attribute contract, events |
| [Catalog](./docs/catalog.md) | Every component, with F1 detailed |
| [Forms & fields](./docs/forms-and-fields.md) | `field` lifecycle + `FieldBinding` |
| [Machinery](./docs/machinery.md) | Positioning, dismiss, focus-trap, transitions, roving focus |

Read the [browser tutorial](../foundation_wasm_ui/docs/getting-started.md) to create signals, templates, and event bindings.

## Install

```toml
[dependencies]
foundation_ui = { workspace = true, features = ["web"] }
```

---

See the [component behaviour specification](../../specifications/completed/69-foundation-ui-v2/features/16-behaviour-matrix/feature.md).

## Behaviour bindings

A named behaviour attaches an interaction to a component root.
For example, `machinery::dismiss::dismiss_behavior()` emits the shared `DISMISS` binding.
The browser, iOS and Android receive the same identifier. Each renderer implements the interaction with its platform controls.
A component can also require web-only behaviours. The matrix records each component's complete list and native support.

See the [behaviour matrix](behaviours.toml) and the [component marker example](docs/machinery.md).

## Doc

- [Component overview](doc/index.md)
  - [Start building](doc/index.md#start-building)
  - [Choose a component family](doc/index.md#choose-a-component-family)
- [Add a field to an application](doc/getting-started/index.md)
  - [Add components to your app](doc/getting-started/index.md#add-components-to-your-app)
  - [Mount a labeled field](doc/getting-started/index.md#mount-a-labeled-field)
  - [Run the form](doc/getting-started/index.md#run-the-form)
- [Configure and compose controls](doc/usage/index.md)
  - [Add keyboard tabs](doc/usage/index.md#add-keyboard-tabs)
  - [Connect a control to state](doc/usage/index.md#connect-a-control-to-state)
  - [Choose a submit button or a local action](doc/usage/index.md#choose-a-submit-button-or-a-local-action)
