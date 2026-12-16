# Message — Gallery acceptance

## Context

Kit registers `MessageStory` for this example. See the [source record](../research/01-source.md).

Retry belongs to the failed response. Open belongs to the attached document.

## Scenarios

```gherkin
Feature: Distinguish the failed response from the attachment

  Rule: Retry belongs to the failed response. Open belongs to the attached document

    Scenario: B3 — I inspect its footer
      Given Actions shows “The response could not be sent.”
      When I inspect its footer
      Then Failed to send and Retry appear together below that response

    Scenario: B4 — I inspect the file
      Given Attachment shows the sales dashboard reply
      When I inspect the file
      Then The reply shows sales-dashboard.pdf, “PDF · 2.4 MB” and Open
```

## Scope

Use the [full gallery scenarios](../checks/04-acceptance/gallery.feature) for the remaining sections, values and interactions.

## Invariants

Retry belongs to the failed response. Open belongs to the attached document.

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
| Attachment | Open follows the document metadata and sends no link request. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L253-L306) |
| Multiple bubbles | The reaction stays with the intended bubble. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L309-L340) |
| Group | The group keeps its message order. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L343-L373) |
| Custom style | System, the archive text and Just now share a padded surface without actions. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L376-L389) |
| Ghost surface | The unfilled surface retains readable content. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs#L392-L407) |

[Section measurements and visual checks](../checks/04-acceptance/visuals.md)
