---
status: draft
review: pending-owner-discussion
---

# Translation catalogs and render-time language

[Return to the GPUI Kit study](gpui-kit.md).

The owner wants a Rust call such as `foundation_i18n::text!(ctx, "Next image")` and a catalog that outside translation tools can update.
Can the same call produce the correct text on web, Android, iOS, and desktop without delaying a render?
Can Ewe translate author text in `html!` by default and keep user data and element names intact?

The latest discussion proposes a processor in the render context. It resolves text immediately before the renderer sends an instruction.
The owner-approved rule applies to all translation designs. The remaining design is a proposal. The cited code describes observed behavior.

- [Approved translation unit](#approved-translation-unit)
- [Existing code](#existing-code)
- [Lessons from fbtee](#lessons-from-fbtee)
- [Extraction and translation files](#extraction-and-translation-files)
- [Default translation for template text](#default-translation-for-template-text)
- [Render-time language](#render-time-language)
- [Catalog sources and caches](#catalog-sources-and-caches)
- [One phrase on four hosts](#one-phrase-on-four-hosts)
- [Checks and open decisions](#checks-and-open-decisions)

## Approved translation unit

The owner confirms this architecture rule.

> A translation unit represents a complete semantic message, regardless of how many text nodes or dynamic expressions compose it.

Extract `Photo {current} of {total}` once. Pass the named values `current` and `total` with the same key at runtime.
With values 2 and 5, the source displays `Photo 2 of 5`.
The Japanese pattern `{total}枚中{current}枚目` displays `5枚中2枚目`.
The renderer fills both arguments after it selects the complete pattern.

A message can span markup. For example, use `Photo <count>{current}</count> of <limit>{total}</limit>`.
The names `count` and `limit` identify the inline elements. Keep their attributes and behavior when translation moves them.
Use separate messages for separate controls. For example, the Previous button and the Next button each have a complete label.

The shared scanner and runtime code derive one key from the same message definition.
If a boundary or inline name is ambiguous, report the source location and require an explicit message boundary or name.
Never look up incomplete phrases, separate nodes, or dynamic values from within the message.
The marker syntax and diagnostic implementation remain open.

| Check | Required result |
| --- | --- |
| Extract a mixed counter | Emit one pattern and key for the whole counter, even when several nodes and expressions form it. Use that key for one runtime lookup. |
| Reorder the arguments | Render `Photo 2 of 5` and `5枚中2枚目` from the same named values and message key. |
| Reorder named inline elements | Move `count` and `limit` with their values. Preserve their attributes and behavior. |
| Check control boundaries | Extract separate keys for Previous and Next. Keep their targets and actions stable. |
| Check ambiguity | Report a source location for an unclear message boundary or inline name. Do not emit fragment keys or perform fragment lookups. |

## Existing code

Source read on 2026-12-12. The study index records both source revisions.

- A search of tracked Ewe backend and example sources finds no `foundation_i18n` crate or `i18n.locales` catalog. The Greeting example writes visible text and accessibility labels in the shared view. [Greeting view](../../../backends/foundation_ui_native/tests/acceptance/greeting/app/application.rs#L66-L95).
- `foundation_context::Ctx` stores values by Rust type. It accepts `Send + Sync` entries and returns a shared reference. `fork` copies the entry map and shares its values. [Entry lookup](../../../backends/foundation_context/src/lib.rs#L436-L489) · [Fork behavior](../../../backends/foundation_context/src/lib.rs#L687-L712).
- The action context exposes the supplied `Ctx` through `inner()`. `NativeCore::builder` accepts a host context. The shared render action already selects web, mobile, or desktop. [Action context](../../../backends/foundation_ui_runtime/src/action/context.rs#L48-L73) · [Inner context](../../../backends/foundation_ui_runtime/src/action/context.rs#L142-L149) · [Native builder](../../../backends/foundation_ui_native/src/core.rs#L138-L154) · [Platform dispatch](../../../backends/foundation_ui_runtime/src/view/platform.rs#L88-L100).
- Kit Component uses `rust-i18n` with English fallback and a locale setter. Story extends the Component catalog with namespaced entries. Its test checks both the French and English names for January. [Component locale functions](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/component/src/lib.rs#L128-L164) · [Story layering](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/lib.rs#L198-L204) · [Story check](https://github.com/longbridge/gpui-kit/blob/e4017e99e9bf629be9122f70dd29906b9c702b71/crates/story/src/lib.rs#L1265-L1276).

Kit shows that a library and application can layer different catalogs. Ewe can apply that idea with a language context for each screen or request.

Repeat the Ewe source search from the assigned worktree.

```sh
git grep -n -E 'foundation_i18n|rust.i18n|fluent[_-]bundle|i18n\.locales' HEAD -- Cargo.toml backends examples
rg -n 'pub fn (get|store|fork)\b' backends/foundation_context/src/lib.rs
rg -n 'pub fn inner|pub fn for_render_on_platform' backends/foundation_ui_runtime/src/action/context.rs
rg -n 'pub fn builder|fn host_context' backends/foundation_ui_native/src/core.rs
```

At the inspected Ewe revision, expect no matches from the first command and matches from the other commands.

## Lessons from fbtee

Source inspected on 2026-12-13. The local fbtee checkout is at commit `4c37fb4b43fda59c81f832eacdb1e66940e79e6e`.
The Ewe trace uses follow-up commit `83f2bdf74b4ffe9c727e385e4a1a4e53ed4d5b14`.

| Observed in fbtee | Proposed use in Ewe |
| --- | --- |
| The Rust compiler uses Oxc to parse JavaScript or TypeScript and resolve source bindings. `collect_program` and `transform_program` both use `BindingCollector` and `FbteeTransform`. [Entry points][fbtee-entry] · [Shared visitor][fbtee-visitor] | Share the template grammar, message model, and key function between extraction and macro expansion. |
| The visitor recognizes `fbt` and `fbs` calls and marked JSX elements. The entry points do not extract every ordinary JSX string. [Call recognition][fbtee-calls] · [JSX recognition][fbtee-jsx] | Ewe's default translation of human-visible template text is a proposed extension. The syntax parser can distinguish text positions from identifiers. |
| `runtime_call` validates the same phrase in both modes. Collect mode records it unless marked `doNotExtract`. Transform mode emits a runtime call with a source table, named arguments, and a hash key. [Collect and emit][fbtee-split] · [Runtime call generation][fbtee-runtime-call] | Record the same source pattern and identity that the renderer will resolve. Define Ewe's raw opt-out separately because fbtee's flag only affects collection. |
| The collector orders messages by source span. It records source locations, phrase and leaf hashes, and nested phrase links. Batch collection merges file results in input order. [Phrase records][fbtee-records] · [Batch collection][fbtee-batch] | Sort package-relative input paths. Keep locations for diagnosis and reviews. Do not put line numbers in runtime keys. |
| The renderer looks up a whole pattern by hash, chooses a variation, and fills its named arguments. Rich results can contain nested content. [Runtime selection][fbtee-runtime] · [Rich results][fbtee-rich] | Keep a whole sentence together. Model approved rich controls as typed placeholders. Keep their target names and actions unchanged. |
| A bound runtime keeps its own catalog and locale. React subscribers receive revisions when a catalog merges. fbtee also offers a singleton and a request scope. [Bound runtime][fbtee-bound] · [Provider][fbtee-provider] · [Request scope][fbtee-scope] | Bind an immutable locale and catalog snapshot in each Ewe context. Use Ewe's explicit dependency injection for both native and web hosts. |

The CLI preparation code keeps existing entries for matching hashes, marks new entries, and can sort by hash.
It removes some entries for absent hashes. Ewe's proposed obsolete status keeps removed entries for review.
fbtee's strict translation check rejects incomplete source entries. Its runtime still supports per-message language fallback.
[Catalog preparation][fbtee-prepare] · [Strict workflow test][fbtee-cli-test] · [Per-message fallback][fbtee-fallback]

The compiler tests cover scoped bindings, nested labels, named parameters, and plural selection.
One test checks that batch output matches collection from individual files. It checks that the generated code carries the collected keys.
The runtime tests cover simultaneous request locales and catalog changes in one mounted provider.
These are tests read in source. This study records no result from running those suites.
[Collector and transform tests][fbtee-compiler-tests] · [Scoped requests][fbtee-runtime-tests] · [Provider tests][fbtee-provider-tests]

Repeat the source trace from any directory. These commands do not build or edit the fbtee checkout.

```sh
fbtee=/Volumes/MacSSD/GitSources/src.Rust/src.i18n/fbtee
revision=4c37fb4b43fda59c81f832eacdb1e66940e79e6e
git -C "$fbtee" rev-parse HEAD
git -C "$fbtee" grep -n -E 'collect_program|transform_program|fn runtime_call' "$revision" -- packages/fbtee-compiler/src
git -C "$fbtee" grep -n -E 'collectBatchSync|\.hash_key|useSyncExternalStore|AsyncLocalStorage' "$revision" -- packages/fbtee-compiler/test/e2e.mjs packages/fbtee/src
```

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
- Parse a Rust abstract syntax tree (AST), a tree of syntax nodes. Visit supported macro calls and parse each `html!` template with Ewe's grammar.
- Inspect Rust expressions in slots, conditions, attribute values, and nested template calls. A Rust visitor treats ordinary macro input as opaque.
- Reuse one message classifier and normalizer for extraction and code generation. Keep one validation and key function for explicit and automatic messages.
- Collect both branches of a conditional template. Extract static messages inside known list renderers once. Keep runtime values out of the catalog.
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

## Default translation for template text

### What Ewe does today

| Path | Source and output |
| --- | --- |
| Parse | The template parser stores element tags, literal text runs, and braced Rust slots separately. It flushes each text run before a slot or child element. It classifies static, dynamic, and action attributes separately. [Text parsing][ewe-parser] · [Attribute parsing][ewe-attrs] |
| Pure construction | `html!(<...>)` and `html_view!(state = ..., <...>)` need no context. Code generation makes `Html::text` or inserts `IntoHtml` values. The public tree stores plain `Cow<'static, str>` text and attribute strings. [Entry forms][ewe-entry] · [Pure generation][ewe-pure] · [Tree and slot values][ewe-html] |
| Frame rendering | `html!(ctx, receiver, ...)` can call `view::render`. `full_view`, `render`, and placements with a tree use `frame_tree`. It has the action context and passes the tree to the lowerer. The lowerer emits text and property instructions. [Macro dispatch][ewe-entry] · [Frame tree and callers][ewe-frame] · [Lowerer][ewe-lower] |
| Targeted updates | `html_add!`, `html_add_before!`, `html_add_after!`, and `html_swap!` make a pure tree and pass the supplied context to `view::place`. Remove emits no new text. [Targeted macro][ewe-targeted] · [Placement receiver][ewe-place] |
| Legacy reactive browser | Code generation binds the passed reactive context and receiver. Literal text and attributes queue operations directly. Slots evaluate in an effect, convert with `IntoHtml`, and read raw `Html.text` for `SetText`. This path bypasses `frame_tree`. [Reactive context][ewe-reactive-ctx] · [Attribute queue][ewe-reactive-attr] · [Text queue][ewe-reactive-text] |
| Browser document | The response writer keeps a session `Ctx`. Its markup path calls `html::write` with a token table today. It bypasses frame lowering. The frame path instead creates an action context with the session context and platform. [Markup writer][ewe-http] · [Frame response][ewe-http-frame] |

The action context exposes its typed `Ctx` through `inner()`.
The dispatcher clones the supplied context and adds the current platform and component target.
The native builder takes a host context, and `RenderPlatform` passes the action context to each host method.
A plain constructor has no such value.
The legacy path uses `foundation_signals::Context` for effects and slots. It is different from the action context.
Provide a locale adapter at the legacy mount boundary. An effect must observe the locale revision before it queues a new value.
[Legacy signal runtime][ewe-signal-runtime] · [Legacy slots][ewe-signal-slots]
[Action context][ewe-context] · [Dispatch context][ewe-dispatch] · [Native builder][ewe-native] · [Platform dispatch][ewe-platform]

### Proposed processor at the output boundary

Keep author text and its optional message descriptor together until the final text writer.
A descriptor identifies the package, key, source pattern, and any named arguments.
The macro attaches it to human-visible author literals. Pure construction keeps it without reading any locale.
User-provided values and translated strings have no descriptor and pass through unchanged.

At frame lowering, obtain the processor from `ctx.inner()` once and hold its snapshot for the render.
Resolve each marked text or label immediately before the lowerer emits `SetText` or its property update.
Resolve a complete phrase before `text_content` joins its children. After the join, the original phrase and value boundaries are gone.
The processor returns the match or the original source pattern with its named arguments applied.
Leave descriptors on the original tree so the next render can choose a different language.
A source-only processor can be installed for an opted-in host that has no translations.
A missing required service is a typed setup error. It never triggers a process-wide locale lookup.

An element's text can contain private values. Text nodes and strings alone cannot identify which bytes came from the author.
Do not look up arbitrary strings by their value. An uploaded file named `File` must not become `Fichier`.
Keep the original value or its typed representation as a parameter. Format it on this host and escape it for the output format.
Do not include user names, file names, paths, or input values in export, diagnostics, background translation, or cache keys.

The tree needs a representation change. A typed value or a sidecar on the tree can keep a descriptor with each affected node and attribute.
Both approaches must preserve metadata through children, borrowed clones, fragments, and targeted placements. This is an open API choice.
Adding a public field or changing the existing string type affects direct `Html` construction. Check those callers before selecting a representation.
Raw `Html::text`, `IntoHtml` strings, and `value` bindings retain their current behavior. Use explicit messages for author text built through those APIs.

Pass the same processor to the context-free `mount` boundary when it lowers a localized tree.
Pass it from the HTTP session into document serialization before text escaping.
Handle the first browser index capture because `full_view` can return before `frame_tree`. Keep its descriptors until the selected writer runs.
Add matching resolution to the legacy reactive mount and effects when they queue text or label changes.
Wrapping tokens only in the pure generator misses these direct queue paths and does not classify arbitrary slot values.

| Final operation | Eligible input |
| --- | --- |
| `SetText` and `WebText` | Marked author phrases resolved before the lowerer flattens or emits them. |
| `SetProp` | Marked text properties such as `A11Y_LABEL` and `PLACEHOLDER`. |
| `WebSetAttribute` | Marked human-readable `title`, `aria-label`, `alt`, and applicable placeholder text. |

Exclude `VALUE`, `SOURCE`, `ID`, and `UTILITY_CLASSES`. Keep input values, file names, scripts, and style contents literal.
For example, the legacy theme function writes style text through `set_text`.
Direct `render_op` and `prepare_messages` receive operations with strings and no author provenance. Keep those paths unchanged.
The encoded frame carries resolved text. The client does not translate it a second time.
[Wire operations][ewe-wire] · [Properties and text join][ewe-lower-join] · [Theme writer][ewe-theme] · [Direct operations][ewe-raw-ops] · [Frame preparation][ewe-prepare-ops]
[Context-free mount and index capture][ewe-frame] · [Legacy operations][ewe-reactive-text]

```mermaid
flowchart LR
    A[Author literals and explicit messages] --> B[Shared template parser]
    B --> C[Catalog extraction]
    B --> D[View tree with message descriptors]
    D --> E[Frame lowerer or document writer]
    B --> F[Legacy reactive operation]
    G[Locale and catalog in the context] --> E
    G --> F
    E --> H[Resolved text]
    F --> H
```

The shared parser feeds extraction and keeps message identity until the host writes text.

### Author text, labels, and private data

| Template input | Proposed treatment |
| --- | --- |
| Authored body text and static button, menu, and dialog copy | Extract by default. Resolve it before output. Preserve whitespace where it is part of the message. |
| Human-readable attributes | Use a named vocabulary by element and property. Include applicable `aria-label`, `alt`, `title`, and `placeholder`. Include the shared accessibility label property. |
| Identifiers and machine values | Preserve `id`, class, action names, paths, data attributes, state identifiers, and named targets. Preserve input value, link destination, and machine selectors. |
| Plain Rust slot or dynamic property | Preserve computed data by default. Extract recognized explicit message calls inside the expression. Classify a literal in a known presentation slot as author text. |
| Intentional literal | Use a proposed explicit raw marker for brand names, source examples, and compatibility text. Check the declared marked scope and expose it in diagnostics. |

Keep a label's user-facing text separate from references such as `aria-labelledby`. The reference remains stable while its referenced label changes.
Resolve explicit `foundation_i18n::text!(ctx, ...)` to plain display text. If that result enters a template slot, the writer cannot translate it again.
For a pure template without a context, use the implicit descriptor or an explicit deferred message form when it needs named arguments.

### Gallery example

The proposed change keeps the markup authoring form and existing names.

```rust
html! {
    <button id="gallery-file" aria-label="File">File</button>
}
```

Today the tree holds both `File` strings and writes them unchanged.
With the proposed processor, use `Fichier` for both when French is available. Keep `gallery-file` as the action target.
Without a matching catalog entry, write `File` in both places.

Greeting shows the same distinction. Extract the `Name` accessibility label and the authored `Submit` button text.
The `{greeting}` slot is a computed value. If the greeting needs translation, format one explicit template with a named argument before passing the result.
Keep the field name `name-input` stable in both languages. [Greeting author text and slot][ewe-greeting]

For a mixed sentence, use a full pattern such as “{name} is ready”. Give translators the named `name` slot and its meaning.
Do not export “is ready” as a separate suffix. Keep the actual file name local and render it as text.
Use a typed count for plural patterns such as “1 image” and “3 images”. Distinguish unrelated uses of “File” by a key or translator description.
The [approved translation unit](#approved-translation-unit) applies when inline elements form part of the sentence.

### Keep styles separate from messages

**Observed.** `ColorToken` and `FontToken` already carry numeric token identifiers in `PropValue`.
The property vocabulary assigns them to color, background, and font. Keep those identifiers and their native mappings.
A browser stylesheet is a different input. Cascading Style Sheets (CSS) describe presentation rules.
Theme injection creates a style element, registers it, sends its CSS through `SetText`, and appends it to the head.
The existing theme test checks that operation and its CSS contents.
[Token types][ewe-token-types] · [Property mapping][ewe-token-mapping] · [Theme injection test][ewe-theme-test]

The scoped style generator creates a style child with plain `Html::text` in the pure form.
The legacy reactive generator sends that CSS through the same text setter as the theme.
Frame lowering can put a style child in `WebText`. The document writer already writes script and style contents as raw text.
`WebStyle` sets one property on a node. It does not carry a complete stylesheet.
[Pure scoped style][ewe-scoped-pure] · [Reactive scoped style][ewe-scoped-reactive] · [Plain web text][ewe-lower] · [Markup escaping][ewe-markup] · [Single CSS property][ewe-web-style]

**Decision from the owner discussion.** Start with a pre-wire `StyleSheetText` type.
The owner agrees to keep style content separate before the writer builds an operation.
The wider translation design remains a proposal. The following table shows the intended boundary.

| Input | Example | Result at the writer |
| --- | --- | --- |
| Author message with a descriptor | Button label `Submit` | Resolve once from the injected locale snapshot, before a join or wire encoding. |
| Literal presentation data | User enters `Submit` in a field | Preserve the user value. Escape it at the correct text or attribute boundary. |
| `StyleSheetText`, a typed stylesheet value | A theme or scoped rule with `content: "Submit"` | Send CSS bytes unchanged. Use the existing browser style sink. |

1. Mark stylesheet contents during template parsing and scoped style generation. Let theme injection construct the same type.
2. Propagate the type through pure trees, fragments, targeted updates, and any clones used by the document writer.
3. At frame lowering and in direct browser queues, only resolve author messages. Send typed CSS to the existing style node.
4. Preserve raw CSS in HTML output. Escape user values and resolved labels through the existing markup writer.
5. Keep author-visible text in markup. A literal string in a CSS rule stays CSS even when the same words appear on a button.

Prefer the pre-wire type first. It separates input roles before any flattening.
It can emit the same current `SetText` update or `WebText` child for the existing style node.
Old readers then receive the same operation numbers and bytes. Native hosts keep using the existing token and text operations.
The shared columnar writer still packs `SetText` text and property data without translating either.
Web-only operations stay outside the shared columnar representation.
[Existing constructors][ewe-wire-constructors] · [Columnar schema][ewe-columnar] · [Columnar writer][ewe-columnar-writer]

A new wire type is useful only if a reader needs distinct stylesheet behavior.
If that need appears, add a web-only operation without changing existing union numbers or fields.
Gate it on a negotiated capability or vocabulary version. Downgrade older browser readers to the current style-node sequence before encoding.
Send only one sequence to each reader. The native filter still removes web-only operations from native mounts.
Regenerate the Rust, TypeScript, Swift, and Kotlin bindings and rebuild browser artifacts with the repository command.
Add compatibility fixtures for old and new readers. A web-only stylesheet operation needs no shared columnar opcode.
If any shared opcode changes, update the writer, decoder, and shared reader tests together.
[Wire compatibility gate][ewe-wire-gate] · [Binding generation][ewe-wire-generate]

### Focused checks for stylesheet separation

Use the same case-sensitive word `Submit` in theme CSS, scoped CSS, a button, its accessibility label, and a user value.
Change the locale to French. The button and accessibility label read `Envoyer`.
Both stylesheets and the user value still contain the original word.
Include an explicit message with the same translated result and count one lookup for that message.
The resolved string must not enter the lookup again during frame, markup, or reactive output.

| Boundary | Existing test location and proposed observation |
| --- | --- |
| Compiler and lowerer | Extend the macro tests and [view lowering tests][ewe-test-lower]. Check that style and user data stay literal while author labels carry a descriptor. Check full view and named swap before and after the locale changes. |
| Theme and direct web operations | Extend [theme injection][ewe-theme-test] and [browser frame tests][ewe-test-web]. Compare style bytes and the order of style operations. A locale change updates text and leaves the stylesheet unchanged. |
| Browser document | Extend [HTML response tests][ewe-test-html]. Read the style bytes and label through the real markup writer. Use a user value with quotes and angle brackets to check escaping. |
| Wire | Extend [columnar writer tests][ewe-test-columnar]. Decode row and column forms. Check resolved labels, literal values, and unchanged font and color identifiers. For a schema change, run old-reader fixtures and the generator check. |
| Desktop, iOS, and Android | Extend the [shared Greeting acceptance harness][ewe-test-hosts]. Keep a field focused during the locale change. Assert visible button text, accessibility label, stable name, and unchanged user value. Reuse the [iOS][ewe-test-ios] and [Android][ewe-test-android] wire conformance suites for any shared wire change. |

These are proposed tests. This study does not change the runtime or the wire schema.

## Render-time language

A locale is a language tag that can also identify a script or region. Use standard language tags such as `fr-CA`.
The proposed `CurrentLanguage` trait supplies the current locale and generation to the host.
The host reads the provider once at render entry and binds the locale and matching catalog snapshot as one immutable value.
Bind that value as a typed entry in a render-scoped `Ctx`. A server can fork the service context and supply the entry per request.
Explicit text calls can pass the render context or `ctx.inner()` from an action context.
Implicit template messages resolve at the final writer. The entry supplies both paths with the same snapshot.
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
| Extract a two-package fixture | Compare scanner output with macro-generated message identifiers. Cover explicit calls, template bodies, labels, branches, nested slots, and raw scopes. Ignore comments and identifiers. |
| Compare translation boundaries | Capture frame output, a named swap, a browser document, and legacy reactive operations. Verify only marked text changes and explicit translations do not run twice. |
| Preserve private data | Render an uploaded file named `File` while French is active. The menu shows `Fichier`. The filename stays `File` and never enters the exported catalog. |
| Verify complete patterns | Reorder two named arguments in a translated sentence. Exercise context-specific keys, apostrophes, a plural with more than two forms, and escaped user input. |
| Repeat and change the build | Repeated builds produce equal files. Source edits, additions, deletions, and translation edits update the expected artifact. The source tree stays clean. |
| Round-trip a catalog | Add source keys and import translations without losing untouched data. Reject wrong source hashes and placeholder changes. Preserve completed locales. |
| Exercise the resolver offline | Check fallback, plurals, and placeholders offline. During one render, publish a new language and catalog. All lookups use the original pair. The next render uses the new pair. Check a remote miss, failed refresh, and typed error for a missing service. |
| Observe four hosts | Verify the same named control, label and action across two languages. Check language changes, accessible labels, and one right-to-left locale. |

1. Choose source phrases or stable keys as the usual authoring form. Choose the editable catalog format and translation ownership.
2. Decide which Rust targets enter the package catalog and how generated views declare their keys.
3. Decide precedence among app preference, device preference, and server policy. Specify how remote actions learn the chosen language.
4. Choose the descriptor representation and precise opt-out syntax. Confirm where legacy effects subscribe to the locale revision.
5. Choose whether remote catalogs or live translation belong in the first proof. Define review and invalidation policy before release.

**Suggested first proof.** Extract the Gallery File label and one plural message from a consumer package.
Preserve an imported French translation. Verify the full view, one named swap, and the unchanged file name on local and server paths.
Extend the check to the four hosts after the output paths agree.
The scanner, resolver, runtime integration, and remote sources remain proposals for owner discussion.

[fbtee-entry]: https://github.com/nkzw-tech/fbtee/blob/4c37fb4b43fda59c81f832eacdb1e66940e79e6e/packages/fbtee-compiler/src/lib.rs#L85-L132
[fbtee-visitor]: https://github.com/nkzw-tech/fbtee/blob/4c37fb4b43fda59c81f832eacdb1e66940e79e6e/packages/fbtee-compiler/src/transform.rs#L55-L114
[fbtee-calls]: https://github.com/nkzw-tech/fbtee/blob/4c37fb4b43fda59c81f832eacdb1e66940e79e6e/packages/fbtee-compiler/src/transform.rs#L825-L849
[fbtee-jsx]: https://github.com/nkzw-tech/fbtee/blob/4c37fb4b43fda59c81f832eacdb1e66940e79e6e/packages/fbtee-compiler/src/transform.rs#L1386-L1429
[fbtee-split]: https://github.com/nkzw-tech/fbtee/blob/4c37fb4b43fda59c81f832eacdb1e66940e79e6e/packages/fbtee-compiler/src/transform.rs#L2105-L2142
[fbtee-runtime-call]: https://github.com/nkzw-tech/fbtee/blob/4c37fb4b43fda59c81f832eacdb1e66940e79e6e/packages/fbtee-compiler/src/transform.rs#L3759-L3808
[fbtee-records]: https://github.com/nkzw-tech/fbtee/blob/4c37fb4b43fda59c81f832eacdb1e66940e79e6e/packages/fbtee-compiler/src/transform.rs#L3115-L3256
[fbtee-batch]: https://github.com/nkzw-tech/fbtee/blob/4c37fb4b43fda59c81f832eacdb1e66940e79e6e/packages/fbtee-compiler/src/lib.rs#L250-L310
[fbtee-runtime]: https://github.com/nkzw-tech/fbtee/blob/4c37fb4b43fda59c81f832eacdb1e66940e79e6e/packages/fbtee/src/fbt.tsx#L91-L164
[fbtee-rich]: https://github.com/nkzw-tech/fbtee/blob/4c37fb4b43fda59c81f832eacdb1e66940e79e6e/packages/fbtee/src/getFbtResult.tsx#L5-L14
[fbtee-bound]: https://github.com/nkzw-tech/fbtee/blob/4c37fb4b43fda59c81f832eacdb1e66940e79e6e/packages/fbtee/src/createFbteeRuntime.tsx#L50-L88
[fbtee-provider]: https://github.com/nkzw-tech/fbtee/blob/4c37fb4b43fda59c81f832eacdb1e66940e79e6e/packages/fbtee/src/LocaleProvider.tsx#L6-L24
[fbtee-scope]: https://github.com/nkzw-tech/fbtee/blob/4c37fb4b43fda59c81f832eacdb1e66940e79e6e/packages/fbtee/src/index-server.tsx#L1-L31
[fbtee-prepare]: https://github.com/nkzw-tech/fbtee/blob/4c37fb4b43fda59c81f832eacdb1e66940e79e6e/packages/fbtee-compiler/src/cli.rs#L121-L189
[fbtee-cli-test]: https://github.com/nkzw-tech/fbtee/blob/4c37fb4b43fda59c81f832eacdb1e66940e79e6e/packages/fbtee-compiler/test/cli-workflow.mjs#L102-L148
[fbtee-fallback]: https://github.com/nkzw-tech/fbtee/blob/4c37fb4b43fda59c81f832eacdb1e66940e79e6e/packages/fbtee/src/FbtTranslations.tsx#L65-L118
[fbtee-compiler-tests]: https://github.com/nkzw-tech/fbtee/blob/4c37fb4b43fda59c81f832eacdb1e66940e79e6e/packages/fbtee-compiler/test/e2e.mjs#L60-L158
[fbtee-runtime-tests]: https://github.com/nkzw-tech/fbtee/blob/4c37fb4b43fda59c81f832eacdb1e66940e79e6e/packages/fbtee/test/scoped-runtime.mjs#L262-L311
[fbtee-provider-tests]: https://github.com/nkzw-tech/fbtee/blob/4c37fb4b43fda59c81f832eacdb1e66940e79e6e/packages/fbtee/src/__tests__/LocaleProvider-test.tsx#L121-L155
[ewe-parser]: https://github.com/ewe-studios/ewe_platform/blob/83f2bdf74b4ffe9c727e385e4a1a4e53ed4d5b14/backends/foundation_macros/src/html_macro/parser.rs#L245-L325
[ewe-attrs]: https://github.com/ewe-studios/ewe_platform/blob/83f2bdf74b4ffe9c727e385e4a1a4e53ed4d5b14/backends/foundation_macros/src/html_macro/parser.rs#L759-L859
[ewe-entry]: https://github.com/ewe-studios/ewe_platform/blob/83f2bdf74b4ffe9c727e385e4a1a4e53ed4d5b14/backends/foundation_macros/src/html_macro/mod.rs#L111-L155
[ewe-pure]: https://github.com/ewe-studios/ewe_platform/blob/83f2bdf74b4ffe9c727e385e4a1a4e53ed4d5b14/backends/foundation_macros/src/html_macro/codegen.rs#L667-L742
[ewe-html]: https://github.com/ewe-studios/ewe_platform/blob/83f2bdf74b4ffe9c727e385e4a1a4e53ed4d5b14/backends/foundation_ui_traits/src/html.rs#L389-L508
[ewe-frame]: https://github.com/ewe-studios/ewe_platform/blob/83f2bdf74b4ffe9c727e385e4a1a4e53ed4d5b14/backends/foundation_ui_runtime/src/view/render.rs#L160-L276
[ewe-lower]: https://github.com/ewe-studios/ewe_platform/blob/83f2bdf74b4ffe9c727e385e4a1a4e53ed4d5b14/backends/foundation_ui_runtime/src/view/lower.rs#L226-L391
[ewe-targeted]: https://github.com/ewe-studios/ewe_platform/blob/83f2bdf74b4ffe9c727e385e4a1a4e53ed4d5b14/backends/foundation_macros/src/html_macro/mod.rs#L185-L246
[ewe-place]: https://github.com/ewe-studios/ewe_platform/blob/83f2bdf74b4ffe9c727e385e4a1a4e53ed4d5b14/backends/foundation_ui_runtime/src/view/render.rs#L283-L330
[ewe-reactive-ctx]: https://github.com/ewe-studios/ewe_platform/blob/83f2bdf74b4ffe9c727e385e4a1a4e53ed4d5b14/backends/foundation_macros/src/html_macro/codegen.rs#L526-L539
[ewe-reactive-attr]: https://github.com/ewe-studios/ewe_platform/blob/83f2bdf74b4ffe9c727e385e4a1a4e53ed4d5b14/backends/foundation_macros/src/html_macro/codegen.rs#L843-L894
[ewe-reactive-text]: https://github.com/ewe-studios/ewe_platform/blob/83f2bdf74b4ffe9c727e385e4a1a4e53ed4d5b14/backends/foundation_macros/src/html_macro/codegen.rs#L924-L954
[ewe-http]: https://github.com/ewe-studios/ewe_platform/blob/83f2bdf74b4ffe9c727e385e4a1a4e53ed4d5b14/backends/foundation_ui_http/src/response.rs#L328-L347
[ewe-http-frame]: https://github.com/ewe-studios/ewe_platform/blob/83f2bdf74b4ffe9c727e385e4a1a4e53ed4d5b14/backends/foundation_ui_http/src/response.rs#L274-L303
[ewe-context]: https://github.com/ewe-studios/ewe_platform/blob/83f2bdf74b4ffe9c727e385e4a1a4e53ed4d5b14/backends/foundation_ui_runtime/src/action/context.rs#L48-L149
[ewe-dispatch]: https://github.com/ewe-studios/ewe_platform/blob/83f2bdf74b4ffe9c727e385e4a1a4e53ed4d5b14/backends/foundation_ui_runtime/src/dispatch/dispatcher.rs#L91-L108
[ewe-native]: https://github.com/ewe-studios/ewe_platform/blob/83f2bdf74b4ffe9c727e385e4a1a4e53ed4d5b14/backends/foundation_ui_native/src/core.rs#L138-L154
[ewe-platform]: https://github.com/ewe-studios/ewe_platform/blob/83f2bdf74b4ffe9c727e385e4a1a4e53ed4d5b14/backends/foundation_ui_runtime/src/view/platform.rs#L88-L101
[ewe-signal-runtime]: https://github.com/ewe-studios/ewe_platform/blob/83f2bdf74b4ffe9c727e385e4a1a4e53ed4d5b14/backends/foundation_wasm_ui/src/runtime.rs#L20-L30
[ewe-signal-slots]: https://github.com/ewe-studios/ewe_platform/blob/83f2bdf74b4ffe9c727e385e4a1a4e53ed4d5b14/backends/foundation_wasm_ui/src/slots.rs#L16-L25
[ewe-wire]: https://github.com/ewe-studios/ewe_platform/blob/83f2bdf74b4ffe9c727e385e4a1a4e53ed4d5b14/backends/foundation_ui_wire/schema/ops.fbs#L5-L42
[ewe-lower-join]: https://github.com/ewe-studios/ewe_platform/blob/83f2bdf74b4ffe9c727e385e4a1a4e53ed4d5b14/backends/foundation_ui_runtime/src/view/lower.rs#L451-L472
[ewe-theme]: https://github.com/ewe-studios/ewe_platform/blob/83f2bdf74b4ffe9c727e385e4a1a4e53ed4d5b14/backends/foundation_wasm_ui/src/theme.rs#L38-L48
[ewe-raw-ops]: https://github.com/ewe-studios/ewe_platform/blob/83f2bdf74b4ffe9c727e385e4a1a4e53ed4d5b14/backends/foundation_ui_runtime/src/action/context.rs#L285-L298
[ewe-greeting]: https://github.com/ewe-studios/ewe_platform/blob/83f2bdf74b4ffe9c727e385e4a1a4e53ed4d5b14/backends/foundation_ui_native/tests/acceptance/greeting/app/application.rs#L45-L90
[ewe-prepare-ops]: https://github.com/ewe-studios/ewe_platform/blob/83f2bdf74b4ffe9c727e385e4a1a4e53ed4d5b14/backends/foundation_ui_runtime/src/action/context.rs#L387-L418
[ewe-token-types]: https://github.com/ewe-studios/ewe_platform/blob/83f2bdf74b4ffe9c727e385e4a1a4e53ed4d5b14/backends/foundation_ui_wire/schema/common.fbs#L37-L46
[ewe-token-mapping]: https://github.com/ewe-studios/ewe_platform/blob/83f2bdf74b4ffe9c727e385e4a1a4e53ed4d5b14/backends/foundation_ui_wire/src/vocab/props.rs#L58-L67
[ewe-theme-test]: https://github.com/ewe-studios/ewe_platform/blob/83f2bdf74b4ffe9c727e385e4a1a4e53ed4d5b14/backends/foundation_wasm_ui/tests/theme_tests.rs#L183-L210
[ewe-scoped-pure]: https://github.com/ewe-studios/ewe_platform/blob/83f2bdf74b4ffe9c727e385e4a1a4e53ed4d5b14/backends/foundation_macros/src/html_macro/codegen.rs#L410-L429
[ewe-scoped-reactive]: https://github.com/ewe-studios/ewe_platform/blob/83f2bdf74b4ffe9c727e385e4a1a4e53ed4d5b14/backends/foundation_macros/src/html_macro/codegen.rs#L512-L523
[ewe-markup]: https://github.com/ewe-studios/ewe_platform/blob/83f2bdf74b4ffe9c727e385e4a1a4e53ed4d5b14/backends/foundation_ui_traits/src/markup.rs#L57-L93
[ewe-web-style]: https://github.com/ewe-studios/ewe_platform/blob/83f2bdf74b4ffe9c727e385e4a1a4e53ed4d5b14/backends/foundation_wasm_jsruntime/runtimes/foundation-ui-frames.js#L957-L965
[ewe-wire-constructors]: https://github.com/ewe-studios/ewe_platform/blob/83f2bdf74b4ffe9c727e385e4a1a4e53ed4d5b14/backends/foundation_ui_wire/src/ops.rs#L30-L75
[ewe-columnar]: https://github.com/ewe-studios/ewe_platform/blob/83f2bdf74b4ffe9c727e385e4a1a4e53ed4d5b14/backends/foundation_ui_wire/schema/ops.fbs#L76-L104
[ewe-columnar-writer]: https://github.com/ewe-studios/ewe_platform/blob/83f2bdf74b4ffe9c727e385e4a1a4e53ed4d5b14/backends/foundation_ui_wire/src/writer/columnar/encode.rs#L50-L133
[ewe-wire-gate]: https://github.com/ewe-studios/ewe_platform/blob/83f2bdf74b4ffe9c727e385e4a1a4e53ed4d5b14/backends/foundation_ui_wire/src/writer/gate.rs#L166-L232
[ewe-wire-generate]: https://github.com/ewe-studios/ewe_platform/blob/83f2bdf74b4ffe9c727e385e4a1a4e53ed4d5b14/backends/foundation_ui_wire/README.md#L293-L307
[ewe-test-lower]: https://github.com/ewe-studios/ewe_platform/blob/83f2bdf74b4ffe9c727e385e4a1a4e53ed4d5b14/backends/foundation_ui_runtime/tests/view_lower_tests.rs#L1-L30
[ewe-test-web]: https://github.com/ewe-studios/ewe_platform/blob/83f2bdf74b4ffe9c727e385e4a1a4e53ed4d5b14/backends/foundation_wasm_ui/integration/test/frames-apply.test.js#L1-L31
[ewe-test-html]: https://github.com/ewe-studios/ewe_platform/blob/83f2bdf74b4ffe9c727e385e4a1a4e53ed4d5b14/backends/foundation_ui_http/tests/html.rs#L1-L28
[ewe-test-columnar]: https://github.com/ewe-studios/ewe_platform/blob/83f2bdf74b4ffe9c727e385e4a1a4e53ed4d5b14/backends/foundation_ui_wire/tests/writer_columnar_tests.rs#L1-L32
[ewe-test-hosts]: https://github.com/ewe-studios/ewe_platform/blob/83f2bdf74b4ffe9c727e385e4a1a4e53ed4d5b14/backends/foundation_ui_native/tests/acceptance/greeting/mod.rs#L1-L10
[ewe-test-ios]: https://github.com/ewe-studios/ewe_platform/blob/83f2bdf74b4ffe9c727e385e4a1a4e53ed4d5b14/mobile/ios/Tests/EweUITests/ConformanceTests.swift#L1-L28
[ewe-test-android]: https://github.com/ewe-studios/ewe_platform/blob/83f2bdf74b4ffe9c727e385e4a1a4e53ed4d5b14/mobile/android/core/src/test/kotlin/ewe/ui/runtime/ConformanceTest.kt#L1-L28
