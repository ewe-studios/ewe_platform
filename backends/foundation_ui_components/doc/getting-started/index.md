# Getting started

[Manual](../index.md)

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
