# InputGroup · Gallery story

## Context

The Kit registers [InputGroupStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L103) for InputGroup. The [source record](../research/01-source.md) lists the example and its visual references.

## Scenarios

```gherkin
Feature: InputGroup Gallery story

  Rule: The user can compare enabled and disabled actions

    Scenario: Compare enabled and disabled actions
      Given the Validation and disabled section shows disabled Search
      When I click disabled Search
      Then Search produces zero actions and the field value stays the same
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Compare enabled and disabled actions | Search produces zero actions and the field value stays the same. |

## Scope

Own the example setup and observation needed to compare enabled and disabled actions. The base and themed features own reusable behavior.

## Laws

L1. A disabled trailing action emits no action event.

## Invariants

I1. Disabled Search preserves “Unavailable”. Read-only selection preserves the address.

I2. Count Unicode scalar values before trimming. Reject blank messages and counts above 280.
After Send, keep the original message in the receipt. Clear the draft and attachment. Focus Message.

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Default and Alignment | Search leads the results field and inline-start example. EyeOff trails the masked inline-end example. |
| Icons and Text | Inbox leads email. User precedes the paired field and Check follows it. Star and Info share the trailing area. Preserve Star on the text action. |
| Buttons, Keyboard shortcut and loading, Validation and disabled | Copy becomes Check after copying. Eye reveals a password and EyeOff masks it. Search and Info remain aligned with shortcut, disabled and validation fields. |
| Textarea toolbars, Chat textarea and Sizes | File marks script.js and notes.txt. Copy copies the script. Plus marks the chat action. Search stays fixed while the field heights change. |
| Remaining examples | Info identifies help and Address details. Copy identifies the icon action. ArrowUp marks the composer action. Inbox leads the profile email field. |

### Light · Default, Alignment, Icons, Text

[![Light · Default, Alignment, Icons, Text](../../../design/explorer-review/reference/light/37-input-group.jpg)](../../../design/explorer-review/reference/light/37-input-group.jpg)

<!-- end Kit sections -->

## Verification

Run the case in the preview and detail where available. Record each result for Local and signed Server modes. See the [proposed plan](../plans/03-story.md).

## Named acceptance checks

Use the [20 sections in render order](../checks/04-acceptance/visuals.md) and [23 gallery cases](../checks/04-acceptance/gallery.feature).
Start each case with an independent Local session. Repeat with a signed Server session.
Compare initial values, effects, placement and rejected actions. Record each mode separately.
