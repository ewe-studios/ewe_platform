# Prepare a package translation catalog

A catalog maps authored messages to display text for each language.
The build scans a package and checks the translator's Tom's Obvious, Minimal Language (TOML) file.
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

```toml
version = 1

[locales.fr]
File = "Fichier"

[locales.ja]
photo-counter = "{total}枚中{current}枚目"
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

## Scan source and export an index

The source index is `i18n.index.toml` in Cargo's output directory.
It lists complete source patterns, source or stable key types, argument names and call locations.
All locations are relative to the package directory. Values passed to arguments stay in the application.
Call `scan_package` and `PackageIndex::to_toml` to export the same index without a build.
The build reads `i18n.locales.toml` and leaves the file untouched.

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
Automatic template extraction has separate verification.

## Verify

The [consumer](../../integration/foundation_i18n_consumer) runs its build script and resolves its generated catalog.
Its tests exercise a French command, an empty translation, source fallback and Japanese argument order.
The package tests check deterministic output, source and catalog changes, and diagnostics.

```sh
cargo test -p foundation_i18n_build -p foundation_i18n_consumer
```
