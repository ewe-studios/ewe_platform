# Bubble — Gallery acceptance

## Context

Kit registers `BubbleStory` for this component. Use Reactions as the visual reference. These scenarios describe proposed Foundation outcomes.

## Actions

I reached the thumbs-up reaction with Tab. I press Space. Check that the reaction shows its selected state after one action.

## Scope

The gallery connects the example to user input. It leaves the application data under application control.

## Laws

- L1. I press Space. The reaction shows its selected state after one action.
- L2. When I move focus to the reaction without activating it, the selection and count stay unchanged.

## Invariants

- I1. Only activation changes the reaction count.

## Scenarios

```gherkin
Feature: Bubble — Gallery acceptance
  Rule: Only activation changes the reaction count
    Scenario: React to a single reply
      Given I reached the thumbs-up reaction with Tab
      When I press Space
      Then the reaction shows its selected state after one action

    Scenario: The reaction starts unselected
      Given the reaction starts unselected
      When I move focus to the reaction without activating it
      Then the selection and count stay unchanged
```

## Verification

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/03-story.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[light 09-bubble-page2](../../../design/explorer-review/reference/light/09-bubble-page2.jpg) · [light 09-bubble](../../../design/explorer-review/reference/light/09-bubble.jpg)

## Named acceptance checks

Open each section in both delivery modes. Exercise its named controls and record the actual result beside the expected observation.
Keep a capture for each layout. The source links identify examples only.

| Section | Expected observation | Source |
| --- | --- | --- |
| Variants | The surfaces differ without changing the message. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L68-L103) |
| Alignment | The reply moves to its chosen side. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L106-L120) |
| Reactions | Activation changes the reaction without selecting the reply. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L123-L153) |
| Group | Grouped replies retain their original order. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L156-L188) |
| Links and buttons | Open report targets the linked report. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L191-L224) |
| Collapsible content | Expanding reveals the hidden details. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L227-L259) |
| Tooltip | The hint closes when the pointer leaves. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L262-L280) |
| Popover | The popup opens beside its reply. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L283-L309) |
| Rich content | Formatted content remains in reading order. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L312-L340) |
| Custom style | The custom surface keeps its content readable. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs#L343-L356) |
| Panel-level audit | Check the initial state after resetting the panel. I selected two words in the input by touch. I choose Copy. The clipboard receives the final two words once. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/bubble_story.rs) |
