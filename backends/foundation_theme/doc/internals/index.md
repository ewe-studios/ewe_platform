# Internals

[Manual](../index.md)

## Follow token resolution

```mermaid
flowchart LR
    Declare[Builder, macro, or derive] --> Tokens[Ordered token values]
    Tokens --> Css[Browser stylesheet]
    Tokens --> Native[Native utility manifest]
```

Both outputs use the same resolved token values. Enable `native-manifest` to write the native manifest.

The [theme implementation](../../src/lib.rs) owns token categories, dark resolution, and utility generation.
[Palette](../../src/palette.rs) and [curve](../../src/curve.rs) produce inputs for that code.

## Extend a token or utility

Add the category or utility in the common generator when both outputs need it.
Keep the same resolved value for each appearance. Test missing, explicit, and derived dark values where applicable.
Run the default [theme tests](../../tests/theme_tests.rs), the same tests with `--features native-manifest`, and [palette checks](../../tests/palette_tests.rs).
Check the [browser consumer](../../../foundation_wasm_ui/tests/theme_tests.rs) and the [macro scenario index](../../../foundation_macros/docs/scenarios/README.md) when declaration syntax changes.
