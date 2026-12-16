# Editor · Gallery story

## Context

The Kit registers [EditorStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L94) for Editor. The [source record](../research/01-source.md) lists the example and its visual references.

## Scenarios

```gherkin
Feature: Editor Gallery story

  Rule: The user can undo after a font change

    Scenario: Undo after a font change
      Given the Editor example contains one text edit and uses a larger font
      When I undo the text edit
      Then the original source returns and the editor can continue accepting input
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Undo after a font change | The original source returns and the editor can continue accepting input. |

## Scope

Own the example setup and observation needed to undo after a font change. The base and themed features own reusable behavior.

## Laws

L1. The keyboard can resume editing the same document after a size change.

## Invariants

I1. Font changes add no text edit to undo history.

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Decorations | Use success Plus, danger Minus and information-colored StarFill in the line gutter for their decorated lines. The initial Code capture does not demonstrate Decorations. |

### Light · Code, Decorations, Completions and Options toolbar, Code example

[![Light · Code, Decorations, Completions and Options toolbar, Code example](../../../design/explorer-review/reference/light/28-editor.jpg)](../../../design/explorer-review/reference/light/28-editor.jpg)

<!-- end Kit sections -->

## Verification

Run the case in the preview and detail where available. Record each result for Local and signed Server modes. See the [proposed plan](../plans/03-story.md).

## Named acceptance checks

Run the [gallery examples](../checks/04-acceptance/gallery.feature) in Local and signed Server modes.

| Section | Expected outcome |
| --- | --- |
| Code | Start with all 64 lines of [editor_preview.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_preview.rs). Fold lines 9–11 without editing them. |
| Decorations | Match all 12 lines. After insertion, move the three gutter icons with their prefixes. Remove the plus and tint when Added: disappears. |
| Completions | Start empty below “Type fl or log to compare highlights.” Change Prefix to Characters with fl open. Keep fl while the list grows from one to four. |
| Options | Apply Readonly across tabs. Keep text and selection through font changes. Reopen Options to compare all checks. |

See the [layout and color checks](../checks/02-visual-reference/check.md) for the initial Code view and source-only states.

[Section measurements and visual checks](../checks/04-acceptance/visuals.md)
