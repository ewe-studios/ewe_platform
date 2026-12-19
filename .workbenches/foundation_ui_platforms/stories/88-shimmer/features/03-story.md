# Shimmer — Gallery acceptance

<!-- kit-reference-start -->
## Kit reference for Shimmer

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/shimmer_story.rs`.

Page title — **Shimmer**

Page description — “Reusable, theme-aware text loading effects with composable timing and appearance.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Default | A readable, theme-aware highlight crosses the existing text. |
| Color | Highlight colors come from semantic theme roles. |
| Duration | Each duration controls one complete sweep. |
| Spread | Spread is a relative or absolute highlight half-width. |
| Direction | Reverse changes movement without replacing text or layout. |
| Play once | A stable explicit identity controls one-shot playback and replay. |
| Reusable style | One ShimmerStyle can be shared by independent status labels. |
| Typography and wrapping | Text inherits typography, color, and the surrounding layout. |
| Marker | Marker applies the same reusable style to its text content. |
| Attachment | An uploading or processing title can share its loading style. |

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/65-shimmer.jpg](../../../design/explorer-review/reference/light/65-shimmer.jpg) | 1141 × 1399 | 203, 296, 388, 515, 607, 734, 826, 987, 1079, 1172, 1264, 1367 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 65-shimmer](../../../design/explorer-review/reference/light/65-shimmer.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Shimmer | 272 | 61 | 97 | 18 |
| Default | 272 | 156 | 51 | 12 |
| Thinking... | 660 | 226 | 74 | 16 |
| Color | 272 | 341 | 38 | 12 |
| Highlight colors come from semantic theme roles. | 272 | 364 | 276 | 11 |
| Primary highlight | 637 | 445 | 121 | 16 |
| Success highlight | 635 | 479 | 127 | 16 |
| Duration | 272 | 560 | 60 | 12 |
| Each duration controls one complete sweep. | 272 | 583 | 249 | 11 |
| Spread | 272 | 779 | 50 | 15 |
| Direction | 272 | 1031 | 64 | 13 |
| Reverse changes movement without replacing text or layout. | 272 | 1055 | 336 | 11 |
| Play once | 272 | 1217 | 69 | 15 |
| A stable explicit identity controls one-shot playback and replay. | 271 | 1240 | 355 | 11 |
| A single sweep completes and then stops | 547 | 1287 | 300 | 16 |
| Replay | 677 | 1329 | 42 | 14 |

</details>

### Keep text fixed while highlights move

Relative half-widths are 0.12, 0.30 and 0.60. The fixed band uses 48 pixels. The custom style combines a three-second sweep with 0.42.

```gherkin
Rule: Shimmer moves across stationary text
Scenario: Keep text fixed while highlights move
  Given Quick, Default and Relaxed start a sweep together
  When four seconds elapse
  Then Quick completes four sweeps, Default completes two and Relaxed completes one
  And the letters keep the same positions and remain legible
```

### Open Shimmer from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/65-shimmer.jpg)

The desktop sidebar places **Shimmer** at position 65, counting Introduction as the first page.
Searching for `shimmer` leaves only **Shimmer**. Keep the heading and status name equal to the selected row.

### Live Kit observation on Mac

Replay is the only named action in the example area. Keep it distinct from the moving highlights.


### Text by example and state

| Example or state | Exact Kit text |
| --- | --- |
| Marker, loading text | Generating an answer… |


### Follow each moving label in reading order

Use these strings from Kit `shimmer_story.rs`. The centered dots and ellipses belong to the text.

| Section | Lines from top to bottom |
| --- | --- |
| Default | Thinking…<br>Searching the current project… |
| Color | Automatic theme-aware highlight<br>Primary highlight<br>Success highlight |
| Duration | Quick sweep · 1 second<br>Default sweep · 2 seconds<br>Relaxed sweep · 4 seconds |
| Spread | Narrow highlight · 0.12<br>Default highlight · 0.30<br>Wide highlight · 0.60<br>Fixed highlight · 48px |
| Direction | Forward · left to right<br>Reverse · right to left |
| Play once | A single sweep completes and then stops |
| Reusable style | Analyzing source files…<br>Preparing a response… |
| Typography and wrapping | Compact supporting status<br>Prominent status<br>Long loading messages remain readable as the surrounding region becomes narrower. |
| Marker | Generating an answer… |
| Attachment | meeting-transcript.pdf<br>Extracting key discussion points |

```gherkin
Rule: Shimmer examples distinguish cycle speeds and support restart
Scenario: Compare sweep counts over one slow cycle
  Given all three Duration labels start together with motion enabled
  When four seconds elapse without interruption
  Then Quick completes four sweeps
  And Default completes two sweeps
  And Relaxed completes one sweep

