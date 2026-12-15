# Clipboard · Gallery story

## Context

The Kit registers [ClipboardStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L81) for Clipboard. The [source record](../research/01-source.md) lists the example and its visual references.

## Scenarios

```gherkin
Feature: Clipboard Gallery story

  Rule: The user can compare fixed and field-derived copies

    Scenario: Compare fixed and field-derived copies
      Given With Input is visible and its value has changed
      When I click the field copy action
      Then the clipboard gets the new field value and the confirmation names that value
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Compare fixed and field-derived copies | The clipboard gets the new field value and the confirmation names that value. |

## Scope

Own the example setup and observation needed to compare fixed and field-derived copies. The base and themed features own reusable behavior.

## Laws

L1. The fixed-value and field-value actions read separate providers.

## Invariants

I1. Copy leaves the source text intact.

## Verification

Run the case in the preview and detail where available. Record each result for Local and signed Server modes. See the [proposed plan](../plans/03-story.md).

## Named acceptance checks

- **Default.** Open. Activate Copy value and compare its supplied value with the clipboard and confirmation. [clipboard_story.rs:64](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/clipboard_story.rs#L64-L84)
- **With Input.** Open. Edit the field and copy it. The clipboard and confirmation show the edited text. [clipboard_story.rs:87](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/clipboard_story.rs#L87-L101)
- **Panel controls.** Open. Resolve render helpers, toolbar options, generated rows, conditions, and data outside section bodies. Record each distinct behavior and its source. [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/clipboard_story.rs#L57)
