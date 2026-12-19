# MessageScroller — Gallery acceptance

## Context

Kit registers `MessageScrollerStory` for this example. See the [source record](../research/01-source.md).

Streaming responses and Jumping to messages have separate reading positions.

<!-- kit-reference-start -->
## Kit reference for MessageScroller

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/message_scroller_story.rs`.

Page title — **MessageScroller**

Page description — “A virtualized message list with tail following, unread navigation, and anchor preservation.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Conversation | Scroll upward, append a row, jump to unread, or prepend history to exercise each behavior. |
| Streaming responses | Append one assistant response, grow its text progressively, and remeasure only that row. |
| Loading earlier messages | Prepend history without disturbing the currently visible message anchor. |
| Jumping to messages | Applications resolve stable message IDs to their current row indices. |
| Empty conversation | The application owns empty states and switches to a virtual list when data arrives. |
| Custom jump button | Change the built-in button, transition, tooltip, list spacing, and row styles. |
| Application-owned controls | Disable built-in chrome and place the jump action wherever the product needs it. |

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[RotateCw](../../../design/kit-icons/rotate-cw.svg) · [ArrowUp](../../../design/kit-icons/arrow-up.svg)

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/rotate-cw.svg" width="24" height="24" alt="RotateCw"> | RotateCw | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/arrow-up.svg" width="24" height="24" alt="ArrowUp"> | ArrowUp | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/arrow-down.svg" width="24" height="24" alt="ArrowDown"> | ArrowDown | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/46-messagescroller.jpg](../../../design/explorer-review/reference/light/46-messagescroller.jpg) | 1141 × 1399 | 203, 871, 963 |
| [light/46-messagescroller-page2.jpg](../../../design/explorer-review/reference/light/46-messagescroller-page2.jpg) | 1141 × 1399 | 449, 541, 922, 1014, 1315 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 46-messagescroller](../../../design/explorer-review/reference/light/46-messagescroller.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| MessageScroller | 272 | 61 | 181 | 23 |
| A virtualized message list with tail following, unread navigation, and anchor preservation. | 268 | 90 | 638 | 32 |
| Conversation | 272 | 156 | 94 | 12 |
| Scroll upward, append a row, jump to unread, or prepend history to exercise each behavior. | 272 | 179 | 509 | 11 |
| Prepend history | 622 | 230 | 101 | 14 |
| Scroll to unread | 755 | 230 | 100 | 11 |
| New Chat | 528 | 292 | 72 | 12 |
| reach the top? | 609 | 375 | 92 | 14 |
| prepend inserts the earlier rows while the row the | 528 | 439 | 317 | 14 |
| the top, no lost context. | 527 | 485 | 152 | 14 |
| change height while streaming? | 609 | 572 | 203 | 14 |
| Yes. Remeasure just the growing row and the list | 527 | 636 | 312 | 14 |
| keeps its anchor, so streamed markdown, images, | 528 | 659 | 319 | 14 |
| and expanding content stay stable. | 527 | 682 | 225 | 14 |
| Write a message... | 546 | 738 | 113 | 13 |
| Streaming responses | 272 | 916 | 152 | 15 |
| Append one assistant response, grow its text progressively, and remeasure only that row. | 271 | 939 | 500 | 11 |
| Stream response | 510 | 991 | 108 | 13 |
| Reset | 852 | 991 | 35 | 10 |
| virtual-row measurement realistic. | 507 | 1148 | 219 | 11 |
| How does streaming preserve my position? | 599 | 1285 | 276 | 14 |

[Light · 46-messagescroller-page2](../../../design/explorer-review/reference/light/46-messagescroller-page2.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| MessageScroller | 272 | 61 | 181 | 23 |
| A virtualized message list with tail following, unread navigation, and anchor preservation. | 268 | 90 | 638 | 32 |
| virtual-row measurement realistic. | 507 | 344 | 219 | 11 |
| Jumping to messages | 272 | 494 | 157 | 15 |
| First message | 568 | 568 | 88 | 14 |
| Message 9 | 688 | 569 | 69 | 13 |
| Latest | 789 | 569 | 39 | 10 |
| virtual-row measurement realistic. | 507 | 799 | 219 | 11 |
| Empty conversation | 272 | 967 | 142 | 15 |
| Add first message | 639 | 1041 | 116 | 14 |
| No messages yet | 634 | 1167 | 128 | 15 |
| Send a message to start the conversation | 565 | 1196 | 266 | 14 |

</details>

### Grow one reply as words arrive

Start with a single placeholder for the reply. Add the next word every 110 milliseconds while streaming remains active.
Allow the current reply to grow vertically as the text wraps.

[See the scenarios for Streaming words extend the active reply](#scenario-reference-1).

### Open MessageScroller from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/46-messagescroller.jpg)

The desktop sidebar places **MessageScroller** at position 46, counting Introduction as the first page.
The filter `message` returns Message, MessageScroller in that order. Initially it opens Message.

[See the scenarios for The exact MessageScroller title opens streaming message examples](#scenario-reference-2).

### Time the jump control and edge fade

The standard jump button and bottom fade each use 200 milliseconds. The custom jump button uses 350 milliseconds.
Keep the timing of the button independent from the 110-millisecond word interval in the streaming example.

Kit sources under `crates` — `component/src/message_scroller.rs`, `story/src/stories/message_scroller_story.rs`.

### Symbols by state

Use [ArrowDown](../../../design/kit-icons/arrow-down.svg) for the standard jump action. Keep the shaft visible above the arrowhead.

Kit source under `crates/component/src` — `message_scroller.rs`.

### Live Kit observation on Mac

Append, Prepend history, Scroll to unread and Reset conversation precede the composer.
The empty composer shows “Write a message…”. Send and Stream response are available. Stop and Expand response start disabled.
After Reset, the controls include Load five earlier, Scroll to oldest, First message, Message 9 and Latest.
Add first message, Reveal jump button and Scroll to first remain available. Jump to latest starts disabled.


### Stream transitions and text

The Mac shows these control states. Kit `message_scroller_story.rs` supplies the timing and text.

| Stage | Stream response | Stop | Expand response |
| --- | --- | --- | --- |
| Before the first request | Available | Disabled | Disabled |
| While the response grows | Disabled | Available | Disabled |
| After the last word | Available | Disabled | Available |
| After Stop during another response | Available | Disabled | Available |

The new row first reads “Preparing response…”. The first word replaces that text.
Kit waits 110 milliseconds before each word. Later words extend the same row with one space between words.

> The virtual list follows new content while you remain at the live edge. Scroll upward during this response and your reading position stays in place until you choose to return to the latest message.

Expand response adds a blank line and the following text to the last row.

> Expanded details demonstrate how images, Markdown, and progressive content can change an existing row without replacing its identity.

[See the scenarios for Stopping the second stream preserves its partial response](#scenario-reference-3).


### Text by example and state

| Example or state | Exact Kit text |
| --- | --- |
| Conversation divider | Unread |
| Conversation prompt | How can I help you today? |

### Distinguish the three message lists at 1600 × 1200

The history, custom and application lists use separate positions. Their centered frames span x 719–1134.
History starts with 14 messages. The last five visible rows are 10 through 14.
Row 12 sits on the right. Row 13 wraps on the left.
Each lower list starts at message 18. Rows 15 and 18 sit on the right. Row 17 wraps on the left.
In Custom jump button, Hidden follows Reveal jump button. Visible replaces Hidden when the first message appears.
The small outlined Latest button sits at the bottom center with a downward arrow.
In Application-owned controls, Scroll to first precedes the outlined Jump to latest above the list.
At the end, Jump to latest is unavailable. The list has no floating arrow or scrollbar.

### Kit window at 1600 × 1200

![Loading earlier messages starts at the end of the history list.](../../../design/explorer-review/reference/states/kit-scroller-history.png)

![Both lower lists initially end with message 18.](../../../design/explorer-review/reference/states/kit-scroller-end.png)

![Reveal jump button changes only the custom list. Latest appears over that list.](../../../design/explorer-review/reference/states/kit-scroller-reveal.png)

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: MessageScroller in the component gallery

  Rule: Conversation reports the follow and scrolled-up states and offers Append, Prepend history and Scroll to unread

    Scenario: Open MessageScroller
      Given I have the component gallery open
      When I open MessageScroller
      Then Conversation reports the follow and scrolled-up states and offers Append, Prepend history and Scroll to unread
      And New Chat, Streaming responses, Loading earlier messages, Jumping to messages and Empty conversation follow
      And Custom jump button and Application-owned controls finish the page
      And the square Send control stays fully inside the chat with equal right and bottom insets

  Rule: New message 9 appears once at the bottom and the view follows it

    Scenario: Choose Append
      Given Conversation follows its latest message
      When I choose Append
      Then New message 9 appears once at the bottom and the view follows it

  Rule: Append while reading history. The same message stays at the same height and the unread marker stays before the original fifth message

    Scenario: Append while reading history
      Given an earlier message is at the top of the visible area
      When I append while reading history
      Then the same message stays at the same height and the unread marker stays before the original fifth message

  Rule: The first unread message becomes visible with its boundary

    Scenario: Choose Scroll to unread
      Given unread messages exist
      When I choose Scroll to unread
      Then the first unread message becomes visible with its boundary

  Rule: Earlier history 1 through Earlier history 5 precede the original first row at its unchanged height

    Scenario: Choose Prepend history
      Given an earlier message is visible
      When I choose Prepend history
      Then Earlier history 1 through Earlier history 5 precede the original first row at its unchanged height
      And the unread marker stays with the original fifth message
      And repeating after reset with half the first row clipped preserves its offset and the next row

  Rule: The typed message appears once with its surrounding spaces and the composer clears

    Scenario: Send a nonempty draft
      Given New Chat shows How can I help you today?
      When I send a nonempty draft
      Then the typed message appears once with its surrounding spaces and the composer clears
      And sending an empty or whitespace-only draft adds no row and preserves the draft

  Rule: The original messages and unread boundary return while Draft stays in the composer

    Scenario: Choose Reset conversation
      Given a conversation has additional messages and the composer contains Draft
      When I choose Reset conversation
      Then the original messages and unread boundary return while Draft stays in the composer
      And New Chat and How can I help you today? remain above the composer

  Rule: Preparing response… becomes The after 110 milliseconds and The virtual after another 110 milliseconds

    Scenario: Choose Stream response
      Given the stream is idle
      When I choose Stream response
      Then Preparing response… becomes The after 110 milliseconds and The virtual after another 110 milliseconds
      And Stop works while Stream response and Expand response stay disabled
      And Reset restores seven rows and cancels pending words

  Rule: The partial response stays visible and stops growing

    Scenario: Choose Stop
      Given a response is growing
      When I choose Stop
      Then the partial response stays visible and stops growing

  Rule: Choose Expand response. The same response gains height without duplication or a jump away from the current message

    Scenario: Choose Expand response
      Given the last row holds the stopped response The virtual list
      When I choose Expand response
      Then the same response gains height without duplication or a jump away from the current message

  Rule: Exactly five older messages precede the previous first message and the anchor stays still

    Scenario: Choose Load five earlier
      Given a saved message anchors the list
      When I choose Load five earlier
      Then exactly five older messages precede the previous first message and the anchor stays still

  Rule: The ninth entry in Jumping to messages comes into view without moving history or streaming

    Scenario: Choose Message 9
      Given I load five earlier rows in Loading earlier messages and choose First message in Jumping to messages
      When I choose Message 9
      Then the ninth entry in Jumping to messages comes into view without moving history or streaming

  Rule: The first message comes into view

    Scenario: Choose First message
      Given the middle is visible
      When I choose First message
      Then the first message comes into view

  Rule: The final message comes into view

    Scenario: Choose Latest
      Given the first message is visible
      When I choose Latest
      Then the final message comes into view

  Rule: A single message replaces Send a message to start the conversation and the action becomes Clear conversation

    Scenario: Choose Add first message
      Given No messages yet is visible
      When I choose Add first message
      Then a single message replaces Send a message to start the conversation and the action becomes Clear conversation

  Rule: Both empty-state lines and Add first message return

    Scenario: Choose Clear conversation
      Given the first message is visible
      When I choose Clear conversation
      Then both empty-state lines and Add first message return

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Page | A virtualized message list with tail following, unread navigation, and anchor preservation. |
        | Conversation | Scroll upward, append a row, jump to unread, or prepend history to exercise each behavior. |
        | Streaming responses | Append one assistant response, grow its text progressively, and remeasure only that row. |
        | Loading earlier messages | Prepend history without disturbing the currently visible message anchor. |
        | Jumping to messages | Applications resolve stable message IDs to their current row indices. |
        | Empty conversation | The application owns empty states and switches to a virtual list when data arrives. |
        | Custom jump button | Change the built-in button, transition, tooltip, list spacing, and row styles. |
        | Application-owned controls | Disable built-in chrome and place the jump action wherever the product needs it. |

  Rule: Draft appears once and the composer clears

    Scenario: Press its Send icon
      Given the composer contains Draft
      When I press its Send icon
      Then Draft appears once and the composer clears

  Rule: The growing end comes into view and the response follows new text

    Scenario: Activate the down arrow in Streaming responses
      Given a response grows while I read its earlier text
      When I activate the down arrow in Streaming responses
      Then the growing end comes into view and the response follows new text
      And the full-width bottom fade disappears at the end

  Rule: The earliest entry appears and Jump to latest becomes available without a built-in arrow or scrollbar

    Scenario: Choose Scroll to first
      Given Application-owned controls is visible
      When I choose Scroll to first
      Then the earliest entry appears and Jump to latest becomes available without a built-in arrow or scrollbar

  Rule: The first message comes into view and Hidden changes to Visible

    Scenario: Show the custom jump control
      Given Custom jump button reads Hidden at Conversation message 18
      When I choose Reveal jump button
      Then the first message comes into view and Hidden changes to Visible
      And a small outlined Latest button shows a downward arrow

  Rule: The tooltip reads “Return to the latest message”

    Scenario: Inspect the custom tooltip
      Given Custom jump button reads Visible
      When I hover over its Latest button
      Then the tooltip reads “Return to the latest message”

  Rule: Conversation message 18 appears and Visible changes to Hidden

    Scenario: Return only the custom list
      Given Custom jump button reads Visible and Application-owned controls shows its first message
      When I choose Latest in Custom jump button
      Then Conversation message 18 appears and Visible changes to Hidden
      And Application-owned controls stays at the first message

  Rule: Conversation message 18 appears and Jump to latest becomes unavailable

    Scenario: Restore the application list
      Given Jump to latest is available beside Scroll to first
      When I choose Jump to latest
      Then Conversation message 18 appears and Jump to latest becomes unavailable
      And the list has no internal jump button or scrollbar

  Rule: Earlier saved message 1 appears at the top

    Scenario: Identify the new oldest message
      Given I loaded five earlier messages once
      When I choose Scroll to oldest
      Then Earlier saved message 1 appears at the top
      And Earlier saved messages 2 through 5 follow in order before the original first message
```

