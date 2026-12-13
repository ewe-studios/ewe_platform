# Start a browser note form

[Component manual](../index.md)

## Add components to your app

Add a labeled note field and a Save button to a browser application that already mounts views with `foundation_wasm_ui::App`.
Install the WebAssembly target for your application's active Rust toolchain.

~~~sh
rustup target add wasm32-unknown-unknown
~~~

Add these entries to your application's Cargo manifest. The component crate needs no feature flags.

~~~toml
[dependencies]
foundation_ui = { version = "0.1.5", features = ["web"] }
foundation_wasm_ui = { version = "0.1.13", default-features = false }
~~~

## Mount a labeled field

Add this function to your application. Call `mount_notes(&app)` from your browser entry point after you install the app bridge.
The app must stay alive after the entry point returns so its callbacks can receive browser events.

~~~rust
use foundation_ui::web::{field, form, FieldConfig, FieldSlots, FormConfig, ValidationMode};
use foundation_wasm_ui::{html, App};

fn validate_title(value: &str) -> Vec<String> {
    if value.trim().chars().count() < 3 {
        vec!["Enter at least three characters.".into()]
    } else {
        Vec::new()
    }
}

pub fn mount_notes(app: &App) {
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
}
~~~

The application owns the title and saved message. A signal stores a value and updates the parts of the view that read it.
The browser mount uses one callback for all events on this input. That callback selects a field handler by event name.
An input event also updates the title. The field checks that title and tracks changes.
The field owns its focus, error, and validity signals. The application reads those signals to display help.
The form calls your submit callback. The callback checks the current title and updates the saved message.
`install_app_bridge` connects browser events to this app's Rust callbacks.
`app.mount` attaches the tree to the page. `app.stabilize` sends the first update to the browser.
[Field API](../../src/web/field_state.rs), [form API](../../src/web/input.rs), [app mount](../../../foundation_wasm_ui/src/app.rs)

## Run the form

Run your browser application as usual.

1. Click **Note title** to focus the input.
2. Type `Hi` and click **Save note**. The error says **Enter at least three characters.**
3. Replace the title with `Trip notes` and press Enter. The page shows **Saved: Trip notes**.
4. Press Tab to leave the field. The field clears its focus state.

The save callback keeps the displayed result in memory. Reload the page to start with a blank form.
Prevent page navigation if your host does not already handle local submissions.
Add this listener to the browser entry script.

~~~js
document.addEventListener("submit", (event) => {
  if (event.target.matches("#notes form")) event.preventDefault();
});
~~~

If you need a browser host, start with the [local counter](../../../foundation_wasm_ui/docs/getting-started.md#mode-1-wasm-in-the-browser-client-side).
Once it runs, call `mount_notes(&app)` from the same entry point.
Next, [add keyboard tabs](../usage/index.md#add-keyboard-tabs).
