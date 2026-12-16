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

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Copy feedback | Copy precedes Copy value and sits at the trailing edge of the input. It changes to Check during copied feedback and returns to Copy. |

### Light · Default, With Input

[![Light · Default, With Input](../../../design/explorer-review/reference/light/15-clipboard.jpg)](../../../design/explorer-review/reference/light/15-clipboard.jpg)

<!-- end Kit sections -->

## Verification

Run the case in the preview and detail where available. Record each result for Local and signed Server modes. See the [proposed plan](../plans/03-story.md).

## Named acceptance checks

- **Default.** Open. Activate Copy value and compare its supplied value with the clipboard and confirmation. [clipboard_story.rs:64](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/clipboard_story.rs#L64-L84)
- **With Input.** Open. Edit the field and copy it. The clipboard and confirmation show the edited text. [clipboard_story.rs:87](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/clipboard_story.rs#L87-L101)
- **Panel controls.** Use the [detailed examples](../checks/04-acceptance/gallery.feature) for control states, order and outcomes. [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/clipboard_story.rs#L57)

## Exact gallery contract

Run all eleven [gallery scenarios](../checks/04-acceptance/gallery.feature) in Local and signed Server modes.
Use the [measured section checks](../checks/04-acceptance/visuals.md) for the page, Default and With Input.
Default supplies `masked :false`. With Input supplies the current field text, initially `https://github.com`.
Prefix each successful notification with `Copied value: `. Do not show an initial status or reset action.
