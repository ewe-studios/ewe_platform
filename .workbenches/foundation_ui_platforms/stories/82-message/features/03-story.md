# Message — Gallery acceptance

## Context

Kit registers `MessageStory` for this component. Use Actions and Attachment as the visual reference. These scenarios describe proposed Foundation outcomes.

## Actions

Retry has keyboard focus on the failed response. I press Enter. Check that Failed to send stays visible and the separate attachments stay unchanged.

## Scope

The gallery connects the example to user input. It leaves the application data under application control.

## Laws

- L1. I press Enter. Failed to send stays visible and the separate attachments stay unchanged.
- L2. When I move past Retry without activating it, no retry starts and both messages remain.

## Invariants

- I1. The retry sample keeps its failure text.

## Scenarios

```gherkin
Feature: Message — Gallery acceptance
  Rule: The retry sample keeps its failure text
    Scenario: Inspect the failed response
      Given Retry has keyboard focus on the failed response
      When I press Enter
      Then Failed to send stays visible and the separate attachments stay unchanged

    Scenario: Focus is on the retry command
      Given focus is on the retry command
      When I move past Retry without activating it
      Then no retry starts and both messages remain
```

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Actions | Copy, Heart and Star appear in order under the first bubble. Their tooltips read Copy message, Like message and Save message. Retry remains text beside the failed message. |
| Attachment and Multiple bubbles | The image is a preview. FileText precedes the document name and Open follows it. The reaction shows 👍 2 with Like this response. |

### Light · Alignment, Avatar, Header and footer, Actions

[![Light · Alignment, Avatar, Header and footer, Actions](../../../design/explorer-review/reference/light/45-message.jpg)](../../../design/explorer-review/reference/light/45-message.jpg)

### Light · Attachment (continued), Multiple bubbles, Group, Custom style, Ghost surface

[![Light · Attachment (continued), Multiple bubbles, Group, Custom style, Ghost surface](../../../design/explorer-review/reference/light/45-message-page2.jpg)](../../../design/explorer-review/reference/light/45-message-page2.jpg)

### Dark · Alignment, Avatar, Header and footer, Actions

[![Dark · Alignment, Avatar, Header and footer, Actions](../../../design/explorer-review/reference/dark/45-message.jpg)](../../../design/explorer-review/reference/dark/45-message.jpg)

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
| Alignment | The message follows the chosen side. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L64-L95) |
| Avatar | The avatar stays beside the same message. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L98-L142) |
| Header and footer | The header precedes the body and the footer follows it. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L145-L182) |
| Actions | Retry leaves the failed response in place. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L185-L250) |
| Attachment | Open targets the displayed file. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L253-L306) |
| Multiple bubbles | The reaction stays with the intended bubble. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L309-L340) |
| Group | The group keeps its message order. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L343-L373) |
| Custom style | The custom surface keeps actions legible. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L376-L389) |
| Ghost surface | The unfilled surface retains readable content. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L392-L407) |
