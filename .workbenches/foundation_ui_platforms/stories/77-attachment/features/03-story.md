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
| Composer | Image tiles and file chips in a scrolling row, with the built-in remove,                          retry, progress and tooltip controls. Hover a card for its remove control. |
| Lifecycle | The states the composer row does not show: pending, an upload without a                          known percentage, processing with a custom shimmer, and a completed file. |
| Preview card | A vertical card puts the preview above the metadata; actions sit over its                          upper trailing corner and stay clickable above the whole-card click. |
| Sizes | One geometry scale per named size: card, media box and type move together. |
| Custom style | Every public part takes style refinements, and an overlay is painted above                          the preview and any status scrim. |

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[FileText](../../../design/kit-icons/file-text.svg) · [CircleCheck](../../../design/kit-icons/circle-check.svg) · [Play](../../../design/kit-icons/play.svg)

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/05-attachment.jpg](../../../design/explorer-review/reference/light/05-attachment.jpg) | 1141 × 1399 | 203, 306, 413, 718, 810, 1006, 1098 |
| [light/05-attachment-page2.jpg](../../../design/explorer-review/reference/light/05-attachment-page2.jpg) | 1141 × 1399 | 399, 491, 687, 779, 1080, 1172, 1329 |
| [dark/05-attachment.jpg](../../../design/explorer-review/reference/dark/05-attachment.jpg) | 1141 × 1399 | 203, 306, 413, 718, 810, 1006, 1098 |

### Retry only the failed composer image

The failed image says “Network error · Click to retry”. The rejected image says “Image exceeds 20 MB limit · Remove to send”.
Keep both states distinct from the uploading placeholder. The document retry reports “Retrying Q3 statement.pdf…”.

```gherkin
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
