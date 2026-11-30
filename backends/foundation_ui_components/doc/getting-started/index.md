# Start a browser note form

[Component manual](../index.md)

## Create the application

This application mounts a note form. It checks the title and shows the saved title on the page.
The page keeps the note in memory. A reload starts with a blank form.

Use the repository toolchain and its WebAssembly (Wasm) target. Wasm runs the Rust application inside the browser.
The components crate has no feature switches. The signals crate uses its single-threaded feature.

Run these commands from the framework checkout. They create a new application directory inside your temporary directory.

~~~sh
framework="$(pwd -P)"
project="$(mktemp -d "${TMPDIR:-/tmp}/ewe-notes.XXXXXX")"
cd "$project"
mkdir src site
printf 'Application directory: %s\n' "$PWD"
cp "$framework/rust-toolchain.toml" .
rustup target add wasm32-unknown-unknown
~~~

Save this block as `Cargo.toml`. The next command sets each dependency path to your checkout.

~~~toml
[package]
name = "note-form"
version = "0.1.0"
edition = "2024"

[lib]
name = "notes"
crate-type = ["cdylib"]

[profile.uat]
inherits = "dev"

[dependencies]
foundation_signals = { path = "/path/to/ewe_platform/backends/foundation_signals", default-features = false, features = ["single_threaded"] }
foundation_ui_components = { path = "/path/to/ewe_platform/backends/foundation_ui_components" }
foundation_wasm_ui = { path = "/path/to/ewe_platform/backends/foundation_wasm_ui", default-features = false }
~~~

Run this command in the same terminal.

~~~sh
python3 - "$framework" <<'PYTHON'
from pathlib import Path
import sys

manifest = Path("Cargo.toml")
manifest.write_text(manifest.read_text().replace("/path/to/ewe_platform", sys.argv[1]))
PYTHON
~~~

## Mount a labeled field

Add `src/lib.rs`. The `no_mangle` attribute exports `notes` under that name for the browser loader.
The field label points to the input identifier that the component supplies.

~~~rust
use foundation_ui_components::{field, form, FieldConfig, FieldSlots, FormConfig, ValidationMode};
use foundation_wasm_ui::{html, install_app_bridge, App};
use std::cell::RefCell;

