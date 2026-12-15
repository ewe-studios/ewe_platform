# Message — Gallery acceptance

## Context

Kit registers `MessageStory` for this component. Use Actions and Attachment as the visual reference. These scenarios describe proposed Foundation outcomes.

## Actions

Retry has keyboard focus on the failed attachment. I press Enter. Check that one retry starts and the unsent draft stays unchanged.

## Scope

The gallery connects the example to user input. It leaves the application data under application control.

## Laws

- L1. I press Enter. One retry starts and the unsent draft stays unchanged.
- L2. When I move past Retry without activating it, no retry starts and both messages remain.

## Invariants

- I1. A retry cannot change an unrelated draft.

## Scenarios

```gherkin
Feature: Message — Gallery acceptance
  Rule: A retry cannot change an unrelated draft
    Scenario: Retry a file on the intended message
      Given Retry has keyboard focus on the failed attachment
      When I press Enter
      Then one retry starts and the unsent draft stays unchanged

    Scenario: Focus is on the retry command
      Given focus is on the retry command
      When I move past Retry without activating it
      Then no retry starts and both messages remain
```

## Verification

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/03-story.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[dark 45-message](../../../design/explorer-review/reference/dark/45-message.jpg) · [light 45-message-page2](../../../design/explorer-review/reference/light/45-message-page2.jpg) · [light 45-message](../../../design/explorer-review/reference/light/45-message.jpg)

## Named acceptance checks

Open each section in both delivery modes. Exercise its named controls and record the actual result beside the expected observation.
Keep a capture for each layout. The source links identify examples only.

| Section | Expected observation | Source |
| --- | --- | --- |
| Alignment | The message follows the chosen side. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L64-L95) |
| Avatar | The avatar stays beside the same message. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L98-L142) |
| Header and footer | The header precedes the body and the footer follows it. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L145-L182) |
| Actions | Retry targets only its own message. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L185-L250) |
| Attachment | Open targets the displayed file. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L253-L306) |
| Multiple bubbles | The reaction stays with the intended bubble. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L309-L340) |
| Group | The group keeps its message order. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L343-L373) |
| Custom style | The custom surface keeps actions legible. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L376-L389) |
| Ghost surface | The unfilled surface retains readable content. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L392-L407) |
| Panel-level audit | Check the initial state after resetting the panel. I selected two words in the input by touch. I choose Copy. The clipboard receives the final two words once. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs) |
