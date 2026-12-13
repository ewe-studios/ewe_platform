# foundation_theme

## Why

I define a product's colors and spacing as shared design values.
The theme gives those values names and produces browser styles or a native theme manifest.
I can change a palette or a token and check which values each host receives.

### Share Todo's color and spacing

Todo declares its theme once. The builder takes named values and produces a theme that both browser and mobile build paths can read.

```rust
use foundation_theme::{GeneratedTheme, Theme};

pub fn todo_theme() -> GeneratedTheme {
    Theme::new()
        .color("primary", "#155f59", Some("#9ae4d8"))
        .spacing("md", "8px")
        .spacing("lg", "12px")
        .spacing("sm", "4px")
        .build()
}
```

The first color is the light value. The second is the dark value. Todo's build script stages `theme.css` with `todo_theme().to_css()`. The mobile bridge calls `todo_theme().native_manifest()` under the theme's `native-manifest` feature. The same spacing and color values reach both outputs.
[Todo theme](../foundation_ui_native/examples/ui_todo/src/theme.rs) · [Browser stylesheet staging](../foundation_ui_native/examples/ui_todo/build.rs) · [Native manifest](../foundation_ui_native/examples/ui_todo/src/mobile.rs)

[Manual](doc/index.md)

A design token is a named style value. The macro, derive, and builder send these values to one Cascading Style Sheets (CSS) generator.
Use palettes to choose groups of colors. Use Bézier curves to control how values change across a scale.
The crate needs allocation and works without the Rust standard library.

