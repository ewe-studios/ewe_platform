# Diff — Gallery acceptance

<!-- kit-reference-start -->
## Kit reference for Diff

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/diff_story.rs`.

Page title — **Diff**

Page description — “Readonly unified and Git patches, merge conflicts and source files, with review comments.”

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[ArrowUp](../../../design/kit-icons/arrow-up.svg) · [ArrowDown](../../../design/kit-icons/arrow-down.svg) · [TriangleAlert](../../../design/kit-icons/triangle-alert.svg)

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/arrow-up.svg" width="24" height="24" alt="ArrowUp"> | ArrowUp | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/arrow-down.svg" width="24" height="24" alt="ArrowDown"> | ArrowDown | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/triangle-alert.svg" width="24" height="24" alt="TriangleAlert"> | TriangleAlert | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/24-diff.jpg](../../../design/explorer-review/reference/light/24-diff.jpg) | 1141 × 1399 | 222, 254, 655, 733 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 24-diff](../../../design/explorer-review/reference/light/24-diff.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Diff | 272 | 61 | 38 | 18 |
| Readonly unified and Git patches, merge conflicts and source files, with review comments. | 272 | 99 | 651 | 16 |
| Find in the diff | 834 | 158 | 91 | 11 |
| Options | 1066 | 158 | 49 | 14 |
| Pull request | 272 | 194 | 85 | 16 |
| max_attempts: 5, | 479 | 368 | 122 | 15 |
| /// Returns the delay before the next attempt. | 417 | 497 | 357 | 13 |
| Resolve | 1064 | 595 | 43 | 10 |
| /// Whether another request may be attempted. | 417 | 703 | 349 | 13 |

</details>

### Resolve the review on the modified line

The Pull request example compares src/retry.rs. The patch changes the attempt limit from 3 to 5, adds capped exponential delay and revises the description.
Keep the comment on modified line 21 in Unified and Split. Its text reads “Should callers be able to configure the 6.4-second delay cap?”.

```gherkin
Rule: The review action resolves the comment on the modified line
Scenario: Resolve the review on the modified line
  Given I open the comment on modified line 21
  When I choose Resolve
  Then the comment shows Resolved
  And Reopen replaces Resolve
  And the source change stays in place
```

### Open Diff from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/24-diff.jpg)

The desktop sidebar places **Diff** at position 24, counting Introduction as the first page.
The filter `diff` returns Diff, Editor Diff in that order. Initially it opens Diff.

```gherkin
Rule: The exact Diff title opens diff review examples
Scenario: Choose Diff among matching titles
  Given the sidebar search contains "diff"
  When I choose the row named "Diff"
  Then the highlighted row, heading and status name all read "Diff"
  And the sidebar search still contains "diff"
  And the body shows the Diff example
```

### Live Kit observation on Mac

The toolbar order is Unified, Split, Previous change, Next change, Find in the diff and Options.
The default view identifies four files. The first file exposes Collapse src/retry.rs and separate line selection controls for each side.

### Warning on the modified line

```gherkin
Rule: A failed retry exposes warning details
Scenario: Inspect the retry warning
  Given the first comparison shows src/retry.rs
  And the modified line 21 has a triangular warning in its margin
  And pointing to the warning shows "Possible overflow"
  When I press the warning
  Then a notification reads "2_u32.pow(attempt) overflows for attempts above 31"
```

The marker belongs to the modified side. Changing to a different example removes this example-specific warning.


### Read the Diff menus and all eleven examples

In the 953 × 1038 light Mac window, Options opens at x 755–937 and y 179–418.
The first five rows have submenu arrows. The Context menu opens to the left at x 584–752 and y 207–334.
The first choice in each submenu starts checked. These labels follow Kit `diff_story.rs`.

| Menu in order | Choices in order |
| --- | --- |
| Example | Pull request, Added file, Deleted file, Unicode, Long lines, Large file, Renamed file, Missing final newline, File mode, Merge conflict, Source file |
| Context | Three context lines, All supplied context, divider, Expand all, Collapse all |
| Inline changes | Words, Characters, Whole lines |
| Hunk separator | Hunk header, Hidden line count, Divider |
| Change indicator | Signs, Bars, None |

A rule follows Change indicator. Tint changed lines starts checked. Highlight hovered line and Wrap long lines start clear.
In Unified, the initial file header reads src/retry.rs with +3 and −3 at the right.
At line 12 the red 3 becomes a green 5. The base delay remains 100 milliseconds.
At line 21 the multiplier changes from `attempt` to `2_u32.pow(attempt.min(6))`.
The warning triangle precedes the plus sign. Alex’s review question appears between modified line 21 and line 22.

```gherkin
Rule: Diff examples retain changes, conflict alternatives and long lines
Scenario: Compare the distant changes in Large file
  Given I open the Example menu in Diff
  When I choose Large file
  Then config/features.conf has 5,000 numbered entries
  And entry_0040 and entry_4960 change from enabled to disabled
  And entry_2500 changes from enabled to pending
  And the surrounding entries remain enabled

