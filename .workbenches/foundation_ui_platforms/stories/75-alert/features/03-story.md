# Alert — Gallery acceptance

<!-- kit-reference-start -->
## Kit reference for Alert

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/alert_story.rs`.

Page title — **Alert**

Page description — “Communicate important status changes without interrupting the user's workflow.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Default | Title, icon, and rich text content. |
| Variants | Info, success, warning, and error states. |
| Banner | Full-width and closable alerts. |
| Custom icon | Custom icon and long content. |

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[Calendar](../../../design/kit-icons/calendar.svg) · [Info](../../../design/kit-icons/info.svg) · [CircleCheck](../../../design/kit-icons/circle-check.svg) · [TriangleAlert](../../../design/kit-icons/triangle-alert.svg) · [CircleX](../../../design/kit-icons/circle-x.svg) · [Close](../../../design/kit-icons/close.svg)

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/calendar.svg" width="24" height="24" alt="Calendar"> | Calendar | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/info.svg" width="24" height="24" alt="Info"> | Info | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/circle-check.svg" width="24" height="24" alt="CircleCheck"> | CircleCheck | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/triangle-alert.svg" width="24" height="24" alt="TriangleAlert"> | TriangleAlert | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/circle-x.svg" width="24" height="24" alt="CircleX"> | CircleX | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/close.svg" width="24" height="24" alt="Close"> | Close | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/03-alert.jpg](../../../design/explorer-review/reference/light/03-alert.jpg) | 1141 × 1399 | 243, 396, 488, 907, 999, 1289 |
| [light/03-alert-page2.jpg](../../../design/explorer-review/reference/light/03-alert-page2.jpg) | 1141 × 1399 | 220, 312, 731, 823, 1113, 1205, 1329 |
| [dark/03-alert.jpg](../../../design/explorer-review/reference/dark/03-alert.jpg) | 1141 × 1399 | 243, 396, 488, 907, 999, 1289 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 03-alert](../../../design/explorer-review/reference/light/03-alert.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Alert | 271 | 61 | 52 | 18 |
| Communicate important status changes without interrupting the user's workflow. | 272 | 100 | 583 | 15 |
| Default | 272 | 196 | 51 | 12 |
| Title, icon, and rich text content. | 271 | 219 | 179 | 11 |
| Your workspace is ready for the team. | 468 | 300 | 242 | 14 |
| Variants | 272 | 441 | 57 | 12 |
| Banner | 272 | 952 | 50 | 12 |
| Full-width and closable alerts. | 272 | 975 | 165 | 9 |
| Custom icon | 272 | 1334 | 89 | 12 |
| Custom icon and long content. | 272 | 1357 | 168 | 11 |

[Light · 03-alert-page2](../../../design/explorer-review/reference/light/03-alert-page2.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Alert | 271 | 61 | 52 | 18 |
| Communicate important status changes without interrupting the user's workflow. | 272 | 99 | 583 | 16 |
| Variants | 272 | 265 | 57 | 12 |
| The transfer is queued and usually settles within one business day. | 468 | 449 | 429 | 14 |
| Banner | 272 | 776 | 50 | 12 |
| Full-width and closable alerts. | 272 | 799 | 165 | 9 |
| Reporting is read-only while the nightly ledger closes. | 469 | 857 | 341 | 14 |
| Your API key expires in 6 days. Rotate it before August 19. | 468 | 1016 | 371 | 14 |
| Custom icon | 272 | 1157 | 89 | 13 |
| Custom icon and long content. | 272 | 1181 | 168 | 11 |
| Move one event or invite another owner before sending the agenda. | 469 | 1285 | 434 | 14 |

[Dark · 03-alert](../../../design/explorer-review/reference/dark/03-alert.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Alert | 271 | 61 | 52 | 18 |
| Communicate important status changes without interrupting the user's workflow. | 272 | 100 | 583 | 15 |
| Default | 272 | 196 | 51 | 12 |
| Title, icon, and rich text content. | 272 | 219 | 178 | 11 |
| Your workspace is ready for the team. | 468 | 300 | 242 | 14 |
| Variants | 272 | 441 | 57 | 12 |
| Info, success, warning, and error states. | 272 | 455 | 221 | 28 |
| Maintenance starts Friday at 22:00 UTC. | 469 | 545 | 259 | 14 |
| The transfer is queued and usually settles within one business day. | 468 | 625 | 429 | 14 |
| Ask them to generate a fresh set in Security settings. | 468 | 697 | 341 | 29 |
| Unable to process your payment. | 469 | 762 | 220 | 14 |
| Please verify your billing information and try again. | 469 | 785 | 324 | 14 |
| Banner | 272 | 952 | 50 | 12 |
| Full-width and closable alerts. | 272 | 975 | 165 | 9 |
| Reporting is read-only while the nightly ledger closes. | 469 | 1033 | 345 | 14 |
| Custom icon | 272 | 1334 | 89 | 12 |
| Custom icon and long content. | 272 | 1357 | 168 | 11 |

</details>

### Dismiss only the ledger banner

The five full-width messages concern the ledger, desktop update, import, key expiry and disconnected updates. Keep their order.

```gherkin
Rule: Dismissing the ledger alert preserves the other banners
Scenario: Dismiss only the ledger banner
  Given the first banner says "Reporting is read-only while the nightly ledger closes."
  When I close that banner
  Then the update message becomes the first banner
  And the success message still reports 1,284 records
  And the expiry warning and disconnected message stay below it
```

### Open Alert from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/03-alert.jpg)

The desktop sidebar places **Alert** at position 3, counting Introduction as the first page.
The filter `alert` returns Alert, AlertDialog in that order. Initially it opens Alert.

```gherkin
Rule: The exact Alert title opens the banner examples
Scenario: Choose Alert among matching titles
  Given the sidebar search contains "alert"
  When I choose the row named "Alert"
  Then the highlighted row, heading and status name all read "Alert"
  And the sidebar search still contains "alert"
  And the body shows the Alert example
```

### Live Kit observation on Mac

The first title reads “Workspace settings saved”. The next alert reports “Maintenance starts Friday at 22:00 UTC.” and exposes Close.

### Text by example and state

| Example or state | Exact Kit text |
| --- | --- |
| Custom icon, title | Two events overlap by 30 minutes |

<!-- kit-reference-end -->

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
