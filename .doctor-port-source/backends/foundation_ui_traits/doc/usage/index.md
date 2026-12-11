# Usage

[Manual](../index.md)

## Compose children and attributes

Use `Html::text` for a text node and `Html::new` for an empty group.
Use `IntoHtml` for optional children, vectors, strings, and scalar values.
Use `IntoAttrValue` for attribute values. An absent optional value omits its attribute.
The [conversion implementations](../../src/html.rs) show which inputs the macros can accept.
Run the [short text tree](../getting-started/index.md#return-a-short-text-tree) to turn strings and numbers into children.

Choose owned strings when the value must outlive local input.
A slot is a place where a template reads a value. A `Part` identifies a text, attribute, or event slot that the runtime can update.
In a reactive browser template, read a signal inside the child slot that needs it.
See [template composition](../../../foundation_wasm_ui/docs/composition.md) and [reactivity](../../../foundation_wasm_ui/docs/reactivity-and-events.md).

Use `Html::to_markup` for an escaped markup string. Use the [runtime lowering API](../../../foundation_ui_runtime/doc/usage/index.md) when the host needs view operations.
