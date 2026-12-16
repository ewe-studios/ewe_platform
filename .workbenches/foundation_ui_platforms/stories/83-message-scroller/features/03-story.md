# MessageScroller — Gallery acceptance

## Context

Kit registers `MessageScrollerStory` for this component. Use Streaming responses and Jumping to messages as the visual reference. These scenarios describe proposed Foundation outcomes.

## Actions

I read earlier text in Streaming responses while the reply grows. I use the down arrow in Streaming responses. Check that the view follows the growing response at the end.

## Scope

The gallery connects the example to user input. It leaves the application data under application control.

## Laws

- L1. I use the down arrow in Streaming responses. The view follows the growing response at the end.
- L2. When another part arrives before I use the down arrow in Streaming responses, the same line stays in view.

## Invariants

- I1. Only a request to follow can move a reader away from an earlier row.

## Scenarios

```gherkin
Feature: MessageScroller — Gallery acceptance
  Rule: Only a request to follow can move a reader away from an earlier row
    Scenario: Read earlier replies during a stream
      Given I read earlier text in Streaming responses while the reply grows
      When I use the down arrow in Streaming responses
      Then the view follows the growing response at the end

    Scenario: I am reading an earlier line of the response
      Given I am reading an earlier line of the response
      When another part arrives before I use the down arrow in Streaming responses
      Then the same line stays in view
```

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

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
