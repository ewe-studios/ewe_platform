# Usage

[Manual](../index.md)

## Configure and compose controls

Select the component from the [catalog](../../docs/catalog.md). Pass its config and slot values to the component function.
A slot holds content the application supplies. Use it for a label, description, trigger, or error message.
Use signal getters for current state and event handlers or setters to request changes.
Apply your stylesheet to the component's documented classes and data attributes.

## Keep form behavior and accessibility connected

Use `field` for validation state. A custom input can use the returned `FieldBinding`.
Connect the callbacks to input, focus, and blur events. Keep the binding's control identifier on the input.
An associated label and error text help assistive technology identify the field.
See [form and field behavior](../../docs/forms-and-fields.md) and [component conventions](../../docs/conventions.md).

Use the [browser runtime](../../../foundation_wasm_ui/doc/usage/index.md) to create the context, mount the view, and flush changed signals.
## Wrap a field in a form

Pass the field tree as a `Slot` and provide a submit callback built with `ctx.callback`.
Pass the current error signal to the form signature. Render messages explicitly in the field slots.
Read validated values in your submit callback before you pass them to the application action.
See the [form function](../../src/input.rs) for the callback and slot arguments.
