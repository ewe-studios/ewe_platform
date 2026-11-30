# Use and extend components

[Component manual](../index.md)

## Add keyboard tabs

Add tabs after the [note form](../getting-started/index.md). These tabs show two views of the same application.
Start on **Details**. The arrow keys move focus. Press Enter to open the focused tab.

Stop the web server with Ctrl+C. Run this command from the application directory.
It adds the traits crate to the manifest's dependency list.

~~~sh
printf '\nfoundation_ui_traits = { path = "%s/backends/foundation_ui_traits" }\n' "$framework" >> Cargo.toml
~~~

Create `src/notes_tabs.rs`.

~~~rust
use foundation_signals::Context;
use foundation_ui_components::{tabs, TabDef, TabsConfig};
use foundation_ui_traits::Html;
use foundation_wasm_ui::{html, SharedInstructionReceiver};

pub fn note_tabs(ctx: &Context, receiver: &SharedInstructionReceiver) -> Html {
    let (selected, set_selected) = ctx.signal(Some("details".to_owned()));
    tabs(
        ctx,
        receiver,
        TabsConfig::default(),
        &selected,
        set_selected,
        vec![
            TabDef {
                value: "details".into(),
                label: html! { <span>"Details"</span> },
                panel: html! { <p>"Your note title appears above."</p> },
                disabled: false,
            },
            TabDef {
                value: "history".into(),
                label: html! { <span>"History"</span> },
                panel: html! { <p>"This example stores one note."</p> },
                disabled: false,
            },
        ],
    )
}
~~~

Add `mod notes_tabs;` at the top of `src/lib.rs`. Mount the tabs after `app.mount(page)` and before `app.stabilize()`.

~~~rust
app.mount(notes_tabs::note_tabs(&ctx, &receiver));
~~~

Build and copy the guest file again. Start the web server and reload the page.

1. Use Tab to focus **Details**. Its panel says **Your note title appears above.**
2. Press Right Arrow. Focus goes to **History**. The **Details** panel stays visible.
3. Press Enter. The **History** panel opens and **Details** hides.
4. Press Left Arrow, then Enter. The **Details** panel opens again.

The application owns the selected value through a signal. Each tab uses the string `value` as its identity.
Use `TabDef.label` and `TabDef.panel` to supply the content. Keep the values unique within the page.
Set `TabsConfig.activate_on_focus` to `true` to open a tab as soon as focus moves to it.
[Tab component](../../src/tabs.rs), [keyboard focus rules](../../src/machinery/composite.rs)

## Connect a control to state

A config supplies settings that stay the same while the component is mounted.
A slot supplies content for a named place. The label and help text in the form use slots.
A signal stores a changing value. A callback runs when an event occurs, such as a click or input change.

Use this pattern to add another input to the note form.

1. Add one application signal for the field value. Read it in the submit callback.
2. Pass the field name and its validator to `FieldConfig`. Return one message for each error.
3. Put the label in `FieldSlots.label`. Use the binding's control identifier on the input.
4. Pass input, focus, and blur to the same callback. Route each event to its field handler.
   Render the field errors beside the input.
5. Include the error text identifier in `aria-describedby`. That attribute links the input to its help.

`OnChange` calls the validator for each edit. `OnBlur` calls it when the control loses focus.
With `OnSubmit`, call the validator in the submit callback. The form does not validate fields itself.
Keep one label and one associated input for each field. Give each help and error element a unique name.
[Field configuration, slots, and events](../../src/field_state.rs)

## Choose a submit button or a local action

Use a native button with `type="submit"` for the form. It sends the form submit event on click or keyboard activation.
Use `button_with_click` for a separate action such as opening a preview.
That component uses `type="button"` and runs the callback that you pass to it.

This function builds a button for a preview action. Pass the current context, its receiver, and your callback.

~~~rust
use foundation_signals::{Context, Callback};
use foundation_ui_components::{button_with_click, ButtonConfig, ButtonSlots};
use foundation_ui_traits::Html;
use foundation_wasm_ui::{html, SharedInstructionReceiver};

fn preview_button(ctx: &Context, receiver: &SharedInstructionReceiver, preview: Callback) -> Html {
    button_with_click(
        ctx,
        receiver,
        ButtonConfig::default(),
        ButtonSlots::single(html! { <span>"Preview note"</span> }),
        None,
        preview,
    )
}
~~~

The button supplies its behavior and label. The application supplies its styles and performs the preview action.
[Button configuration and slots](../../src/button.rs)
