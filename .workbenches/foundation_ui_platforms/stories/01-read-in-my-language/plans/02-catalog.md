# Prepare a package catalog

## User result

The [File command](../features/01-command.md) reads Fichier after a translator supplies French text.
A missing entry keeps File. A file named File never enters the catalog.
See the [design table](01-command.md#design-reference) for the expected result.
Follow the [language study](../../../../ewe_desktop_ui/research/gpui-kit-i18n.md#extraction-and-translation-files).

## Build flow

```mermaid
flowchart LR
    A[Package Rust sources] --> B[Parse syntax and authored messages]
    B --> C[Stable source index]
    D[Reviewed translations] --> E[Check keys and arguments]
    C --> E
    E --> F[Compiled package catalog]
```

The package build script reads inputs and writes only its generated output directory.

1. Use a shared Rust build library. Call it from the consuming package build script.
2. Parse the syntax tree for literal messages. Keep stable keys, source patterns, argument names and source locations.
3. Start with explicit `foundation_i18n::text!` calls. Reuse the template classifier when the renderer provides it.
4. Collect complete messages. Never store argument values. Distinguish source keys from stable names.
5. Check conflicting keys, unknown arguments, missing arguments and malformed patterns. Preserve intentionally empty entries.
6. Sort the generated index. Track source folders, the manifest and catalog inputs so additions and deletions trigger a new scan.
7. Read `i18n.locales.toml` without changing it. Reserve edits to this file for an explicit synchronization command.
8. Test a consumer with French commands and reordered names. Load its generated catalog through the same resolver as the application.

## Evidence

Run the consumer twice. Compare output bytes. Add, edit and delete a source file. Check that the index reflects each change.
Test raw strings, nested calls, repeated keys, conditional code, comments, private arguments and malformed input.
Show failures with a file and location. Keep nested package sources and generated files outside the default scan.
Check that a translation from another package cannot affect the command.
Run templates through the same checks before claiming automatic extraction.

## Review checks

Document supported import paths, conditional code, external modules, generated sources and nested macros.
Report unsupported syntax with its location. Distinguish missing translations from invalid ones.
Reject invalid entries with the locale, key and location. Remove stale outputs after locale deletion.
Use package-relative paths in exports. Verify package identity at extraction and lookup, including packages with the same name.
Test translation additions, edits and deletions independently of source edits.
Use the same scanner for translator export and the build. See [the examples](../features/02-catalog.md).

## Implementation reference

Use the [catalog guide](../../../../../backends/foundation_i18n_build/README.md) for the input format and scan limits.
The [consumer](../../../../../integration/foundation_i18n_consumer) loads the generated resolver in its render context.

## Template extraction

Use one host library for the parser and author text rules in both compilation and extraction.
Keep code generation in the macro library. Keep syntax dependencies outside the runtime.
Use one list for visible attributes. Retain source locations when the parser marks a complete message.
Scan both conditional branches. Include explicit nested messages in slots and named updates.
Index one key with all its source locations. Keep headings, image descriptions and accessible labels when the author supplies them.
Exclude styles, scripts, form values, action names, reference attributes, private expressions and event code.
Skip mixed sentences unless the author supplies a complete pattern. Respect the translation opt-out.
Test the inactive branch, duplicate locations, nested emphasis, matching file names, language direction and protected attributes.
Compare the source index with the rendered result in the consumer. Keep legacy receiver support open until both paths agree.

The [catalog guide](../../../../../backends/foundation_i18n_build/README.md) lists the supported qualified paths.
The [consumer tests](../../../../../integration/foundation_i18n_consumer/tests/templates.rs) compare the index and rendered operations.