Scenario: Restart the stopped example
  Given A single sweep completes and then stops has finished
  When I choose Replay
  Then only that example restarts for one sweep
  And its text stays in place when the highlight stops
```

The two Reusable style lines share a three-second duration, primary highlight and spread of 0.42.


### Compare the last four examples

At 728 points wide, hide the sidebar. Read the two shared status lines in order.
Center “Analyzing source files…” above “Preparing a response…”.
The long message wraps after “the”. Its second line reads “surrounding region becomes narrower.”
Keep “Generating an answer…” at the left. Center the attachment beneath its own heading.
Place “Extracting key discussion points” below “meeting-transcript.pdf” inside the same tile.
The Marker label and the file title use the same three-second sweep as the two shared labels.
The description below the file title stays still. Replay controls only the Play once example.
A still frame records placement only.

![Replay sits below the single sweep and above the two shared labels.](../../../design/explorer-review/reference/states/65-shimmer-replay.jpg)

![Typography, left aligned Marker and centered Attachment follow the shared labels.](../../../design/explorer-review/reference/states/65-shimmer-detail.jpg)

<!-- kit-reference-end -->

## Context

Kit registers `ShimmerStory` for this component. Use Play once and Typography and wrapping as the visual reference. These scenarios describe proposed Foundation outcomes.

## Actions

The first sweep has stopped. I choose Replay in Play once. Check that the highlight crosses the same label exactly once.

## Scope

The gallery connects the example to user input. It leaves the application data under application control.

## Laws

- L1. I choose Replay in Play once. The highlight crosses the same label exactly once.
- L2. When I request replay with reduced motion enabled, the label stays visible without movement.

## Invariants

- I1. Animation never replaces the label text.

## Scenarios

```gherkin
Feature: Shimmer — Gallery acceptance
  Rule: Animation never replaces the label text
    Scenario: Replay a single sweep
      Given the first sweep has stopped
      When I choose Replay in Play once
      Then the highlight crosses the same label exactly once

    Scenario: The reader requests reduced motion
      Given the reader requests reduced motion
      When I request replay with reduced motion enabled
      Then the label stays visible without movement
```

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Default through Play once | The light image shows six frames. Replay sits below the label. |
| Reusable style through Attachment | Use the two local frames under Compare the last four examples. |

### Light · Default, Color, Duration, Spread, Direction, Play once

[![Light · Default, Color, Duration, Spread, Direction, Play once](../../../design/explorer-review/reference/light/65-shimmer.jpg)](../../../design/explorer-review/reference/light/65-shimmer.jpg)

<!-- end Kit sections -->

## Verification

Run all [twelve scenarios](../checks/04-acceptance/gallery.feature) in both modes. Follow the [visual comparison](../checks/04-acceptance/visuals.md).
Compare all ten sections in order. Reject extra controls. Replay sits below the single label.

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/03-story.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[Kit visual references](../research/01-source.md#reference-images)

## Named acceptance checks

Open each section in both delivery modes. Exercise its named controls and record the actual result beside the expected observation.
Keep a capture for each layout. The source links identify examples only.

| Section | Expected observation | Source |
| --- | --- | --- |
| Default | The highlight crosses the original text. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shimmer_story.rs#L70-L79) |
| Color | The chosen highlight color leaves the label readable. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shimmer_story.rs#L82-L95) |
| Duration | The shorter duration completes first. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shimmer_story.rs#L98-L114) |
| Spread | The wide highlight covers more text than the narrow one. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shimmer_story.rs#L117-L125) |
| Direction | Reverse changes the sweep direction. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shimmer_story.rs#L128-L134) |
| Play once | Replay starts exactly one sweep. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shimmer_story.rs#L137-L154) |
| Reusable style | The shared style preserves each label. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shimmer_story.rs#L157-L169) |
| Typography and wrapping | The wrapped text keeps its line breaks. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shimmer_story.rs#L172-L195) |
| Marker | Generating an answer remains readable during motion. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shimmer_story.rs#L198-L208) |
| Attachment | The attachment keeps its name while the highlight moves. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shimmer_story.rs#L211-L227) |
