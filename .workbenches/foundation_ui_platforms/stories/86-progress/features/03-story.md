# Progress — Gallery acceptance

<!-- kit-reference-start -->
## Kit reference for Progress

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/progress_story.rs`.

Page title — **Progress**

Page description — “Show task completion with determinate or loading indicators.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Upload | Pair progress with a clear label, value, and status. |
| Circular | Use a compact radial indicator for focused tasks. |

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[Play](../../../design/kit-icons/play.svg)

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/play.svg" width="24" height="24" alt="Play"> | Play | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/53-progress.jpg](../../../design/explorer-review/reference/light/53-progress.jpg) | 1141 × 1399 | 239, 383, 471, 616 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 53-progress](../../../design/explorer-review/reference/light/53-progress.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Progress | 272 | 62 | 95 | 22 |
| Show task completion with determinate or loading indicators. | 272 | 100 | 440 | 15 |
| Upload | 272 | 192 | 50 | 15 |
| Pair progress with a clear label, value, and status. | 272 | 215 | 274 | 11 |
| Uploading design-assets.zip | 516 | 279 | 205 | 16 |
| 24.8 MB of 96 MB | 516 | 336 | 101 | 9 |
| About 1 min left | 792 | 336 | 88 | 9 |
| Circular | 272 | 424 | 55 | 12 |
| Use a compact radial indicator for focused tasks. | 272 | 447 | 272 | 11 |
| Scanning components and dependencies. | 612 | 553 | 265 | 14 |

</details>

### Replay a determinate upload

Start at 25% with Loading off. The value menu offers 0%, 25%, 75% and 100%. Mark the matching preset.
The Play triangle restarts the value at zero. Add two percentage points every 15 milliseconds. Stop after 50 increments.

```gherkin
Rule: A determinate upload can replay its progress
Scenario: Replay a determinate upload
  Given I choose 75% with Loading off
  When I press Play
  Then the upload restarts from zero
  And the progress indicators advance together to 100%
  And the value stays at 100% after completion
```

### Open Progress from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/53-progress.jpg)

The desktop sidebar places **Progress** at position 53, counting Introduction as the first page.
Searching for `progress` leaves only **Progress**. Keep the heading and status name equal to the selected row.

### Follow the loading sweep

Loading repeats a one-second sweep. The leading edge advances first. The trailing edge starts to catch up halfway through the cycle.
The linear sweep follows the reading direction. The circular sweep grows and then contracts around the same center.
Keep the loading sweep distinct from Play, which changes the actual percentage.

Kit sources under `crates` — `component/src/progress/progress.rs`, `component/src/progress/progress_circle.rs`.

### Live Kit observation on Mac

The controls start at Size: Medium and Value: 25%, followed by Options. Both progress indicators report 25.


### Text by example and state

| Example or state | Exact Kit text |
| --- | --- |
| Circular, status | Analyzing project |

<!-- kit-reference-end -->

## Context

Kit registers `ProgressStory` for this example. See the [source record](../research/01-source.md).

The bar and circle share the value and loading state. The gallery offers no cancellation action.

## Scenarios

```gherkin
Feature: Compare upload and analysis progress

  Rule: The bar and circle share the value and loading state. The gallery offers no cancellation action

    Scenario: B3 — I press Play
      Given Loading is off and Value shows 75%
      When I press Play
      Then Both indicators restart at zero and advance in two percentage point steps to 100%

    Scenario: B4 — I enable Loading
      Given The two indicators show 25%
      When I enable Loading
      Then Both indicators animate and the status labels read “Calculating…” and “Preparing analysis…”
```

## Scope

Use the [full gallery scenarios](../checks/04-acceptance/gallery.feature) for the remaining sections, values and interactions.

## Invariants

The bar and circle share the value and loading state. The gallery offers no cancellation action.

## Kit sections and images

[Page and toolbar](../checks/04-acceptance/visuals.md#page-and-toolbar) · [Upload](../checks/04-acceptance/visuals.md#upload) · [Circular](../checks/04-acceptance/visuals.md#circular)

Open at Medium and 25% with Loading off. Use all fourteen gallery cases in both modes.
The two scenarios above summarize Play and Loading.

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Header | Play appears after Options as an outlined triangle. Activate it to reset progress to zero and advance to 100 percent. Check marks the matching Value preset and the enabled Loading option. |
| Upload and Circular | The bar and ring display the same percentage. Loading hides the center number. Upload keeps the percentage and transfer amount. |

### Light · Upload, Circular

[![Light · Upload, Circular](../../../design/explorer-review/reference/light/53-progress.jpg)](../../../design/explorer-review/reference/light/53-progress.jpg)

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
| Upload | The bar tracks the reported upload value. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/progress_story.rs#L150-L194) |
| Circular | The circle exposes the same percentage as the bar. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/progress_story.rs#L195-L239) |
| Toolbar and catalog | Play advances the value without changing the selected size. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/progress_story.rs#L44-L149) |