<!-- gallery-cases-end -->

```gherkin
Feature: Return to the growing reply

  Rule: Streaming responses and Jumping to messages have separate reading positions

    Scenario: B3 — I choose the down arrow in Streaming responses
      Given I read earlier text while the response grows
      When I choose the down arrow in Streaming responses
      Then The newest text comes into view and the view follows the growing reply

    Scenario: B4 — I choose Message 9
      Given Jumping to messages shows the first entry
      When I choose Message 9
      Then The ninth entry appears without moving the view in Streaming responses
```

<a id="scenario-reference-1"></a>

### Kit reference – Streaming words extend the active reply

```gherkin
Rule: Streaming words extend the active reply
Scenario: Grow one reply as words arrive
  Given a reply has started streaming
  When the next words arrive
  Then the words extend the same reply with spaces between words
  And a wrapped line increases the height of that reply without covering the next item
```

<a id="scenario-reference-2"></a>

### Kit reference – The exact MessageScroller title opens streaming message examples

```gherkin
Rule: The exact MessageScroller title opens streaming message examples
Scenario: Choose MessageScroller among matching titles
  Given the sidebar search contains "message"
  When I choose the row named "MessageScroller"
  Then the highlighted row, heading and status name all read "MessageScroller"
  And the sidebar search still contains "message"
  And the body shows the MessageScroller example
```

