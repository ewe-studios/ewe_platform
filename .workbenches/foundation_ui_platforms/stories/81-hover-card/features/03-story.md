# HoverCard — Gallery acceptance

## Context

Kit registers `HoverCardStory` for this component. Use Long Content and Timing as the visual reference. These scenarios describe proposed Foundation outcomes.

## Actions

Hover for documentation opened a card above the page. I scroll inside the card. Check that I can read the remaining documentation without moving the parent page.

## Scope

The gallery connects the example to user input. It leaves the application data under application control.

## Laws

- L1. I scroll inside the card. I can read the remaining documentation without moving the parent page.
- L2. When I leave a slow trigger before its opening delay expires, no card appears after the delay.

## Invariants

- I1. The card owns its own scroll position.

## Scenarios

```gherkin
Feature: HoverCard — Gallery acceptance
  Rule: The card owns its own scroll position
    Scenario: Read a long preview
      Given Hover for documentation opened a card above the page
      When I scroll inside the card
      Then I can read the remaining documentation without moving the parent page

    Scenario: The slow trigger is idle
      Given the slow trigger is idle
      When I leave a slow trigger before its opening delay expires
      Then no card appears after the delay
```

## Verification

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/03-story.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[light 33-hovercard](../../../design/explorer-review/reference/light/33-hovercard.jpg)

## Named acceptance checks

Open each section in both delivery modes. Exercise its named controls and record the actual result beside the expected observation.
Keep a capture for each layout. The source links identify examples only.

| Section | Expected observation | Source |
| --- | --- | --- |
| Default | The pointer can enter the open card. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/hover_card_story.rs#L42-L71) |
| Rich Content | The avatar and account name describe the same profile. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/hover_card_story.rs#L75-L112) |
| Long Content | The final line scrolls independently of the page. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/hover_card_story.rs#L122-L189) |
| Timing | The fast card opens before the slow card for equal dwell time. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/hover_card_story.rs#L194-L214) |
| Position | Each corner aligns with its named trigger. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/hover_card_story.rs#L219-L272) |
| Panel-level audit | Check the initial state after resetting the panel. I selected two words in the input by touch. I choose Copy. The clipboard receives the final two words once. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/hover_card_story.rs) |
