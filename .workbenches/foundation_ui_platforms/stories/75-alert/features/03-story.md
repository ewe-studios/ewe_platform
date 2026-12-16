# Alert — Gallery acceptance

## Context

Kit registers `AlertStory` for this component. Compare all four sections in order. Medium starts checked.

## Actions

The reporting and desktop update banners appear together. I close the read-only reporting banner. Check that the reporting banner disappears and the desktop update notice remains.

## Scope

The gallery connects the example to user input. It leaves the application data under application control.

## Laws

- L1. I close the read-only reporting banner. The reporting banner disappears and the desktop update notice remains.
- L2. When I close Scheduled maintenance, maintenance stays visible and the current banners keep their order.
- L3. Size changes padding on every visible alert. It preserves each message and symbol.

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

    Scenario: Close the maintenance example
      Given the banner has already closed
      When I close Scheduled maintenance
      Then maintenance stays visible and the four remaining banners keep their order
```

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Default and Variants | Use leading Info for neutral and information, CircleCheck for success, TriangleAlert for warning and CircleX for error. Match each alert foreground. Scheduled maintenance has trailing Close. |
| Banner and Custom icon | The read-only banner has trailing Close. Repeat the status symbols on banners. Calendar replaces the usual leading symbol for overlapping events. |

### Light · Default, Variants, Banner, Custom icon heading and description

[![Light · Default, Variants, Banner, Custom icon heading and description](../../../design/explorer-review/reference/light/03-alert.jpg)](../../../design/explorer-review/reference/light/03-alert.jpg)

### Light · Default list tail, Variants, Banner, Custom icon including overlap details

[![Light · Default list tail, Variants, Banner, Custom icon including overlap details](../../../design/explorer-review/reference/light/03-alert-page2.jpg)](../../../design/explorer-review/reference/light/03-alert-page2.jpg)

### Dark · Default, Variants, Banner, Custom icon heading and description

[![Dark · Default, Variants, Banner, Custom icon heading and description](../../../design/explorer-review/reference/dark/03-alert.jpg)](../../../design/explorer-review/reference/dark/03-alert.jpg)

<!-- end Kit sections -->

## Verification

Run the same example in Local and signed Server modes. Compare the complete visible result and available actions.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/03-story.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[Kit visual references](../research/01-source.md#reference-images)

## Named acceptance checks

Open each section in both delivery modes. Exercise its named controls and record the actual result beside the expected observation.
Keep a capture for each layout. The source links identify examples only.

| Section | Expected observation | Source |
| --- | --- | --- |
| Default | Workspace settings saved uses the selected size. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_story.rs#L65-L79) |
| Variants | The payment error differs from Transfer submitted. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_story.rs#L82-L126) |
| Banner | Closing the reporting notice leaves the update visible. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_story.rs#L129-L181) |
| Custom icon | The calendar accompanies the neutral overlap notice. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/alert_story.rs#L184-L196) |

[Measured Kit layouts and exact section content](../checks/04-acceptance/visuals.md)
