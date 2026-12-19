# Attachment — Gallery acceptance

<!-- kit-reference-start -->
## Kit reference for Attachment

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/attachment_story.rs`.

Page title — **Attachment**

Page description — “Composable file and media attachments with lifecycle states and actions.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Composer | Image tiles and file chips in a scrolling row, with the built-in remove, retry, progress and tooltip controls. Hover a card for its remove control. |
| Lifecycle | The states the composer row does not show: pending, an upload without a known percentage, processing with a custom shimmer, and a completed file. |
| Preview card | A vertical card puts the preview above the metadata; actions sit over its upper trailing corner and stay clickable above the whole-card click. |
| Sizes | One geometry scale per named size: card, media box and type move together. |
| Custom style | Every public part takes style refinements, and an overlay is painted above the preview and any status scrim. |

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[FileText](../../../design/kit-icons/file-text.svg) · [CircleCheck](../../../design/kit-icons/circle-check.svg) · [Play](../../../design/kit-icons/play.svg)

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/file-text.svg" width="24" height="24" alt="FileText"> | FileText | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/circle-check.svg" width="24" height="24" alt="CircleCheck"> | CircleCheck | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/play.svg" width="24" height="24" alt="Play"> | Play | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/close.svg" width="24" height="24" alt="Close"> | Close | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/refresh-cw.svg" width="24" height="24" alt="RefreshCw"> | RefreshCw | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/ban.svg" width="24" height="24" alt="Ban"> | Ban | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/05-attachment.jpg](../../../design/explorer-review/reference/light/05-attachment.jpg) | 1141 × 1399 | 203, 306, 413, 718, 810, 1006, 1098 |
| [light/05-attachment-page2.jpg](../../../design/explorer-review/reference/light/05-attachment-page2.jpg) | 1141 × 1399 | 399, 491, 687, 779, 1080, 1172, 1329 |
| [dark/05-attachment.jpg](../../../design/explorer-review/reference/dark/05-attachment.jpg) | 1141 × 1399 | 203, 306, 413, 718, 810, 1006, 1098 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 05-attachment](../../../design/explorer-review/reference/light/05-attachment.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Attachment | 271 | 61 | 128 | 18 |
| Composable file and media attachments with lifecycle states and actions. | 272 | 99 | 528 | 16 |
| Composer | 272 | 156 | 74 | 15 |
| Image tiles and file chips in a scrolling row, with the built-in remove, retry, progress and tooltip controls. Hover a card for its remove control. | 272 | 179 | 782 | 11 |
| Q3 statement.pdf | 712 | 244 | 106 | 12 |
| Lifecycle | 272 | 351 | 63 | 15 |
| file. | 271 | 389 | 17 | 9 |
| meeting-notes.pdf | 637 | 450 | 112 | 13 |
| Ready to upload | 637 | 468 | 90 | 11 |
| design-assets.zip | 636 | 524 | 107 | 13 |
| Uploading | 637 | 542 | 56 | 11 |
| transcript.pdf | 639 | 592 | 82 | 13 |
| Processing document | 640 | 610 | 121 | 11 |
| published-report.pdf | 640 | 660 | 125 | 13 |
| Preview card | 272 | 763 | 91 | 12 |
| Sizes | 272 | 1051 | 37 | 12 |
| One geometry scale per named size: card, media box and type move together. | 272 | 1074 | 437 | 11 |
| medium.pdf | 637 | 1217 | 71 | 12 |
| small.csv | 643 | 1288 | 51 | 9 |

[Light · 05-attachment-page2](../../../design/explorer-review/reference/light/05-attachment-page2.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Attachment | 271 | 61 | 128 | 18 |
| Composable file and media attachments with lifecycle states and actions. | 272 | 99 | 528 | 16 |
| Ready to upload | 637 | 149 | 90 | 11 |
| design-assets.zip | 636 | 205 | 107 | 13 |
| Uploading | 637 | 223 | 56 | 11 |
| transcript.pdf | 639 | 273 | 82 | 13 |
| Processing document | 640 | 291 | 121 | 11 |
| published-report.pdf | 640 | 341 | 125 | 13 |
| Preview card | 272 | 443 | 91 | 13 |
| Sizes | 272 | 732 | 37 | 12 |
| One geometry scale per named size: card, media box and type move together. | 272 | 755 | 437 | 11 |
| medium.pdf | 637 | 898 | 71 | 12 |
| small.csv | 643 | 969 | 51 | 9 |
| xsmall.txt | 646 | 1033 | 50 | 8 |
| Custom style | 272 | 1125 | 93 | 15 |
| Every public part takes style refinements, and an overlay is painted above the preview and any status scrim. | 272 | 1148 | 602 | 11 |

[Dark · 05-attachment](../../../design/explorer-review/reference/dark/05-attachment.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Attachment | 271 | 61 | 128 | 18 |
| Composable file and media attachments with lifecycle states and actions. | 272 | 100 | 528 | 15 |
| Image tiles and file chips in a scrolling row, with the built-in remove, retry, progress and tooltip controls. Hover a card for its remove control. | 272 | 179 | 782 | 11 |
| Q3 statement.pdf | 712 | 244 | 106 | 12 |
| Lifecycle | 272 | 351 | 63 | 15 |
| The states the composer row does not show: pending, an upload without a known percentage, processing with a custom shimmer, and a completed | 272 | 374 | 831 | 11 |
| file. | 271 | 389 | 16 | 9 |
| meeting-notes.pdf | 637 | 450 | 112 | 12 |
| Ready to upload | 637 | 468 | 90 | 11 |
| design-assets.zip | 636 | 524 | 107 | 12 |
| Uploading | 637 | 542 | 56 | 11 |
| transcript.pdf | 639 | 592 | 83 | 12 |
| Processing document | 640 | 610 | 121 | 11 |
| published-report.pdf | 640 | 660 | 126 | 12 |
| Preview card | 272 | 763 | 91 | 12 |
| A vertical card puts the preview above the metadata; actions sit over its upper trailing corner and stay clickable above the whole-card click. | 268 | 777 | 786 | 28 |
| Sizes | 272 | 1051 | 37 | 12 |
| One geometry scale per named size: card, media box and type move together. | 272 | 1074 | 437 | 11 |
| medium.pdf | 637 | 1217 | 72 | 12 |

</details>

### Retry only the failed composer image

The failed image says “Network error · Click to retry”. The rejected image says “Image exceeds 20 MB limit · Remove to send”.
Keep both states distinct from the uploading placeholder. The document retry reports “Retrying Q3 statement.pdf…”.

```gherkin
Rule: Retry targets the failed image in the composer
Scenario: Retry only the failed composer image
  Given the failed image and document are visible
  When I activate the image retry
  Then I see "Retrying photo.png…"
  And the document keeps its own retry action