Scenario: Inspect both alternatives in Merge conflict
  Given the Example menu is open
  When I choose Merge conflict
  Then src/retry.rs shows the HEAD choice with 5 attempts and 100 milliseconds
  And retry-backoff offers 3 attempts and 250 milliseconds

Scenario: Wrap the long endpoint
  Given Long lines shows the endpoint with 24 repetitions of scope=repository&
  When I enable Wrap long lines
  Then each version continues within its available width
  And the old limit ends in 20 and the new limit ends in 100
```

<!-- kit-reference-end -->

## Context

Kit registers DiffStory. Run all 84 gallery scenarios in Local and signed Server modes. Reset the example before each scenario.

## Actions

I copy the selection. I choose Source file.

## Scope

[Story and examples](../STORY.md) · [Kit opening view](../../../design/explorer-review/reference/light/24-diff.jpg) · [Detailed cases](../checks/04-acceptance/gallery.feature)

## Laws

- L1. Only source enters the clipboard.
- L2. The review disappears and both arrows are disabled when I choose Source file.

## Invariants

- I1. Display options never edit the supplied text.

## Scenarios

```gherkin
Feature: Diff — Gallery acceptance
  Rule: Only source enters the clipboard.
    Scenario: Copy the delay
      Given I select modified lines 21 and 22 in the first retry file
      When I copy the selection
      Then the two lines match the story exactly without the gutter or review

    Scenario: Remove stale review state
      Given I can see Alex’s review
      When I choose Source file
      Then the review disappears and both arrows are disabled
```

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Toolbar and markers | ArrowUp and ArrowDown lead to the previous and next change. TriangleAlert shows a marker label on hover. |
| Patch controls | ChevronDown and ChevronRight distinguish open and closed file headers. ArrowUp and ArrowDown expand context above and below. ChevronsUpDown expands all for partial folds, otherwise ChevronDown does. Plus adds an annotation. |

### Light · Unified and Split toolbar, Find in the diff, Pull request, src/retry.rs patch and Alex review comment

[![Light · Unified and Split toolbar, Find in the diff, Pull request, src/retry.rs patch and Alex review comment](../../../design/explorer-review/reference/light/24-diff.jpg)](../../../design/explorer-review/reference/light/24-diff.jpg)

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
| Reference behavior. Samples | The sample list exposes eleven file cases. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L35) |
| Reference behavior. Controls | Navigation crosses file boundaries. Search marks all matching source spans. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L216) |
| Reference behavior. Options | Display options leave source text intact. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L261) |
| Pull request. | Changed ranges follow the pull request order. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L35) |
| Added file. | Added lines appear on the new side. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L35) |
| Deleted file. | Deleted lines appear on the original side. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L35) |
| Unicode. | Non-English characters survive copying. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L35) |
| Long lines. | The end of a long line remains reachable. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L35) |
| Large file. | Jumping reaches a late change without losing alignment. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L35) |
| Renamed file. | Old and new file names remain distinct. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L35) |
| Missing final newline. | The missing newline marker stays separate from the source. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L35) |
| File mode. | The notice lists old mode 100644 and new mode 100755. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L35) |
| Merge conflict. | Conflicting alternatives remain distinct. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L35) |
| Source file. | An unchanged source disables both change commands. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L35) |
| Unified. | Both sides share a single ordered view. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L216) |
| Split. | Corresponding lines align across columns. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L216) |
| Previous change. | The earlier change becomes current. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L216) |
| Next change. | The following change becomes current. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L216) |
| Search. | MAX_ATTEMPTS marks max_attempts four times. Clearing the query removes all marks. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L216) |
| Context. | The selected number of surrounding lines appears. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L261) |
| Expand or collapse. | Hidden context expands and collapses without changing edits. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L261) |
| Word highlight. | Only edited words carry emphasis. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L261) |
| Character highlight. | The edited characters carry emphasis. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L261) |
| Whole-line highlight. | Whole lines removes the stronger inline highlight. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L261) |
| Hunk separator. | A separator distinguishes adjacent change groups. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L261) |
| Change indicator. | The indicator identifies additions and deletions. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L261) |
| Tint. | The background changes without changing source text. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L261) |
| Emphasis. | Highlight hovered line follows the pointer only when enabled. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L261) |
| Wrap. | Long text wraps without inserting source line breaks. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/diff_story.rs#L261) |

[Visual measurements and rejection checks](../checks/04-acceptance/visuals.md)
