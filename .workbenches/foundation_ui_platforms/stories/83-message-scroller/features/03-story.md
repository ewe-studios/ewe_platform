# MessageScroller — Gallery acceptance

## Context

Kit registers `MessageScrollerStory` for this component. Use Streaming responses and Jumping to messages as the visual reference. These scenarios describe proposed Foundation outcomes.

## Actions

Stream response is running while I read Message 9. I choose Latest. Check that the view follows the growing response at the end.

## Scope

The gallery connects the example to user input. It leaves the application data under application control.

## Laws

- L1. I choose Latest. The view follows the growing response at the end.
- L2. When another part arrives before I choose Latest, the view stays on message nine.

## Invariants

- I1. Only a request to follow can move a reader away from an earlier row.

## Scenarios

```gherkin
Feature: MessageScroller — Gallery acceptance
  Rule: Only a request to follow can move a reader away from an earlier row
    Scenario: Read earlier replies during a stream
      Given Stream response is running while I read Message 9
      When I choose Latest
      Then the view follows the growing response at the end

    Scenario: I am reading message nine during a stream
      Given I am reading message nine during a stream
      When another part arrives before I choose Latest
      Then the view stays on message nine
```

## Verification

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/03-story.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[light 46-messagescroller-page2](../../../design/explorer-review/reference/light/46-messagescroller-page2.jpg) · [light 46-messagescroller](../../../design/explorer-review/reference/light/46-messagescroller.jpg)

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
| Panel-level audit | Check the initial state after resetting the panel. I selected two words in the input by touch. I choose Copy. The clipboard receives the final two words once. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs) |
