# Message — Gallery acceptance

## Context

Kit registers `MessageStory` for this example. See the [source record](../research/01-source.md).

Retry belongs to the failed response. Open belongs to the attached document.

<!-- kit-reference-start -->
## Kit reference for Message

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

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

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/copy.svg" width="24" height="24" alt="Copy"> | Copy | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/heart.svg" width="24" height="24" alt="Heart"> | Heart | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/star.svg" width="24" height="24" alt="Star"> | Star | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/file-text.svg" width="24" height="24" alt="FileText"> | FileText | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/45-message.jpg](../../../design/explorer-review/reference/light/45-message.jpg) | 1141 × 1399 | 203, 438, 530, 776, 868, 1103, 1195 |
| [light/45-message-page2.jpg](../../../design/explorer-review/reference/light/45-message-page2.jpg) | 1141 × 1399 | 368, 460, 664, 756, 904, 996, 1129, 1221, 1329 |
| [dark/45-message.jpg](../../../design/explorer-review/reference/dark/45-message.jpg) | 1141 × 1399 | 203, 438, 530, 776, 868, 1103, 1195 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 45-message](../../../design/explorer-review/reference/light/45-message.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Message | 272 | 62 | 97 | 21 |
| Compose sender identity, metadata, rich content, and message actions. | 272 | 100 | 518 | 15 |
| Alignment | 272 | 156 | 72 | 15 |
| Can you review this? | 412 | 260 | 131 | 14 |
| Read | 411 | 299 | 27 | 9 |
| Delivered | 933 | 410 | 51 | 9 |
| Avatar | 272 | 483 | 45 | 12 |
| Use sender avatars, initials, or an empty slot to preserve alignment. | 272 | 506 | 375 | 11 |
| Alice Chen | 411 | 550 | 59 | 9 |
| The sender image falls back to initials when unavailable. | 411 | 587 | 360 | 14 |
| Jordan Park | 411 | 636 | 66 | 9 |
| Initials remain available without an image. | 412 | 673 | 265 | 14 |
| An empty avatar slot keeps grouped responses aligned. | 411 | 734 | 357 | 14 |
| Header and footer | 272 | 821 | 131 | 12 |
| Compose sender metadata, timestamps, and delivery status explicitly. | 272 | 844 | 391 | 11 |
| Your issue has been assigned to the team. | 411 | 925 | 271 | 14 |
| Read by 3 people | 411 | 964 | 97 | 11 |
| Delivered | 985 | 1075 | 51 | 9 |
| Actions | 272 | 1148 | 53 | 12 |
| The install failure is coming from the workspace package. | 371 | 1227 | 365 | 14 |

[Light · 45-message-page2](../../../design/explorer-review/reference/light/45-message-page2.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Message | 272 | 62 | 97 | 21 |
| Compose sender identity, metadata, rich content, and message actions. | 272 | 100 | 518 | 15 |
| Done. Here is the updated report. | 412 | 260 | 215 | 14 |
| Multiple bubbles | 272 | 413 | 119 | 15 |
| I reviewed the upload and message rendering paths. | 412 | 517 | 335 | 14 |
| Keep lifecycle state on the attachment, preserve the sender's alignment, | 412 | 574 | 465 | 14 |
| and expose every action as an existing semantic Button. | 411 | 597 | 361 | 14 |
| Response complete | 411 | 636 | 110 | 11 |
| Group | 272 | 709 | 43 | 15 |
| Group consecutive messages while keeping each row composable. | 272 | 732 | 372 | 11 |
| Alice | 410 | 776 | 27 | 9 |
| The second page needs attention. | 411 | 862 | 219 | 14 |
| Custom style | 272 | 949 | 93 | 15 |
| Every structural part accepts GPUI style refinements. | 272 | 972 | 295 | 11 |
| System | 371 | 1028 | 40 | 11 |
| The conversation has been archived. | 370 | 1056 | 264 | 13 |
| Just now | 371 | 1089 | 49 | 9 |
| Ghost surface | 272 | 1174 | 101 | 12 |
| No further action required | 359 | 1301 | 145 | 11 |

[Dark · 45-message](../../../design/explorer-review/reference/dark/45-message.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Message | 272 | 61 | 97 | 22 |
| Compose sender identity, metadata, rich content, and message actions. | 272 | 100 | 514 | 15 |
| Alignment | 272 | 156 | 72 | 15 |
| The message owns alignment for all of its named slots. | 272 | 179 | 304 | 11 |
| Can you review this? | 412 | 260 | 131 | 14 |
| Read | 411 | 299 | 27 | 9 |
| Delivered | 933 | 410 | 51 | 9 |
| Avatar | 272 | 483 | 45 | 12 |
| Use sender avatars, initials, or an empty slot to preserve alignment. | 272 | 497 | 375 | 28 |
| Alice Chen | 411 | 550 | 59 | 9 |
| Initials remain available without an image. | 412 | 673 | 265 | 14 |
| Header and footer | 272 | 821 | 131 | 12 |
| Compose sender metadata, timestamps, and delivery status explicitly. | 272 | 835 | 391 | 28 |
| Your issue has been assigned to the team. | 411 | 925 | 271 | 14 |
| Read by 3 people | 411 | 964 | 97 | 11 |
| Delivered | 985 | 1075 | 51 | 9 |
| Actions | 272 | 1148 | 52 | 12 |
| The install failure is coming from the workspace package. | 371 | 1227 | 369 | 14 |
| The response could not be sent. | 816 | 1318 | 204 | 13 |

</details>

### Keep sender metadata on the correct side

The first message pairs Alice and 10:24 AM with “Can you review this?” and Read. The reply pairs You and 10:25 AM with Delivered.

[See the scenarios for Message metadata stays with its sender](#scenario-reference-1).

### Open Message from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/45-message.jpg)

The desktop sidebar places **Message** at position 45, counting Introduction as the first page.
The filter `message` returns Message, MessageScroller in that order. Initially it opens Message.

[See the scenarios for The exact Message title opens message examples](#scenario-reference-2).

### Live Kit observation on Mac

The actions read Copy message, Like message, Save message, Retry and Open.
The separate reaction reads “👍 2”. Its help text reads “Like this response”.


### Text by example and state

| Example or state | Exact Kit text |
| --- | --- |
| Header and footer, sender | Support |
| Header and footer, time | 10:42 AM |
| Header and footer, reply header | You · Just now |
| Header and footer, reply | Thank you for the quick update. |
| Attachment, request | Can you use this image on the cover? |
| Attachment, reply | Done. Here is the updated report. |
| Attachment, file | sales-dashboard.pdf |
| Attachment, details | PDF · 2.4 MB |
| Multiple bubbles, sender | Assistant |
| Multiple bubbles, response | Keep lifecycle state on the attachment, preserve the sender's alignment, and expose every action as an existing semantic Button. |
| Group, draft | I attached the draft. |


### Separate the preview from the document

The image sits above the right aligned cover question.
Alice’s reply starts on the left. Her initials appear beside the file row.
The narrow title ends in an ellipsis in the second light image. The full file name remains sales-dashboard.pdf.
The document icon, two lines of file details and Open form one row.

### Read the Support message as one group

Kit `message_story.rs` uses a 32-pixel avatar named Support team.
The heading reads “Support · 10:42 AM”. The secondary bubble reads “Your issue has been assigned to the team.”
The footer “Read by 3 people” belongs to that bubble. Keep the avatar name separate from the visible sender.

### Kit window at 1600 × 1200

![Attachment places the cover question and file reply on opposite sides.](../../../design/explorer-review/reference/states/kit-message.png)

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: Message in the component gallery

  Background:
    Given I start a fresh Local or signed Server gallery in English

  Rule: Alice at 10:24 AM asks Can you review this? with Read on the incoming side

    Scenario: Open Message
      Given I have the component gallery open
      When I open Message
      Then Alice at 10:24 AM asks Can you review this? with Read on the incoming side
      And You at 10:25 AM answers Sure — I will send notes shortly. with Delivered on the outgoing side

  Rule: Alice Chen uses a portrait source and Jordan Park shows JP

    Scenario: Compare the sender slots
      Given Avatar is visible
      When I compare the sender slots
      Then Alice Chen uses a portrait source and Jordan Park shows JP
      And the transparent third slot keeps all three bubbles aligned

  Rule: ST sits beside “Your issue has been assigned to the team.” under Support · 10:42 AM

    Scenario: Read the support message
      Given Header and footer is visible
      When I read the support message
      Then ST sits beside “Your issue has been assigned to the team.” under Support · 10:42 AM
      And Read by 3 people follows that text and You · Just now precedes the reply

  Rule: The previous focus target loses its focus ring

    Scenario Outline: Tab from <source> to <target>
      Given Actions shows “The install failure is coming from the workspace package.”
      And Copy, Heart and Star appear in order below that message
      And the separate failed response shows Failed to send beside Retry
      And only <source> has keyboard focus
      When I press Tab once
      Then <source> loses its focus ring
      And only <target> has focus on <control> under <owner>
      And neither message changes and no button activates

      Examples:
        | source       | target       | control     | owner               |
        | Copy message | Like message | Heart       | the install message |
        | Like message | Save message | Star        | the install message |
        | Save message | Retry        | Retry text  | the failed response |

  Rule: The clipboard still contains “Private note”

    Scenario Outline: Press Enter on <action>
      Given Actions shows the install message above the failed response
      And <action> has focus on <icon> under the install message
      And the clipboard contains “Private note”
      When I press Enter once
      Then the clipboard still contains “Private note”
      And Copy, Heart and Star keep their original appearance and order
      And the install message remains above the failed response with Failed to send and Retry

      Examples:
        | action       | icon  |
        | Copy message | Copy  |
        | Like message | Heart |
        | Save message | Star  |

  Rule: Failed to send and Retry belong to that response only

    Scenario: Inspect its footer
      Given the response could not be sent
      When I inspect its footer
      Then Failed to send and Retry belong to that response only
      And no draft editor or file retry appears

  Rule: The image sits above “Can you use this image on the cover?” on the right

    Scenario: Read the two messages
      Given the attachment example is visible
      When I read the two messages
      Then the image sits above “Can you use this image on the cover?” on the right
      And the left reply reads “Done. Here is the updated report.”
      And Alice’s avatar shows AL beside the file row
      And a document icon precedes the sales-dashboard.pdf title above “PDF · 2.4 MB”
      And the 1141 by 1399 light view shortens the title after “sales-dashboa” with an ellipsis
      And Open follows the file details without covering them

  Rule: Open sends no link request

    Scenario: Press Enter on Open
      Given Open has focus beside sales-dashboard.pdf in the Attachment reply
      And the image preview belongs to the cover question
      When I press Enter once
      Then Open sends no link request
      And the preview remains separate from sales-dashboard.pdf with PDF · 2.4 MB and Open

  Rule: Assistant and Just now precede the review, the thumbs-up count reads 2 and Response complete closes the group

    Scenario: Read the assistant response
      Given Multiple bubbles is visible
      When I read the assistant response
      Then Assistant and Just now precede the review, the thumbs-up count reads 2 and Response complete closes the group

  Rule: The second bubble still shows 👍 2

    Scenario: Press Enter on Like this response
      Given the second assistant bubble shows 👍 2 with focus on Like this response
      And the first assistant bubble has no reaction
      When I press Enter once
      Then the second bubble still shows 👍 2
      And the first bubble has no reaction and Response complete remains below the pair

  Rule: I attached the draft. precedes The second page needs attention.

    Scenario: Read Group and Custom style
      Given the grouped draft is visible
      When I read Group and Custom style
      Then I attached the draft. precedes The second page needs attention.
      And System precedes The conversation has been archived. and Just now follows it on the padded surface
      And Ghost surface places System and Just now above the same notice with No further action required below

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Page | Compose sender identity, metadata, rich content, and message actions. |
        | Alignment | The message owns alignment for all of its named slots. |
        | Avatar | Use sender avatars, initials, or an empty slot to preserve alignment. |
        | Header and footer | Compose sender metadata, timestamps, and delivery status explicitly. |
        | Actions | Keep copy, feedback, and retry actions keyboard-accessible. |
        | Attachment | Mix image previews, file attachments, and text within one message. |
        | Multiple bubbles | A message can hold multiple surfaces, reactions, and long-form text. |
        | Group | Group consecutive messages while keeping each row composable. |
        | Custom style | Every structural part accepts GPUI style refinements. |
        | Ghost surface | Typed ghost bubbles automatically remove metadata insets. |

  Rule: Failed to send and Retry remain below that response

    Scenario: Activate its Retry action
      Given the Actions sample reads Failed to send
      And Retry has focus below “The response could not be sent.”
      And Attachment shows the cover preview and sales-dashboard.pdf
      When I press Enter once
      Then Failed to send and Retry remain below that response
      And the same response remains without a network result or new message
      And the image and report under Attachment stay separate
```

<!-- gallery-cases-end -->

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

<a id="scenario-reference-1"></a>

### Kit reference – Message metadata stays with its sender

```gherkin
Rule: Message metadata stays with its sender
Scenario: Keep sender metadata on the correct side
  Given both messages appear in Alignment
  When I read the outgoing reply
  Then I see "Sure — I will send notes shortly."
  And You, 10:25 AM and Delivered align with that reply
  And Read stays with Alice
```

<a id="scenario-reference-2"></a>

### Kit reference – The exact Message title opens message examples

```gherkin
Rule: The exact Message title opens message examples
Scenario: Choose Message among matching titles
  Given the sidebar search contains "message"
  When I choose the row named "Message"
  Then the highlighted row, heading and status name all read "Message"
  And the sidebar search still contains "message"
  And the body shows the Message example
```

## Scope

Use the [full gallery scenarios](#scenarios) for the remaining sections, values and interactions.

## Invariants

Retry belongs to the failed response. Open belongs to the attached document.

## Kit sections and images

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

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
