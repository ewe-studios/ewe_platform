---
status: draft
review: pending-owner-discussion
---

# Translation catalogs and render-time language

[Return to the GPUI Kit study](gpui-kit.md).

The owner wants a Rust call such as `foundation_i18n::text!(ctx, "Next image")` and a catalog that outside translation tools can update.
Can the same call produce the correct text on web, Android, iOS, and desktop without delaying a render?

- [Existing code](#existing-code)
- [Extraction and translation files](#extraction-and-translation-files)
- [Render-time language](#render-time-language)
- [Catalog sources and caches](#catalog-sources-and-caches)
- [One phrase on four hosts](#one-phrase-on-four-hosts)
- [Checks and open decisions](#checks-and-open-decisions)

## Existing code

Source read on 2026-12-12. The study index records both source revisions.

- A search of tracked Ewe Rust, Cargo, and Markdown files finds no `foundation_i18n` crate or `i18n.locales` catalog. The Greeting example writes visible text and accessibility labels in the shared view. [Greeting view](../../../backends/foundation_ui_native/tests/acceptance/greeting/app/application.rs#L66-L95).
- `foundation_context::Ctx` stores values by Rust type. It accepts `Send + Sync` entries and returns a shared reference. `fork` copies the entry map and shares its values. [Entry lookup](../../../backends/foundation_context/src/lib.rs#L436-L489) · [Fork behavior](../../../backends/foundation_context/src/lib.rs#L687-L712).
- The action context exposes the supplied `Ctx` through `inner()`. `NativeCore::builder` accepts a host context. The shared render action already selects web, mobile, or desktop. [Action context](../../../backends/foundation_ui_runtime/src/action/context.rs#L48-L73) · [Inner context](../../../backends/foundation_ui_runtime/src/action/context.rs#L142-L149) · [Native builder](../../../backends/foundation_ui_native/src/core.rs#L138-L154) · [Platform dispatch](../../../backends/foundation_ui_runtime/src/view/platform.rs#L88-L100).
- Kit Component uses `rust-i18n` with English fallback and a locale setter. Story extends the Component catalog with namespaced entries. Its test checks both the French and English names for January. [Component locale functions](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/lib.rs#L128-L164) · [Story layering](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/lib.rs#L198-L204) · [Story check](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/lib.rs#L1265-L1276).

Kit shows that a library and application can layer different catalogs. Ewe can apply that idea with a language context for each screen or request.

Repeat the Ewe source search from the assigned worktree.

```sh
git grep -n -E 'foundation_i18n|rust.i18n|fluent[_-]bundle|i18n\.locales' HEAD -- '*.toml' '*.rs' '*.md'
rg -n 'pub fn (get|store|fork)\b' backends/foundation_context/src/lib.rs
rg -n 'pub fn inner|pub fn for_render_on_platform' backends/foundation_ui_runtime/src/action/context.rs
rg -n 'pub fn builder|fn host_context' backends/foundation_ui_native/src/core.rs
```

At the inspected Ewe revision, expect no matches from the first command and matches from the other commands.

## Extraction and translation files

### Package boundary

A Cargo build script runs for its own package before that package compiles.
A `build.rs` in the translation library cannot discover all packages that depend on the library.
Each participating package calls a shared scanner from its own `build.rs` through a build dependency. The scanner reads that package's manifest and declared roots.
A workspace command can call the same scanner for several packages. Each package keeps its own namespace and catalog version.
[Cargo build scripts](https://doc.rust-lang.org/cargo/reference/build-scripts.html#life-cycle-of-a-build-script) · [Cargo environment](https://doc.rust-lang.org/cargo/reference/environment-variables.html#environment-variables-cargo-sets-for-build-scripts).

### Literal contract

- Recognize the canonical `foundation_i18n::text!` path and parse its arguments as Rust tokens. Accept normal and raw string literals. Reject dynamically computed keys in this form.
- Scan the package's declared Rust target roots and their source directories. Include configured custom paths and a chosen policy for tests, examples, and benchmarks.
- Scan both sides of target and feature conditions when the catalog serves multiple hosts. Exclude generated files and nested Cargo packages by default.
- Parse Rust structure, then visit token groups inside Ewe's `html!` and other supported template macros. A standalone syntax-tree visitor does not inspect calls nested in opaque macro input.
- Diagnose unsupported aliases, generated calls, and ambiguous syntax according to the documented grammar. Allow a generated component to supply an explicit key manifest.
- Record package namespace, literal, relative source spans, placeholder names, and optional translator context. Sort and deduplicate by namespace and key. Report incompatible shapes at their call sites.

The executable scanner can use a Rust parser such as Syn. A source parser has no compiler name resolution or macro expansion.
Treat module files outside defaults as declared inputs. Keep the same syntax rules in the scanner and message macro.
[Source parsing](https://docs.rs/syn/latest/syn/fn.parse_file.html) · [Ewe template macro](../../../backends/foundation_macros/src/lib.rs#L753-L767).

### Catalog ownership

A catalog maps message keys to text patterns in one or more languages. A namespace identifies its owning package.
For the two-argument macro, use the source phrase as the initial key and fallback. Offer an explicit stable key with a source phrase for long-lived copy.
A repeated short phrase with two meanings needs distinct stable keys or translator context.

| File or stream | Writer | Rule |
| --- | --- | --- |
| Generated source index and compiled catalog in Cargo's output directory (`OUT_DIR`) | Consumer build script | Read Rust sources and the checked-in translation file. Produce deterministic artifacts. Repeat only when inputs change. |
| `i18n.locales.toml` in the package, or a chosen JavaScript Object Notation (JSON) equivalent | Explicit synchronization command and translation tools | Add new keys without removing translations. Keep the source phrase, its hash, a version, status, and translated patterns. |
| Per-language runtime artifact | Catalog release task | Publish a validated, versioned catalog from the same source. Preserve package namespaces. |

Cargo builds keep their outputs under `OUT_DIR`. An explicit export or sync command produces or enhances the file that translation tools own.
An ordinary build and an offline build read catalog inputs without changing them.
Register each input and source directory with `rerun-if-changed` so Cargo observes additions, edits, and deletions.
Watch the manifest, extraction settings, and checked-in catalogs. Replace only the files the generator owns in the persistent output directory.
[Cargo output directory](https://doc.rust-lang.org/cargo/reference/build-scripts.html#outputs-of-the-build-script) · [Cargo change detection](https://doc.rust-lang.org/cargo/reference/build-scripts.html#change-detection).

An export should present one stable row per key so an outside tool can translate a file without building Rust.
Apply imports by namespace, key, and source hash. Preserve other locales, manual edits, and translator metadata.
Use an atomic write and reject a stale import when its base changed. Mark removed entries obsolete and changed source text for review.
Validate duplicate keys, message version, language tags, placeholder names, and plural forms before publishing.
Tom’s Obvious, Minimal Language (TOML) is readable in reviews and supports comments. JSON is simple to exchange with tools. Select one editable format and define a round-trip test.

## Render-time language

A locale is a language tag that can also identify a script or region. Use standard language tags such as `fr-CA`.
The proposed `CurrentLanguage` trait supplies the current locale and generation to the host.
The host reads the provider once at render entry and binds the locale and matching catalog snapshot as one immutable value.
Bind that value as a typed entry in a render-scoped `Ctx`. A server can fork the service context and supply the entry per request.
The application passes the render context or `ctx.inner()` from an action context. The macro resolves and formats text from that entry.
Each call sees the same locale and catalog generation for that render, even while a background refresh publishes another snapshot. [Language tags](https://www.rfc-editor.org/rfc/rfc5646.html).

| Scope | Candidate language source |
| --- | --- |
| Local device or desktop window | Application language override, then its host's user or device preference, then the application default. |
| Browser | Application language override or browser preferences. A local browser host can observe language changes. [Browser preferences](https://developer.mozilla.org/en-US/docs/Web/API/Navigator/languages). |
| Server render and action | An allowed application or session language and the client's ordered preferences, bound to the request. A server configuration supplies the default or an explicit policy. |

Keep locale selection and translations separate. A successful catalog refresh changes the available copy without changing the selected locale.
A missing service returns a typed initialization or render error through the existing action result. Resolve it before building the view.
A missing message follows the language fallback policy and can report one diagnostic per key.
A service never looks up a device or network setting during text rendering. The host entry point injects current values or a test double.

A settings or application event updates the language service. The host refreshes its current named view through the existing action path.
Keep committed view state, focus, and action targets when the host swaps text or re-renders.
Publish a new catalog snapshot only after validation. Coalesce refreshes and discard updates for a closed view or a stale language generation.
Align text direction, accessibility speech, and number formats with the chosen locale where each host supports them.

Use complete message patterns with named arguments. Translate the pattern and substitute values locally.
Let the locale select plural categories and format numbers. For example, use a typed `count` to choose the form for “1 image” or “3 images.”
Do not concatenate translated sentence parts. Validate that published translations accept the source argument types.
[Unicode Common Locale Data Repository message rules](https://unicode.org/reports/tr35/tr35-messageFormat.html).

## Catalog sources and caches

Text lookup reads a bounded, preloaded snapshot. It performs no disk, network, translation request, or wait for an asynchronous result.
Start with a bundled catalog and a source fallback. Treat remote delivery as a second decision.

| Candidate | Render path | Background work and cache identity |
| --- | --- | --- |
| Bundled local catalog | Always available offline. Use a validated compiled table. | Load at startup or from embedded bytes. Identify by namespace, catalog revision, and locale. |
| Published remote catalog | Read the most recent validated table in memory. Use the bundled catalog during a miss. | Fetch from a content delivery network (CDN) or backing service. Cache by authority, namespace, catalog revision, and locale. Revalidate with a version or entity tag (ETag). |
| On-demand translation | Use eligible cached patterns, then the default fallback. Machine output is provisional until policy accepts it. | Submit static source patterns asynchronously with a bound and duplicate suppression. Key by namespace, key, source hash, source and target locale, provider revision, and formatting schema. |

Use the exact locale, then its supported parent, then the configured source locale or source phrase.
Apply the application's precedence between bundled reviewed text, published reviewed text, and unreviewed machine output.
Use explicit catalog revisions or source hashes to invalidate old entries.
Transient failure keeps the last valid catalog while configured expiry and retry rules allow it. A malformed update leaves the current snapshot in use.
Scope private catalogs by tenant or access policy. Keep format values and user-entered text local. Render translated strings as escaped text.

## One phrase on four hosts

This proposal traces the gallery button text `foundation_i18n::text!(ctx, "Next image")`.
The scanner exports the phrase in the gallery namespace. A translator supplies “Image suivante” for `fr`.
The build reads the result. The app injects a language service. With `fr-CA` selected, a supported `fr` fallback resolves the string.
The consumer uses the string for the button text and any explicit accessible label.
Keep the name `gallery-next` and its action reference stable. Deliver resolved text through the existing view operations.

| Host | Proposed input and result |
| --- | --- |
| Web | The browser sends language preferences to the server for server-rendered views. A local Rust renderer can receive the same choice from the browser. The document presents “Image suivante” and uses matching language metadata. [Browser language list](https://developer.mozilla.org/en-US/docs/Web/API/Navigator/languages) · [Browser text operation](../../../backends/foundation_wasm_jsruntime/runtimes/foundation-ui-frames.js#L832-L837). |
| Android | The host reads app or device preferences and supplies the selected language to the native context or server session. Compose displays the resolved label. [Android per-app languages](https://developer.android.com/guide/topics/resources/app-languages) · [Compose button](../../../mobile/android/ui/src/main/kotlin/ewe/ui/compose/EweScreen.kt#L261-L288). |
| iOS | The host reads ordered preferred languages and supplies the choice to the native context or server session. SwiftUI displays the resolved label. [Apple language preferences](https://developer.apple.com/documentation/Foundation/NSLocale/preferredLanguages) · [SwiftUI button](../../../mobile/ios/Sources/EweUI/Screen.swift#L110-L111). |
| Desktop | The GPUI application reads its app or operating system language through a host provider. The existing native view renders the translated button label. [GPUI button](../../../backends/foundation_ui_native/src/desktop/host.rs#L882-L896). |

If a server owns the action, it resolves the same locale for the initial view, action replies, and live updates.
Negotiate or carry that locale in a defined request or session field. Verify this propagation before a server proof.
After a language change to English, the same named control says “Next image.” Selecting it still advances the image.

## Checks and open decisions

| Check | Expected evidence |
| --- | --- |
| Extract a two-package fixture | Find literals in normal Rust and template groups. Include conditional files and explicit generated keys. Ignore comments and unrelated strings. |
| Repeat and change the build | Repeated builds produce equal files. Source edits, additions, deletions, and translation edits update the expected artifact. The source tree stays clean. |
| Round-trip a catalog | Add source keys and import translations without losing untouched data. Reject wrong source hashes and placeholder changes. Preserve completed locales. |
| Exercise the resolver offline | Check fallback, plurals, and placeholders offline. During one render, publish a new language and catalog. All lookups use the original pair. The next render uses the new pair. Check a remote miss, failed refresh, and typed error for a missing service. |
| Observe four hosts | Verify the same named control, label and action across two languages. Check language changes, accessible labels, and one right-to-left locale. |

1. Choose source phrases or stable keys as the usual authoring form. Choose the editable catalog format and translation ownership.
2. Decide which Rust targets enter the package catalog and how generated views declare their keys.
3. Decide precedence among app preference, device preference, and server policy. Specify how remote actions learn the chosen language.
4. Choose whether remote catalogs or live translation belong in the first proof. Define review and invalidation policy before release.

**Suggested first proof.** Extract one named shared button and one plural message from a consumer package.
Preserve an imported French translation and verify both languages on the four hosts with the bundled catalog.
The scanner, resolver, runtime integration, and remote sources remain proposals for owner discussion.