thread_local! {
    static NOTES_APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

fn validate_title(value: &str) -> Vec<String> {
    if value.trim().chars().count() < 3 {
        vec!["Enter at least three characters.".into()]
    } else {
        Vec::new()
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn notes() {
    let app = App::new();
    install_app_bridge(&app);
    let (ctx, receiver) = app.context();

    let (title, set_title) = ctx.signal(String::new());
    let (submitted, set_submitted) = ctx.signal(false);
    let (saved, set_saved) = ctx.signal(String::new());

    let (title_field, field_state) = field(
        &ctx,
        &receiver,
        FieldConfig {
            name: "title".into(),
            required: true,
            validation_mode: ValidationMode::OnChange,
            validator: Some(validate_title),
            ..FieldConfig::default()
        },
        FieldSlots {
            label: Some(html! { <span>"Note title"</span> }.into()),
            description: Some(html! {
                <p id="note-title-help">"Use at least three characters."</p>
            }.into()),
            ..FieldSlots::default()
        },
        |c, r, binding| {
            let current = title.clone();
            let submit_seen = submitted.clone();
            let for_invalid = title.clone();
            let update = set_title.clone();
            let field_input = binding.on_input;
            let field_focus = binding.on_focus;
            let field_blur = binding.on_blur;
            let runtime = std::rc::Rc::downgrade(c.runtime());
            let on_field_event = c.callback(move |event| {
                let handler = match event.event_type.as_str() {
                    "input" => {
                        if let Some(value) = &event.value {
                            update.set(value.clone());
                        }
                        field_input
                    }
                    "focus" => field_focus,
                    "blur" => field_blur,
                    _ => return,
                };
                if let Some(runtime) = runtime.upgrade() {
                    let handled = runtime.invoke_callback(handler.callback_id(), event.clone());
                    assert!(handled, "The field callback must be registered");
                }
            });
            html! { c, r,
                <input id=[binding.control_id.clone()] name="title" type="text"
                       aria-required="true"
                       aria-describedby="note-title-help note-title-error"
                       aria-invalid={(submit_seen.get() || !for_invalid.get().is_empty())
                           .then(|| if validate_title(&for_invalid.get()).is_empty() { "false" } else { "true" })}
                       value={current.get()}
                       primal:oninput={on_field_event}
                       primal:onfocus={on_field_event}
                       primal:onblur={on_field_event} />
            }
        },
    );

    let current = title.clone();
    let was_submitted = submitted.clone();
    let error_text = html! { ctx, receiver,
        <p id="note-title-error" aria-live="polite">
            {if was_submitted.get() {
                validate_title(&current.get()).join(" ")
            } else {
                field_state.errors.get().join(" ")
            }}
        </p>
    };
    let on_submit = ctx.callback(move |_| {
        set_submitted.set(true);
        let text = title.get();
        if validate_title(&text).is_empty() {
            set_saved.set(format!("Saved: {}", text.trim()));
        } else {
            set_saved.set(String::new());
        }
    });
    let (server_errors, _) = ctx.signal(Vec::<(String, String)>::new());
    let submit = html! { <button type="submit">"Save note"</button> };
    let note_form = form(
        &ctx,
        &receiver,
        FormConfig::default(),
        &server_errors,
        on_submit,
        vec![title_field.into(), error_text.into(), submit.into()],
    );
    let page = html! { ctx, receiver,
        <main id="notes">
            <h1>"New note"</h1>
            <Fragment>{note_form}</Fragment>
            <p id="note-saved" aria-live="polite">{saved.get()}</p>
        </main>
    };
    app.mount(page);
    app.stabilize().expect("Mount the note form");
    NOTES_APP.with(|slot| *slot.borrow_mut() = Some(app));
}
~~~

The application owns the title and saved message. A signal stores a value and updates the parts of the view that read it.
The browser mount uses one callback for all events on this input. That callback selects a field handler by event name.
An input event also updates the title. The field checks that title and tracks changes.
The field owns its focus, error, and validity signals. The application reads those signals to display help.
The form calls your submit callback. The callback checks the current title and updates the saved message.
`install_app_bridge` connects browser events to this app's Rust callbacks.
`app.mount` attaches the tree to the page. `app.stabilize` sends the first update to the browser.
Keep the app in `NOTES_APP` so its signals and callbacks stay alive after `notes` returns.
[Field API](../../src/field_state.rs), [form API](../../src/input.rs), [app mount](../../../foundation_wasm_ui/src/app.rs)

## Load the page

Add `site/index.html`. This loader connects the browser runtime before it calls the Rust entry point.
The submit listener keeps the local form on the same page.

~~~html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <title>Notes</title>
  <style>
    body { font: 1rem system-ui; max-width: 34rem; margin: 2rem auto; }
    .field-label { display: block; font-weight: 600; }
    .field[data-focused] input { outline: 2px solid royalblue; }
    #note-title-error { color: firebrick; min-height: 1.5em; }
    .tabs-tab[aria-selected="true"] { font-weight: 700; }
  </style>
</head>
<body>
  <script type="module">
    import { FoundationWasm } from "./foundation-wasm.js";
    import { registerFrameApp } from "./foundation-ui-bootstrap.js";
    document.addEventListener("submit", event => {
      if (event.target.closest("#notes")) event.preventDefault();
    });
    const runtime = new FoundationWasm();
    const response = await fetch("./notes.wasm");
    if (!response.ok) throw new Error("Unable to load the notes application");
    const { instance } = await WebAssembly.instantiateStreaming(response, { abi: runtime.web_abi });
    runtime.init(instance);
    registerFrameApp(runtime);
    instance.exports.notes();
  </script>
</body>
</html>
~~~

Build the Rust library from the application directory. Copy the guest and its runtime files to `site`.

~~~sh
cargo build --profile uat --target wasm32-unknown-unknown --lib
target_dir=$(cargo metadata --no-deps --format-version 1 |
  python3 -c 'import json, sys; print(json.load(sys.stdin)["target_directory"])')
cp "$target_dir/wasm32-unknown-unknown/uat/notes.wasm" site/
cp "$framework"/backends/foundation_wasm_ui/runtimes/foundation-ui-*.js site/
cp "$framework/backends/foundation_wasm_ui/runtimes/foundation-wasm-ui.js" site/
cp "$framework/backends/foundation_wasm/runtime/foundation-wasm.js" site/
python3 -m http.server 8183 --bind 127.0.0.1 --directory site
~~~

1. Open `http://127.0.0.1:8183/`.
2. Click **Note title**. The label puts focus on the input. The input gets a blue outline.
3. Type `Hi`. The form shows **Enter at least three characters.**
4. Click **Save note**. The page keeps the error and leaves the saved message empty.
5. Replace the title with `Trip notes` and press Enter. The error clears and the page shows **Saved: Trip notes**.
6. Press Tab to leave the field. The blue outline clears.

Stop the server with Ctrl+C when you finish.

See [component usage](../usage/index.md) to add tabs and connect more controls.