## Contents
- [Why this crate](#why-this-crate)
- [Defining a theme](#defining-a-theme) — `theme!{}`, `Theme` builder, derive
- [`GeneratedTheme`](#generatedtheme)
- [Using it with `App`](#using-it-with-app)
- [The CSS it generates](#the-css-it-generates)
- [Calculable utility scales](#calculable-utility-scales)
- [Generative palettes (`palette`)](#generative-palettes-palette)
- [Bézier curves (`curve`)](#bézier-curves-curve)

---

## Why this crate

A theme is a table of design tokens (colors, spacing, radii…) and the CSS those
tokens imply (`:root` custom properties, a dark-mode block, utility classes).
That CSS must be generated **the same way** no matter how the tokens were
declared. This crate is that single source of truth:
`theme_css(&[ThemeToken]) -> String`. Everything else is a front-end over it.

> Full rationale: `specifications/39-foundation-wasm-ui/decisions/021-theme-macro-and-runtime.md`.

---

## Defining a theme

The three declaration forms produce the same output. Choose the form that matches where the values come from.

### 1. `theme!{}` macro at compile time

The declaration has named blocks. Write dimensions without quotes. Import the macro from `foundation_macros` or `foundation_wasm_ui`.

```rust
let theme = theme! {
    colors  { primary: { light: "#3b82f6", dark: "#60a5fa" },  // explicit dark
              secondary: "#10b981",                            // dark auto-derived
              bg: "#ffffff" }
    spacing { sm: 8px, md: 16px, lg: 24px }                    // unquoted dimensions
    radius  { sm: 4px }
    shadow  { soft: "0 1px 2px rgba(0,0,0,.1)" }               // quote multi-part values
};
```

- **Blocks** (a fixed, enforced set; unknown = compile error): `colors`,
  `spacing`, `padding`, `margin`, `radius`, `shadow`, `font_size`, `animation`.
- **Values**: a bare suffixed literal (`16px`, `250ms`, `1.5rem`) — no quotes;
  or a quoted string for colors / multi-part values; or `{ light, dark }`.
- Returns a `const`-capable `GeneratedTheme` with compile-time `&'static str` CSS.

### 2. `Theme` builder — runtime, no macro

For themes assembled from config/values at runtime:

```rust
use foundation_theme::Theme;

let theme = Theme::new()
    .color("primary", "#3b82f6", Some("#60a5fa"))
    .color("secondary", "#10b981", None)   // None → dark auto-derived
    .spacing("md", "16px")
    .radius("sm", "4px")
    .build();                              // -> GeneratedTheme (owned CSS)
```

### 3. `#[derive(ThemeTokens)]` — legacy, retained

The derive reads `#[token(...)]` attributes. It generates `Theme::CSS`, `Theme::new()`, and `css_string()`.

---

## `GeneratedTheme`

```rust
let theme: GeneratedTheme = /* theme!{} or Theme::build() */;
theme.to_css();                 // &str — inject into <head>
theme.tokens();                 // &[ThemeToken] — inspect
theme.value("color", "primary") // Option<&str> — look up a token
```

`GeneratedTheme { css: Cow<'static,str>, tokens: Cow<'static,[ThemeToken]> }`
unifies the macro (`Cow::Borrowed`, `const fn from_static`) and the builder
(`Cow::Owned`, `from_tokens`).

---

## Using it with `App`

`App` (in `foundation_wasm_ui`) owns the theme and injects its CSS into `<head>`
on install:

```rust
let app = App::new().theme(theme! { colors { primary: "#3b82f6" } });
let t   = app.get_theme();   // Option<&GeneratedTheme>
```

---

## The CSS it generates

`theme_css` emits, in order:
1. `:root { --{category}-{name}: {light}; … }` custom properties;
2. a `@media (prefers-color-scheme: dark)` block — colors only; explicit dark
   verbatim, missing dark colors **auto-derived** at ~80% luminance
   (`#10b981 → #0d9467`); non-hex values left alone;
3. per-category utility classes — `color`→`.bg-/.text-/.border-`,
   `spacing`→`.p-/.m-`, `radius`→`.rounded-`, `shadow`→`.shadow-`, etc.;
4. the built-in utilities + the generated numeric scales (below).

---

## Calculable utility scales

Every numeric utility is a pure function of its index, so the set is complete
and predictable (no missing `opacity-35`). Named tokens (`.p-md`) and numeric
scales (`.p-16`) coexist by namespace.

| prefix | property | range / step | units (primary first) |
|--------|----------|--------------|------------------------|
| `opacity` | opacity | 0–100 / 5 | ratio (`.opacity-50` = .5) |
| `w` / `h` | width/height | 0–100 / 5 | `%` (bare) + `vw`/`vh` |
| `p` / `m` / `gap` | padding/margin/gap | 0–64 / 4 | `px` (bare) + `rem` |
| `text` | font-size | 8–72 / 2 | `px` (bare) + `rem`/`em`/`vh` |
| `border` | border-width | 0–8 / 1 | `px` (bare) + `rem`/`em` |
| `font` | font-weight | 100–900 / 100 | raw |

Bare class = primary unit (`.text-16` = 16px); unit-tagged twins let you pick
the measured property (`.text-56-rem`, `.h-50-vh`).

> Philosophy & how to add a scale:
> `specifications/39-foundation-wasm-ui/features/09-scoped-styles-theme/token-scale-design-guide.md`.

---

## Generative palettes (`palette`)

Generate a set of related colors and pass it to `Theme`.

```rust
use foundation_theme::palette::{pastel, gaming, ramp, dual_theme, Hsl};

let soft   = pastel(20.0, 5);            // 5 soft pastels, hues evenly spread
let neon   = gaming(0.0, 6);             // 6 vivid/neon colors
let shades = ramp(210.0, 0.6, 9, 0.42, 1.0); // a 9-step light→dark blue ramp,
                                              // lightness eased by a Bézier
let (light, dark) = dual_theme(210.0, 0.6, 5); // MIRRORED light & dark palettes
                                               // designed to pair as theme modes
let hex = Hsl::new(210.0, 0.6, 0.5).to_hex();  // "#3380cc"-ish
```

- `pastel` / `gaming` — even-hue sets at a soft / punchy `(s, l)`.
- `ramp` — single-hue shade scale, lightness distributed along a cubic Bézier.
- `dual_theme` — two opposite lightness curves → a light palette and a dark
  palette whose tokens are visual counterparts.
- `Hsl` — `to_hex()` / `to_rgb()`, `no_std`-safe (pure arithmetic, no trig).

Pass the palette to the builder.

```rust
let [c0, c1, c2, c3, c4] = /* pastel(...) as array */;
let theme = Theme::new().color("brand-1", &c0, None).color("brand-2", &c1, None).build();
```

## Bézier curves (`curve`)

A Bézier curve changes the spacing between steps in a color scale. The same curve can set style transition timing.

```rust
use foundation_theme::curve::{cubic_bezier, ease, sample, svg_path, cubic_bezier_css, Point};

let p = cubic_bezier(Point::new(0.,0.), Point::new(0.,1.), Point::new(1.,1.), Point::new(1.,0.), 0.5);
let e = ease(0.5, 0.42, 1.0);                 // 1D ease value in [0,1]
let pts = sample(/* p0..p3 */, 24);           // 24 points along the curve
let d = svg_path(/* p0..p3 */);               // "M … C …" for an <svg> path
let css = cubic_bezier_css(0.42, 0.0, 0.58, 1.0); // "cubic-bezier(…)" timing fn
```

`no_std`-safe: cubic Béziers are pure polynomials (no `sqrt`/`powf`/trig).

## Shared control utilities

One theme produces the web stylesheet and the optional native theme manifest.
Enable the crate feature `native-manifest` to call `GeneratedTheme::native_manifest()`.
Pass that text to the Swift or Kotlin host. Utility names travel in the frame. They need no numeric registration.

| Class | Theme token | Web | SwiftUI | Android |
|---|---|---|---|---|
| `text-primary` | color `primary` | Text color | Foreground color | Text or button label color |
| `bg-panel` | color `panel` | Background | Background | Background |
| `p-md` | spacing or padding `md` | Padding | Padding in logical points | Density-independent padding |
| `text-body` | font-size `body` | Font size | Scaled font size | Scaled text size |

Use `ios-`, `android-`, or `web-` before a utility name for an override.
A matching prefix wins over shared classes. The last matching class at the same level wins.
An explicit node property wins over a class. Ordinary browser classes remain available for application stylesheets.

Native renderers accept hexadecimal colors with three, four, six, or eight digits.
Native lengths accept a nonnegative number with an optional `px` or `pt` suffix.
Each numeric unit maps to one logical platform unit. Font sizes follow system text scaling.
Percentages, viewport units, and relative font units require layout or font context.
The native renderer skips unsupported values and keeps other styles and children.

## Doc

- [Theme overview](doc/index.md)
  - [Targets and features](doc/index.md#targets-and-features)
  - [Topics](doc/index.md#topics)
- [Build a small product theme](doc/getting-started/index.md)
  - [Use it in an application](doc/getting-started/index.md#use-it-in-an-application)
  - [Build a small theme](doc/getting-started/index.md#build-a-small-theme)
- [Choose a theme declaration and output](doc/usage/index.md)
  - [Choose a declaration and output](doc/usage/index.md#choose-a-declaration-and-output)
