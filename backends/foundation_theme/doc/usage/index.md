# Usage

[Manual](../index.md)

## Choose a declaration and output

Use `Theme::new()` when your application supplies token values at run time.
Use the `theme!` macro or `ThemeTokens` derive when the values belong to a source declaration.
Each declaration form passes tokens to the same output generator. The [declaration guide](../../README.md) describes the available forms.

Read the token list with `GeneratedTheme::tokens`. Use `to_css()` for the browser.
Enable `native-manifest` and use `native_manifest()` to give a native renderer the utility table.
The [dual-output assertion](../../tests/theme_tests.rs) checks both with the same input tokens.

Use the [palette functions](../../src/palette.rs) to derive groups of colors and [curve functions](../../src/curve.rs) to shape scales.
See the [browser theming guide](../../../foundation_wasm_ui/docs/theming.md) when you apply a theme to an application.
