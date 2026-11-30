# Internals

[Manual](../index.md)

## Follow a template conversion

```mermaid
flowchart LR
    Value[Template expression] --> Convert[Public conversion trait]
    Convert --> Tree[Html tree and parts]
    Tree --> Consumer[Markup or view lowering]
```

The macro converts expression values into the shared tree. A consumer serializes the tree as markup or converts it to rendering operations.

[Tree and conversions](../../src/html.rs) define names, children, and attribute values.
[Parts](../../src/parts.rs) describe reactive slots. [Platform types](../../src/platform_types.rs) give consumers shared types.
[Markup](../../src/markup.rs) controls how serializable elements, attributes, and text appear.

## Change a conversion

Keep text escape behavior and absent attributes compatible.
Check both a direct value and the same value used in a template expression.
Run the [trait tests](../../tests/html_tests.rs), [markup checks](../../tests/markup_tests.rs) and [macro scenarios](../../../foundation_macros/docs/scenarios/README.md).
Check the [runtime view cases](../../../foundation_ui_runtime/tests/view_macro_tests.rs) and the [browser macro cases](../../../foundation_wasm_ui/tests/html_macro_tests.rs).
