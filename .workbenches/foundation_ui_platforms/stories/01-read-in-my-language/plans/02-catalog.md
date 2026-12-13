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
    E --> G[Locale files in both formats]
```

The package build script reads inputs and writes only its generated output directory.

1. Use a shared Rust build library. Call it from the consuming package build script.
2. Parse the syntax tree for literal messages. Keep stable keys, source patterns, argument names and source locations.
3. Start with explicit `foundation_i18n::text!` calls. Reuse the template classifier when the renderer provides it.
4. Collect complete messages. Never store argument values. Distinguish source keys from stable names.
5. Check conflicting keys, unknown arguments, missing arguments and malformed patterns. Preserve intentionally empty entries.
6. Sort the generated index. Track source folders, the manifest and catalog inputs so additions and deletions trigger a new scan.
7. Read one reviewed locale file without changing it. Reserve edits for an explicit synchronization command.
8. Test a consumer with French commands and reordered names. Load its generated catalog through the same resolver as the application.

## Write both locale files

Each successful package build writes two locale files in the Cargo output directory (`OUT_DIR`).
Use Tom's Obvious, Minimal Language (TOML) and JavaScript Object Notation (JSON).

| File | Purpose |
| --- | --- |
| `i18n.locales.toml` | Give translation tools the validated locale tables. |
| `i18n.locales.json` | Give web clients and other tools the same tables. |

The package root keeps the translator's original locale file. Never write generated files over that input.
Use the complete source text as the outer key. Use the language tag as the inner key.
For example, `catalog["File"]["fr"]` returns `Fichier`. The following examples describe the same map.

```toml
["File"]
en = "File"
fr = "Fichier"
ja = "ファイル"
yue = "檔案"
zh = "文件"
```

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

Use no wrapper around the map. Include every extracted message, even without a translation.
Each message has five default languages.
Use English (`en`), Chinese (`zh`), French (`fr`), Japanese (`ja`) and Cantonese (`yue`).
Keep Chinese and Cantonese separate. Retain additional language tags and more specific regional translations.
Use the complete source pattern for a missing default value. Preserve a deliberate empty string.
A fallback gives a readable value. It does not certify a translation.
Keep the source pattern in the source index. Let the resolver apply its existing locale fallback rules.
Use the complete source pattern for a unique message with a stable key.
If different messages share a source phrase, use their distinct keys to keep the meanings separate.
Reject ambiguous output keys. Never silently replace a translation.
Keep the source index and the Rust resolver as separate outputs. Keep the original catalog input readable.
Read the new text-first tables as reviewed input. Reject conflicting input files and report both paths.
The resolver and both files use the same validated data. Look up the message before selecting the exact or fallback language.
Sort the keys and language tags. Keep Unicode, named arguments, quotes, line breaks and empty translations intact.
Never emit user values.

### Check the output pair

1. Generate both files through the build script and the package function.
2. Parse both files. Compare all source keys, tags and exact string values.
3. Check the French command and Japanese counter against the compiled resolver.
4. Rebuild with the same inputs. Compare the bytes of each output with its previous bytes.
5. Remove a language and then the input. Check that default tags return to the source. Check that removed extra tags disappear.
6. Reject invalid entries before replacing either file. Report write failures with the output path.
7. Verify that the original input keeps its content and comments.
8. Read each generated format back as input. Check that both builds produce the same translations.
9. Test a key with punctuation, a missing translation, an empty translation and two meanings of the same phrase.
10. Check all five defaults on each row, with no input and with a partial catalog.
11. Verify independent Chinese and Cantonese values. Keep region-specific and other language entries.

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

## Foundation integration

Use `foundation_ui_template` for the syntax that `foundation_macros` and `foundation_i18n_build` share.
Compare both generated files with the consumer output for English, Chinese, French, Japanese and Cantonese.
Check that `foundation_i18n` resolves the same complete message on each host. Keep the parser out of the host.

Use the [runtime catalog](../../../runtime-catalog.md) to check local and server delivery.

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
