# Alert — Gallery acceptance

## Context

Kit registers `AlertStory` for this component. Use Banner as the visual reference. These scenarios describe proposed Foundation outcomes.

## Actions

The reporting and desktop update banners appear together. I close the read-only reporting banner. Check that the reporting banner disappears and the desktop update notice remains.

## Scope

The gallery connects the example to user input. It leaves the application data under application control.

## Laws

- L1. I close the read-only reporting banner. The reporting banner disappears and the desktop update notice remains.
- L2. When I try to close the absent banner again, the close count stays at one.

## Invariants

- I1. Each close action affects only its own banner.

## Scenarios

```gherkin
Feature: Alert — Gallery acceptance
  Rule: Each close action affects only its own banner
    Scenario: Dismiss a banner
      Given the reporting and desktop update banners appear together
      When I close the read-only reporting banner
      Then the reporting banner disappears and the desktop update notice remains

    Scenario: The banner has already closed
      Given the banner has already closed
      When I try to close the absent banner again
      Then the close count stays at one
```

## Verification

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/03-story.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[dark 03-alert](../../../design/explorer-review/reference/dark/03-alert.jpg) · [light 03-alert-page2](../../../design/explorer-review/reference/light/03-alert-page2.jpg) · [light 03-alert](../../../design/explorer-review/reference/light/03-alert.jpg)

## Named acceptance checks

Open each section in both delivery modes. Exercise its named controls and record the actual result beside the expected observation.
Keep a capture for each layout. The source links identify examples only.

| Section | Expected observation | Source |
| --- | --- | --- |
| Default | Workspace settings saved uses the selected size. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_story.rs#L65-L79) |
| Variants | The payment error differs from Transfer submitted. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_story.rs#L82-L126) |
| Banner | Closing the reporting notice leaves the update visible. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_story.rs#L129-L181) |
| Custom icon | The calendar accompanies the overlap warning. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_story.rs#L184-L196) |
| Panel-level audit | Check the initial state after resetting the panel. I selected two words in the input by touch. I choose Copy. The clipboard receives the final two words once. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_story.rs) |
