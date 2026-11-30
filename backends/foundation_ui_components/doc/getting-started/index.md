# Getting started

[Manual](../index.md)

## Use it in an application

Add the [note form function](../../README.md#build-a-note-form) to a browser application that has a mounted `App`. From `app.context()`, create a title signal. Capture the getter in a submit callback and pass the getter and setter to the form.
Mount the returned tree and call `app.stabilize()` to deliver its instructions.
The field has the accessible name **Note title** and the identifier `note-title`. Edit it, commit the change, and submit to read the updated title in the callback.
[Browser mount guide](../../../foundation_wasm_ui/docs/getting-started.md) · [Component implementation](../../src/input.rs)

Add a field wrapper when the application needs validation or focus state, as shown below.

## Add a validated field to a form

Open the [form walkthrough](../../docs/forms-and-fields.md) in a browser application that already has an `App` and receiver.
Put the field inside your form. Supply a nonempty value validator and select `ValidationMode::OnChange`.
Use the field binding to give the input its name and wire its input, focus, and blur callbacks.
Add a visible label through the field slots. The label then refers to the same control identifier.

Test the flow from the repository root.

```sh
cargo test --locked --profile uat -p foundation_ui_components --test components_tests field_binding_input_and_blur_drive_state
```

The field starts without a validity result. Focus sets `focused`. Enter `hi` to set `filled`, `dirty`, and `valid`.
Clear the value to get `required`. Blur sets `touched` and clears `focused`.
[Executable field case](../../tests/components_tests.rs)