```

### Open Attachment from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/05-attachment.jpg)

The desktop sidebar places **Attachment** at position 5, counting Introduction as the first page.
Searching for `attachment` leaves only **Attachment**. Keep the heading and status name equal to the selected row.

### Reveal hidden attachments at either edge

The composer fades an edge only when that side hides more attachments. Each fade takes 200 milliseconds to appear or disappear.
At the start of an overflowing row, only the far edge fades. When all attachments fit, neither edge fades.

Kit sources under `crates` — `story/src/stories/attachment_story.rs`, `component/src/attachment.rs`.

### Live Kit observation on Mac

The two transferring examples each report 62 percent. The failed document exposes a Retry link as well as a Retry button.

### Symbols by state

Use [Close](../../../design/kit-icons/close.svg) for Remove and [RefreshCw](../../../design/kit-icons/refresh-cw.svg) for Retry. The default unavailable attachment mark is [Ban](../../../design/kit-icons/ban.svg). Keep the retry and removal targets separate.

Kit source under `crates/component/src` — `attachment.rs`.

### Text by example and state

| Example or state | Exact Kit text |
| --- | --- |
| Composer, oversized file hint | Max file size is 20 MB · Remove to send |


### Preview card and child action

Scalable Vector Graphics (SVG) identifies the preview format. The caption reads “SVG · 1280 × 720”.

```gherkin
Rule: A preview surface and its overlay action respond independently
Scenario: Activate the preview surface
  Given the preview shows sdk-preview.svg
  When I press the picture away from Open
  Then the notification reads "Opening sdk-preview.svg…"

Scenario: Use the action over the picture
  Given the same preview has Open at its upper trailing corner
  When I press Open
  Then the notification reads "Opened sdk-preview.svg"
  And the surface does not issue a second notification
```

<!-- kit-reference-end -->

## Context

Kit registers `AttachmentStory` for this component. Compare all five sections. These scenarios describe proposed Foundation outcomes.

## Actions

Retry a failed upload. Inspect the removal control on a completed image.

## Scope

The eight Composer samples show fixed states. This example shows no editable draft.

## Laws

- L1. Retry identifies the chosen item in a notification.
- L2. Remove leaves the sample in place.

## Invariants

- I1. The eight samples retain their order and state.

## Scenarios

```gherkin
Feature: Attachment gallery
  Rule: Each action identifies its own example
    Scenario: Retry the failed image
      Given the third image shows a network error
      When I choose Retry on that image
      Then the notification reads “Retrying photo.png…”
      And the same eight samples remain in order

    Scenario: Inspect the removal example
      Given the first image shows its close cross
      When I activate Remove
      Then all eight samples remain and no retry message appears
```

## Kit sections and images

[Section measurements and visual checks](../checks/04-acceptance/visuals.md)

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Composer and Preview card | Composer hover reveals Close. Preview has Open only. Failure uses Ban and destructive RefreshCw for retry. Actions take precedence over card clicks. |
| Lifecycle and Sizes | FileText marks files in the leading media box. Success-colored CircleCheck marks the completed report. Progress or shimmer marks work in progress. |
| Custom style | Primary-colored FileText marks custom-theme.json. A foreground Play overlays the preview. |

### Light · Composer, Lifecycle, Preview card, Sizes

[![Light · Composer, Lifecycle, Preview card, Sizes](../../../design/explorer-review/reference/light/05-attachment.jpg)](../../../design/explorer-review/reference/light/05-attachment.jpg)

### Light · Lifecycle tail, Preview card, Sizes, Custom style

[![Light · Lifecycle tail, Preview card, Sizes, Custom style](../../../design/explorer-review/reference/light/05-attachment-page2.jpg)](../../../design/explorer-review/reference/light/05-attachment-page2.jpg)

### Dark · Composer, Lifecycle, Preview card, Sizes

[![Dark · Composer, Lifecycle, Preview card, Sizes](../../../design/explorer-review/reference/dark/05-attachment.jpg)](../../../design/explorer-review/reference/dark/05-attachment.jpg)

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
| Composer | A failed photo offers Retry while a rejected one only offers removal. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/attachment_story.rs#L84-L145) |
| Lifecycle | The completed report shows a green check beside Uploaded · 1.8 MB. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/attachment_story.rs#L148-L199) |
| Preview card | Open targets the file in the preview. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/attachment_story.rs#L202-L232) |
| Sizes | Read large.pdf, medium.pdf, small.csv and xsmall.txt in order. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/attachment_story.rs#L235-L257) |
| Custom style | Play overlays the image below the full-width accent file. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/attachment_story.rs#L260-L298) |
