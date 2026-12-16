# Attachment — Gallery acceptance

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