<a id="scenario-reference-3"></a>

### Kit reference – Stopping the second stream preserves its partial response

```gherkin
Rule: Stopping the second stream preserves its partial response
Scenario: Stop a second response partway through
  Given one response is complete
  And the second response has several words
  When I choose Stop
  Then the second response keeps its current words
  And the first response stays complete
  And Stop becomes unavailable
  And Stream response and Expand response become available
```

## Scope

Use the [full gallery scenarios](#scenarios) for the remaining sections, values and interactions.

## Invariants

Streaming responses and Jumping to messages have separate reading positions.

## Kit sections and images

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Conversation | RotateCw sits at the right of New Chat with Reset conversation. The composer has a light ArrowUp on a dark round Send button at bottom right. |
| Scrolled up and Custom jump button | A foreground ArrowDown appears at bottom center when the jump control shows. Activate it to return to the end. The custom control retains ArrowDown and adds Latest and the tooltip Return to the latest message. |

### Light · Conversation, Streaming responses

[![Light · Conversation, Streaming responses](../../../design/explorer-review/reference/light/46-messagescroller.jpg)](../../../design/explorer-review/reference/light/46-messagescroller.jpg)

### Light · Loading earlier messages (continued), Jumping to messages, Empty conversation, Custom jump button (heading only)

[![Light · Loading earlier messages (continued), Jumping to messages, Empty conversation, Custom jump button (heading only)](../../../design/explorer-review/reference/light/46-messagescroller-page2.jpg)](../../../design/explorer-review/reference/light/46-messagescroller-page2.jpg)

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
| Conversation | Prepend history preserves the current row. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L446-L566) |
| Streaming responses | Stop ends growth of the same response. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L569-L632) |
| Loading earlier messages | Load five earlier adds five rows before the current message. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L635-L677) |
| Jumping to messages | Message 9 reveals the ninth message. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L680-L732) |
| Empty conversation | No previous conversation remains visible. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L735-L795) |
| Custom jump button | Latest returns to the newest reply. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L798-L848) |
| Application-owned controls | Scroll to first and Jump to latest reach opposite ends. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs#L851-L897) |

[Seven sections, measured positions and comparison gaps](../checks/04-acceptance/visuals.md)
