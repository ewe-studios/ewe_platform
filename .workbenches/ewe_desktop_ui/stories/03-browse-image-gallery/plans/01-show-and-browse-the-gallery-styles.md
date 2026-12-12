---
status: draft
review: pending-owner-plan-approval
---

# Preserve Gallery stylesheet text

Use this supporting plan with [Show and browse the gallery](../features/01-show-and-browse-the-gallery.md) and its [main plan](01-show-and-browse-the-gallery.md).
The owner agrees to a pre-wire `StyleSheetText` type. The implementation plan awaits owner approval.
The [style research](../../../research/gpui-kit-i18n.md#keep-styles-separate-from-messages) records the evidence and the broader translation discussion.

The Gallery uses the approved light and dark designs. [Light capture](../design/gallery.png) · [Dark capture](../design/gallery-desktop-dark.png)

## Glossary

| Term | Meaning |
| --- | --- |
| Cascading Style Sheets (CSS) | Text that defines the appearance of browser elements. |
| Pre-wire value | Typed input that exists before the writer constructs an operation for the receiving renderer. |
| Style token | A numeric identifier for a style entry. A renderer uses it to find a color or font. |
| Columnar frame | A frame that stores operation fields in parallel arrays. |

## Expected result

Theme and scoped styles reach browser style nodes as their original CSS text.
An authored label and a literal input remain separate from stylesheet text before the writer creates an operation.
The existing receivers read the same operation forms and apply the same style tokens.

## Types and flow

Add the stylesheet type in `foundation_ui_traits`. Use borrowed data for a direct write and owned data when a tree retains it.

```rust
use alloc::borrow::Cow;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StyleSheetText<'a>(Cow<'a, str>);
```

Use `StyleSheetText::borrowed(&str)`, `StyleSheetText::owned(String)`, and `StyleSheetText::as_str(&self)`.
Keep the representation in the tree until a writer reaches the style node.
Use a marker on the existing tree metadata to identify the style child. Keep its text in the existing string slot.
Expose a constructor and accessor to pass the typed value to writers. Treat the marker as static metadata, outside reactive slot registration.
Check exhaustive matches on the metadata enum when adding the marker. Direct `Html` constructors keep their existing fields.
[ewe tree metadata][tree] · [Existing part definitions][parts]

```mermaid
flowchart LR
    Theme[Theme CSS] --> Typed[StyleSheetText]
    Scoped[Scoped styles] --> Typed
    Typed --> Queue[Direct browser queue]
    Typed --> Tree[Pure style node]
    Tree --> Frames[Existing frame operations]
    Tree --> Markup[Existing raw style writer]
    Queue --> Frames
    Frames --> Browser[Browser style node]
    Markup --> Browser
```

Both stylesheet paths deliver original CSS to the existing browser style node.

## Changes

1. Add the type and its tree constructor and accessor. Preserve the existing style child and its position in the tree.
2. Pass typed stylesheet text from theme injection to a dedicated browser queue helper. Keep the published `inject_theme_css` entry point usable.
3. Pass scoped stylesheet text through pure and reactive template code generation. Preserve the generated style marker and append order.
4. Pass typed stylesheet data through frame lowering before creating `WebText`. The direct queue still writes its existing `SetText` operation.
5. Preserve stylesheet text through the browser document writer. Keep raw style serialization and normal escaping for display text.
6. Verify full views and named swaps. Verify row and column frames with the existing receivers and style token identifiers.

The direct browser queue and frame writers convert the type to the current wire strings at their output boundaries.
The existing `WebStyle` operation continues to set one property on a node.
Desktop, iOS, and Android read the shared control text and the current `ColorToken` and `FontToken` properties.
[ewe theme queue][theme] · [ewe scoped generator][generator] · [Frame lowerer][lower] · [Markup writer][markup] · [Wire schema][wire]

## Checks

Use the same word `Submit` inside a valid CSS content rule, an authored button label, and an input value.
Check theme and scoped styles separately. Compare CSS bytes at the queue and in the resulting document.
Verify the label and input reach different existing properties. Use a named swap to send a second label for the same control.
The style rules and the input value stay the same.

| Test location | Evidence to capture |
| --- | --- |
| [Theme tests][theme-tests] | The typed queue keeps the same head operation order and the same CSS bytes. |
| [View macro tests][macro-tests] and [lowering tests][lower-tests] | A scoped stylesheet retains its type when a pure tree is cloned and placed. Its CSS reaches the existing web text operation unchanged. |
| [Browser operation tests][web-tests] | The legacy queue puts the CSS in the style element. A visible label change leaves the CSS rule and the input value intact. |
| [Document tests][http-tests] | The markup response retains style content. It escapes text and attributes in their existing output contexts. |
| [Columnar writer tests][columnar-tests] | The shared text row and style token identifiers round-trip through the current row and column readers. Existing frame fixtures still pass. |
| [Desktop and mobile acceptance harness][host-tests] | Observe the same control names, label, input value, and theme through existing host tests. Keep the iOS and Android conformance fixtures in the check set. |

Run the focused checks from the assigned worktree with its configured Cargo home.

```sh
cargo test --locked -p foundation_wasm_ui --test theme_tests
cargo test --locked -p foundation_ui_runtime --test integration view_macro_tests
cargo test --locked -p foundation_ui_runtime --test integration view_lower_tests
cargo test --locked -p foundation_ui_http --test integration html
cargo test --locked -p foundation_ui_wire --test integration writer_columnar_tests
```

Generate the browser bindings if the bundle is missing. Use the repository's pinned tools.

```sh
pnpm --filter foundation-ui-wire-bindings install --frozen-lockfile
mise run ui-wire:generate
node --test backends/foundation_wasm_ui/integration/test/frames-apply.test.js
```

See the [wire binding setup](../../../../../backends/foundation_ui_wire/README.md#generate-bindings-after-a-schema-change).

Run the existing host acceptance and conformance targets after the focused checks.
Record the host, revision, command, and result. Reuse existing fixtures when they exercise the stated distinction.

## Approved message rule for related work

The owner confirms this architecture rule.

> A translation unit represents a complete semantic message, regardless of how many text nodes or dynamic expressions compose it.

The translation proof must extract `Photo {current} of {total}` as one message and use the same key for one runtime lookup.
For `current = 2` and `total = 5`, the pattern `{total}枚中{current}枚目` must display `5枚中2枚目`.
A composed version must preserve the named inline elements and their attributes when translation changes their order.
The Previous and Next buttons each have a separate message. Ambiguous boundaries or inline names must produce a source diagnostic.
The proof must reject fragment keys and lookups. [Approved translation unit](../../../research/gpui-kit-i18n.md#approved-translation-unit)

## Separate follow-up scope

The wider translation work covers catalogs, automatic extraction, locale negotiation, and a processor for author messages.
The message-rule proof, a complete language change, and a double-translation check belong to the translation work.
This plan checks the stylesheet boundary that the processor will use.
A new wire operation, schema generation, and a capability change need a separate plan if a reader requires different stylesheet behavior.

[tree]: ../../../../../backends/foundation_ui_traits/src/html.rs#L391-L412
[parts]: ../../../../../backends/foundation_ui_traits/src/parts.rs#L15-L44
[theme]: ../../../../../backends/foundation_wasm_ui/src/theme.rs#L28-L48
[generator]: ../../../../../backends/foundation_macros/src/html_macro/codegen.rs#L410-L429
[lower]: ../../../../../backends/foundation_ui_runtime/src/view/lower.rs#L260-L279
[markup]: ../../../../../backends/foundation_ui_traits/src/markup.rs#L57-L93
[wire]: ../../../../../backends/foundation_ui_wire/schema/ops.fbs
[theme-tests]: ../../../../../backends/foundation_wasm_ui/tests/theme_tests.rs
[macro-tests]: ../../../../../backends/foundation_ui_runtime/tests/view_macro_tests.rs
[lower-tests]: ../../../../../backends/foundation_ui_runtime/tests/view_lower_tests.rs
[web-tests]: ../../../../../backends/foundation_wasm_ui/integration/test/frames-apply.test.js
[http-tests]: ../../../../../backends/foundation_ui_http/tests/html.rs
[columnar-tests]: ../../../../../backends/foundation_ui_wire/tests/writer_columnar_tests.rs
[host-tests]: ../../../../../backends/foundation_ui_native/tests/acceptance/greeting/mod.rs
