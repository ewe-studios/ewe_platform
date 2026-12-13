# Prepare a package translation catalog

A catalog maps authored messages to display text for each language.
The build scans a package and checks the translator's locale file.
The compiled resolver uses the selected language during a render.

## Set up the package

1. Add `foundation_i18n` as a dependency and `foundation_i18n_build` as a build dependency.
2. Call `foundation_i18n_build::build()` from the package's `build.rs`.
3. Write complete messages. Give each value a name.

```rust
foundation_i18n::text!(ctx, "File");
foundation_i18n::text!(ctx, key = "photo-counter", "Photo {current} of {total}", current = 2, total = 5);
```

4. Put the reviewed translations in `i18n.locales.toml` beside the package manifest.
   Use Tom's Obvious, Minimal Language (TOML) with one table for each source pattern.

```toml
["File"]
fr = "Fichier"
ja = "ファイル"
yue = "檔案"
zh = "文件"

["Photo {current} of {total}"]
ja = "{total}枚中{current}枚目"
```

5. Include the compiled resolver and put it in the application's render context.

```rust
mod generated {
    include!(concat!(env!("OUT_DIR"), "/i18n.catalog.rs"));
}

ctx.store(foundation_i18n::RenderLanguage::new(
    "fr",
    1,
    std::sync::Arc::new(generated::Catalog),
));
```

The resolver checks the requested locale, then less specific language tags.
If the resolver finds no translation, the render uses the source pattern.
An empty translation stays empty. An entry with named values must keep every value name.
Use `{{` and `}}` for literal braces in patterns.

## Export and reuse locale files

The build writes `i18n.locales.toml` and `i18n.locales.json` to the Cargo output directory (`OUT_DIR`).
Both files contain the same map. For example, `catalog["File"]["fr"]` gives `Fichier`.
The equivalent JavaScript Object Notation (JSON) entry has this form.

```json
{
  "File": {
    "en": "File",
    "fr": "Fichier",
    "ja": "ファイル",
    "yue": "檔案",
    "zh": "文件"
  }
}
```

Every message has English (`en`), French (`fr`), Japanese (`ja`), Cantonese (`yue`), and Chinese (`zh`) entries.
Each missing default uses the complete source pattern. The exports preserve extra tags, regional translations, and empty strings.
When two messages share the same source pattern, use their distinct author keys in the locale files.
The build rejects a key that would identify more than one message.

Copy either export beside `Cargo.toml` to use it as reviewed input. Keep one locale file in the package directory.
The build also accepts legacy TOML that uses `version = 1` and tables such as `[locales.fr]`.
Legacy entries use the author key, such as `photo-counter`, when the message declares one.
The build leaves the reviewed input untouched.

## Scan source and export an index

The source index is `i18n.index.toml` in Cargo's output directory.
It lists complete source patterns, source or stable key types, argument names and call locations.
All locations are relative to the package directory. Values passed to arguments stay in the application.
Call `scan_package` and `PackageIndex::to_toml` to export the same index without a build.

Set a unique namespace to keep one package's catalog identity across machines and checkouts.
When the manifest omits it, the build hashes the local package directory to distinguish packages that share a name.
The catalog does not contain the absolute path.

```toml
[package.metadata.foundation-i18n]
namespace = "example.gallery"
source-roots = ["shared-views", "commands.rs"]
```

The default scan walks `src` and the directories of target paths declared in `Cargo.toml`.
A target path in the package directory adds only its file.
Declare other Rust folders and files in `source-roots`. This includes external modules outside the scan roots.
Tests, examples and benchmarks outside the scan roots enter the catalog through declared target paths or `source-roots`.
Symlinks, nested Cargo packages, `.git` and `target` stay outside the scan.

Use `foundation_i18n::text!` or `::foundation_i18n::text!` directly.
The scanner reads both sides of Rust feature and target conditions.
It reads ordinary and raw string literals. It checks nested calls in the context and argument expressions.
It reports visible calls inside opaque macro input and imports that rename the macro or its crate.
Use the canonical dependency name in the manifest. Macro expansion, renamed dependencies and generated sources require explicit source outside this scan.
The scanner uses the same template parser as the compiler.

## Scan templates

Use the qualified paths from `foundation_macros` or `foundation_ui_runtime`.
Direct macro imports such as `use foundation_ui_runtime::html` produce a diagnostic with the supported path.
The scanner also reports aliases and glob imports from those crates.
The scanner supports pure `html!`, `foundation_macros::html_view!`, and the named placement macros.
It also supports receiver forms that require frame generation.
A `foundation_macros::html!` receiver can select the legacy reactive path.
The scanner visits its Rust expressions and leaves its automatic text outside the catalog.

The catalog includes complete literal body text and visible attributes such as `aria-label` and `alt`.
It reads both sides of `Either` and visits supported Rust inputs for nested authored messages.
Values, identifiers, action names, event code, styles and scripts stay outside the catalog.
Set `translate="no"` to keep template text and visible attributes unchanged.
Use a complete explicit message for a sentence that mixes text and dynamic values.
When adjacent inline elements have separate meanings, set `translate="yes"` on each independent label.
Use doubled braces for literal braces in an extracted template pattern.

## Verify

The [consumer](../../integration/foundation_i18n_consumer) runs its build script and resolves its generated catalog.
Its tests exercise a French command, an empty translation, source fallback and Japanese argument order.
They compare both generated locale files with the compiled resolver.
The template tests compare the source index with a full view and a named update.
The full view checks French labels, Arabic text with right-to-left direction, and protected values.
The package tests check deterministic output, source and catalog changes, and diagnostics.

```sh
cargo test -p foundation_i18n_build -p foundation_i18n_consumer
```
