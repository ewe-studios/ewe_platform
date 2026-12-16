# Bubble — Gallery acceptance

## Context

Kit registers `BubbleStory` for this component. Use Reactions as the visual reference. These scenarios describe proposed Foundation outcomes.

## Actions

I reached the thumbs-up reaction with Tab. I press Space. Check that the reaction stays at 👍 2.

## Scope

The gallery connects the example to user input. It leaves the application data under application control.

## Laws

- L1. I press Space. The reaction stays at 👍 2.
- L2. When I move focus to the reaction without activating it, the selection and count stay unchanged.

## Invariants

- I1. The reaction count stays at two.

## Scenarios

```gherkin
Feature: Bubble — Gallery acceptance
  Rule: The reaction count stays at two
    Scenario: React to a single reply
      Given I reached the thumbs-up reaction with Tab
      When I press Space
      Then the reaction stays at 👍 2

    Scenario: The reaction starts unselected
      Given the reaction starts unselected
      When I move focus to the reaction without activating it
      Then the selection and count stay unchanged
```

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Reactions and Collapsible content | Keep emoji and counts as content. ChevronsUpDown precedes Show more and Show less as the text expands and collapses. |
| Tooltip and Popover | CircleCheck identifies the feedback control with a tooltip. Info opens failure details. |

### Light · Variants, Alignment, Reactions, Group

[![Light · Variants, Alignment, Reactions, Group](../../../design/explorer-review/reference/light/09-bubble.jpg)](../../../design/explorer-review/reference/light/09-bubble.jpg)

### Light · Links and buttons examples, Collapsible content, Tooltip, Popover, Rich content, Custom style

[![Light · Links and buttons examples, Collapsible content, Tooltip, Popover, Rich content, Custom style](../../../design/explorer-review/reference/light/09-bubble-page2.jpg)](../../../design/explorer-review/reference/light/09-bubble-page2.jpg)

<!-- end Kit sections -->

## Verification

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/03-story.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[Kit visual references](../research/01-source.md#reference-images)

## Named acceptance checks

Open each section in both delivery modes. Exercise its named controls and record the actual result beside the expected observation.
Keep a capture for each layout. The source links identify examples only.

| Section | Expected observation | Source |
| --- | --- | --- |
| Variants | The surfaces differ without changing the message. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L68-L103) |
| Alignment | The reply moves to its chosen side. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L106-L120) |
| Reactions | The thumbs-up stays at two and the sparkle stays at one. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L123-L153) |
| Group | Grouped replies retain their original order. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L156-L188) |
| Links and buttons | Open report targets the linked report. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L191-L224) |
| Collapsible content | Expanding reveals the hidden details. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L227-L259) |
| Tooltip | The hint closes when the pointer leaves. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L262-L280) |
| Popover | The popup opens beside its reply. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L283-L309) |
| Rich content | Formatted content remains in reading order. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L312-L340) |
| Custom style | The custom surface keeps its content readable. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L343-L356) |
