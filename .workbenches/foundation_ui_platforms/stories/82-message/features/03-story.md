# Message — Gallery acceptance

<!-- kit-reference-start -->
## Kit reference for Message

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/message_story.rs`.

Page title — **Message**

Page description — “Compose sender identity, metadata, rich content, and message actions.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Alignment | The message owns alignment for all of its named slots. |
| Avatar | Use sender avatars, initials, or an empty slot to preserve alignment. |
| Header and footer | Compose sender metadata, timestamps, and delivery status explicitly. |
| Actions | Keep copy, feedback, and retry actions keyboard-accessible. |
| Attachment | Mix image previews, file attachments, and text within one message. |
| Multiple bubbles | A message can hold multiple surfaces, reactions, and long-form text. |
| Group | Group consecutive messages while keeping each row composable. |
| Custom style | Every structural part accepts GPUI style refinements. |
| Ghost surface | Typed ghost bubbles automatically remove metadata insets. |

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[Copy](../../../design/kit-icons/copy.svg) · [Heart](../../../design/kit-icons/heart.svg) · [Star](../../../design/kit-icons/star.svg) · [FileText](../../../design/kit-icons/file-text.svg)

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/45-message.jpg](../../../design/explorer-review/reference/light/45-message.jpg) | 1141 × 1399 | 203, 438, 530, 776, 868, 1103, 1195 |
| [light/45-message-page2.jpg](../../../design/explorer-review/reference/light/45-message-page2.jpg) | 1141 × 1399 | 368, 460, 664, 756, 904, 996, 1129, 1221, 1329 |
| [dark/45-message.jpg](../../../design/explorer-review/reference/dark/45-message.jpg) | 1141 × 1399 | 203, 438, 530, 776, 868, 1103, 1195 |

### Keep sender metadata on the correct side

The first message pairs Alice and 10:24 AM with “Can you review this?” and Read. The reply pairs You and 10:25 AM with Delivered.

```gherkin
Scenario: Keep sender metadata on the correct side
  Given both messages appear in Alignment
  When I read the outgoing reply
  Then I see "Sure — I will send notes shortly."
  And You, 10:25 AM and Delivered align with that reply
  And Read stays with Alice
```

### Open Message from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/45-message.jpg)

The desktop sidebar places **Message** at position 45, counting Introduction as the first page.
The filter `message` returns Message, MessageScroller in that order. Initially it opens Message.

```gherkin
Scenario: Choose Message among matching titles
  Given the sidebar search contains "message"
  When I choose the row named "Message"
  Then the highlighted row, heading and status name all read "Message"
  And the sidebar search still contains "message"
  And the body shows the Message example
```
<!-- kit-reference-end -->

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
