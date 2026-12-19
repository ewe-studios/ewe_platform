# Diff — Gallery acceptance

## Context

Kit registers DiffStory. Run all 84 gallery scenarios in Local and signed Server modes. Reset the example before each scenario.

## Actions

I copy the selection. I choose Source file.

## Scope

[Story and examples](../STORY.md) · [Kit opening view](../../../design/explorer-review/reference/light/24-diff.jpg) · [Detailed cases](#scenarios)

## Laws

- L1. Only source enters the clipboard.
- L2. The review disappears and both arrows are disabled when I choose Source file.

## Invariants

- I1. Display options never edit the supplied text.

<!-- kit-reference-start -->
## Kit reference for Diff

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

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

[See the scenarios for The review action resolves the comment on the modified line](#scenario-reference-1).

### Open Diff from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/24-diff.jpg)

The desktop sidebar places **Diff** at position 24, counting Introduction as the first page.
The filter `diff` returns Diff, Editor Diff in that order. Initially it opens Diff.

[See the scenarios for The exact Diff title opens diff review examples](#scenario-reference-2).

### Live Kit observation on Mac

The toolbar order is Unified, Split, Previous change, Next change, Find in the diff and Options.
The default view identifies four files. The first file exposes Collapse src/retry.rs and separate line selection controls for each side.

### Warning on the modified line

[See the scenarios for A failed retry exposes warning details](#scenario-reference-3).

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

[See the scenarios for Diff examples retain changes, conflict alternatives and long lines](#scenario-reference-4).

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: Diff in the component gallery

  Background:
    Given I start with fresh data in Local or signed Server mode

  Rule: Unified is active beside Split, the two change arrows, Find in the diff and Options

    Scenario: Open Diff
      Given I have the component gallery open
      When I open Diff
      Then Unified is active beside Split, the two change arrows, Find in the diff and Options
      And the empty field shows the complete prompt “Find in the diff” on one line before focus in both themes
      And the search field is 224 pixels wide and the source view is 512 pixels high at the reference scale
      And the patch spans x 271 through 1124 and y 222 through 733 at 1141 by 1399 pixels
      And its header ends at y 254 and the toolbar starts 70 pixels above the patch
      And Pull request shows src/retry.rs with three additions and three deletions
      And the first view shows both the attempt count and delay changes with their line numbers

  Rule: Line 12 changes max_attempts from 3 to 5 with a red removed row and green added row

    Scenario: Read the first change
      Given the retry file is expanded
      When I read the first change
      Then line 12 changes max_attempts from 3 to 5 with a red removed row and green added row
      And the unchanged delay below still reads Duration::from_millis(100)

  Rule: Line 21 scrolls below the pinned heading with the old expression self.base_delay * attempt

    Scenario: Choose Next change
      Given line 12 sits below the pinned retry heading
      When I choose Next change
      Then line 21 scrolls below the pinned heading with the old expression self.base_delay * attempt
      And the new expression reads self.base_delay * 2_u32.pow(attempt.min(6))
      And Alex asks “Should callers be able to configure the 6.4-second delay cap?” below line 21

  Rule: Line 12 returns below the pinned heading in the same file

    Scenario: Choose Previous change
      Given line 21 sits below the pinned retry heading
      When I choose Previous change
      Then line 12 returns below the pinned heading in the same file

  Rule: The old and new delay expressions align across the two columns

    Scenario: Choose Split
      Given the added expression on line 21 is selected with the view scrolled right
      When I choose Split
      Then the old and new delay expressions align across the two columns
      And line 21 keeps its selection, review and vertical position
      And both columns return to their left edges

  Rule: The two versions stack in removal and addition order with the comment below the addition

    Scenario: Choose Unified
      Given the added expression on line 21 is selected in Split after horizontal scrolling
      When I choose Unified
      Then the two versions stack in removal and addition order with the comment below the addition
      And line 21 keeps its selection and vertical position as the view returns left

  Rule: The third change adds “Up to ” before the attempt count and preserves the format argument

    Scenario: Scroll to the description change
      Given the second change is visible
      When I scroll to the description change
      Then the third change adds “Up to ” before the attempt count and preserves the format argument

  Rule: Resolved replaces Review comment and Reopen replaces Resolve

    Scenario: Choose Resolve
      Given the review is unresolved
      When I choose Resolve
      Then Resolved replaces Review comment and Reopen replaces Resolve
      And the question disappears while the retry code stays unchanged

  Rule: Pasting reproduces their exact indentation and line break without numbers, signs or comments

    Scenario: Copy the selected source
      Given a source range spans two modified lines
      When I copy the selected source
      Then pasting reproduces their exact indentation and line break without numbers, signs or comments

  Rule: Only matching source text receives search highlighting and the patch stays unchanged

    Scenario: Search for max_attempts
      Given the pull request is open
      When I search for max_attempts
      Then only matching source text receives search highlighting and the patch stays unchanged

  Rule: Pull request, Added file, Deleted file, Unicode, Long lines and Large file appear first

    Scenario: Read Example
      Given Options is open
      When I read Example
      Then Pull request, Added file, Deleted file, Unicode, Long lines and Large file appear first
      And Renamed file, Missing final newline, File mode, Merge conflict and Source file follow

  Rule: The retry code has no addition or deletion marks and both change arrows are unavailable

    Scenario: Read the unchanged source
      Given Source file is selected
      When I read the unchanged source
      Then the retry code has no addition or deletion marks and both change arrows are unavailable

  Rule: Neither side gains change marks

    Scenario: Switch to Split
      Given the source file is unchanged
      When I switch to Split
      Then neither side gains change marks

  Rule: Only the new side has numbered source

    Scenario: Read Added file
      Given the file is marked added
      When I read Added file
      Then only the new side has numbered source

  Rule: Only the old side has numbered source

    Scenario: Read Deleted file
      Given the file is marked deleted
      When I read Deleted file
      Then only the old side has numbered source

  Rule: The Chinese message, punctuation, tab and globe survive pasting

    Scenario: Copy the new greeting
      Given the Unicode example is open
      When I copy the new greeting
      Then the Chinese message, punctuation, tab and globe survive pasting

  Rule: The complete text wraps under the same line number

    Scenario: Enable Wrap long lines
      Given a long line exceeds the visible width
      When I enable Wrap long lines
      Then the complete text wraps under the same line number

  Rule: The background tint disappears without losing the signs or source

    Scenario: Disable Tint changed lines
      Given the retry file has colored lines
      When I disable Tint changed lines
      Then the background tint disappears without losing the signs or source

  Rule: The highlight follows the pointer without changing the selected source text

    Scenario: Move the pointer between lines
      Given Highlight hovered line is on
      When I move the pointer between lines
      Then the highlight follows the pointer without changing the selected source text

  Rule: Only the changed characters receive the stronger highlight

    Scenario: Choose Characters under Inline changes
      Given the first change is visible
      When I choose Characters under Inline changes
      Then only the changed characters receive the stronger highlight

  Rule: The line remains marked without an extra word or character highlight

    Scenario: Choose Whole lines
      Given Characters is selected
      When I choose Whole lines
      Then the line remains marked without an extra word or character highlight

  Rule: The separator reports omitted lines and both neighboring changes remain in order

    Scenario: Choose Hidden line count
      Given the header shows line ranges
      When I choose Hidden line count
      Then the separator reports omitted lines and both neighboring changes remain in order

  Rule: A divider replaces the count

    Scenario: Choose Divider
      Given the separator shows hidden line counts
      When I choose Divider
      Then a divider replaces the count

  Rule: Bars replace the plus and minus signs

    Scenario: Choose Bars
      Given Signs is selected
      When I choose Bars
      Then bars replace the plus and minus signs

  Rule: The indicator disappears and the tinted source remains

    Scenario: Choose None under Change indicator
      Given Bars is selected
      When I choose None under Change indicator
      Then the indicator disappears and the tinted source remains

  Rule: All available context returns without manufacturing missing lines

    Scenario: Choose All supplied context
      Given three lines of context are selected
      When I choose All supplied context
      Then all available context returns without manufacturing missing lines

  Rule: The three changes remain with lines 37–43, 2497–2503 and 4957–4963

    Scenario: Choose Collapse all
      Given Large file shows all 5000 rows with Three context lines selected and all gaps expanded
      When I choose Collapse all
      Then the three changes remain with lines 37–43, 2497–2503 and 4957–4963
      And the intervening unchanged lines fold away

  Rule: Lines 1 through 5000 appear with the same three changes

    Scenario: Choose Expand all
      Given Large file shows only three lines of context around each change
      When I choose Expand all
      Then lines 1 through 5000 appear with the same three changes

  Rule: Line 12 moves below the pinned src/retry.rs heading

    Scenario: Choose Next change from the opening position
      Given the pull request has just opened
      When I choose Next change from the opening position
      Then line 12 moves below the pinned src/retry.rs heading

  Rule: Line 31 shows the description change as close to the top as the scroll limit permits

    Scenario: Advance to the third change
      Given line 21 is at the top of the source
      When I advance to the third change
      Then line 31 shows the description change as close to the top as the scroll limit permits

  Rule: The added src/retry.rs starts at line 1 if the view has room to scroll

    Scenario: Advance past the description change
      Given line 31 is at the top and the list has room to scroll
      When I advance past the description change
      Then the added src/retry.rs starts at line 1 if the view has room to scroll
      And at the bottom Next wraps to the first change

  Rule: The first retry change returns below its heading

    Scenario: Advance beyond the last change
      Given the last change is at the top
      When I advance beyond the last change
      Then the first retry change returns below its heading

  Rule: The last change returns within view

    Scenario: Go back before the first change
      Given line 12 is at the top of the first file
      When I go back before the first change
      Then the last change returns within view

  Rule: The files have these changes in one scrolling view

    Scenario: Read all four file headings in order
      Given Pull request is selected
      When I read all four file headings in order
      Then the files have these changes in one scrolling view
        | File | Change | Added | Removed |
        | src/retry.rs | Modified | 3 | 3 |
        | src/retry.rs | Added | 3 | 0 |
        | src/legacy_retry.rs | Deleted | 0 | 3 |
        | scripts/review.sh | 100644 to 100755 | 0 | 0 |

  Rule: Both entries named src/retry.rs hide their source because Kit shares disclosure by path

    Scenario: Click its disclosure arrow
      Given the first retry file is expanded
      When I click its disclosure arrow
      Then both entries named src/retry.rs hide their source because Kit shares disclosure by path
      And the deleted file remains open
      And its name and change totals stay visible

  Rule: All three changes and the review return with the added retry file also open

    Scenario: Expand the first file again
      Given the first retry file is closed
      When I expand the first file again
      Then all three changes and the review return with the added retry file also open

  Rule: The deleted file remains closed

    Scenario: Expand all context from Options
      Given the deleted file is closed
      When I expand all context from Options
      Then the deleted file remains closed

  Rule: Review comment and Resolve return with Alex’s original question

    Scenario: Choose Reopen
      Given the review below line 21 is resolved
      When I choose Reopen
      Then Review comment and Resolve return with Alex’s original question

  Rule: The tooltip reads Possible overflow

    Scenario: Hover over the warning triangle on line 21
      Given the modified delay is visible
      When I hover over the warning triangle on line 21
      Then the tooltip reads Possible overflow

  Rule: The notification reads “2_u32.pow(attempt) overflows for attempts above 31”

    Scenario: Click the overflow warning
      Given the warning triangle is visible
      When I click the overflow warning
      Then the notification reads “2_u32.pow(attempt) overflows for attempts above 31”

  Rule: A new review from Alex below line 21 reads “New comment on line 21.”

    Scenario: Click the plus beside line 21
      Given the pointer rests on line 21
      When I click the plus beside line 21
      Then a new review from Alex below line 21 reads “New comment on line 21.”

  Rule: Alex’s comment below line 21 reads “New comment on lines 20–21.”

    Scenario: Click the plus at the end of the selection
      Given lines 20 through 21 are selected
      When I click the plus at the end of the selection
      Then Alex’s comment below line 21 reads “New comment on lines 20–21.”

  Rule: Example, Context, Inline changes, Hunk separator and Change indicator appear in order

    Scenario: Read Options before changing anything
      Given the default pull request is open
      When I read Options before changing anything
      Then Example, Context, Inline changes, Hunk separator and Change indicator appear in order
      And Pull request, Three context lines, Words, Hunk header and Signs are checked
      And Tint changed lines is checked and Highlight hovered line and Wrap long lines are clear

  Rule: The old and new ranges are 9,7 then 18,7 then 29,4

    Scenario: Read its three hunk headers
      Given the retry file is open
      When I read its three hunk headers
      Then the old and new ranges are 9,7 then 18,7 then 29,4

  Rule: The first heading reads “8 lines not in patch”

    Scenario: Switch the hunk separator to Hidden line count
      Given the retry file shows hunk headers
      When I switch the hunk separator to Hidden line count
      Then the first heading reads “8 lines not in patch”
      And the gaps read “2 lines not in patch” and “4 lines not in patch”

  Rule: Both versions of lines 12 and 31 highlight only max_attempts

    Scenario: Search for MAX_ATTEMPTS
      Given the pull request is open
      When I search for MAX_ATTEMPTS
      Then both versions of lines 12 and 31 highlight only max_attempts

  Rule: No source text is highlighted and all four file headings remain

    Scenario: Change the query to zzzzzz
      Given the four matches are highlighted
      When I change the query to zzzzzz
      Then no source text is highlighted and all four file headings remain

  Rule: All match highlights disappear without changing the source

    Scenario: Clear Find in the diff
      Given matching source text is highlighted
      When I clear Find in the diff
      Then all match highlights disappear without changing the source
      And the complete prompt “Find in the diff” returns within the field edges in both themes

  Rule: The three removed values read enabled and their replacements follow

    Scenario: Read the changes in config/features.conf
      Given Large file is active
      When I read the changes in config/features.conf
      Then the three removed values read enabled and their replacements follow
        | Line | Entry | Replacement |
        | 40 | entry_0040 | disabled |
        | 2500 | entry_2500 | pending |
        | 4960 | entry_4960 | disabled |

  Rule: Only three unchanged lines remain on each side of each change

    Scenario: Choose Three context lines
      Given the 5000 supplied lines are shown
      When I choose Three context lines
      Then only three unchanged lines remain on each side of each change

  Rule: The notice shows “old mode 100644” above “new mode 100755”

    Scenario: Read scripts/review.sh
      Given File mode is selected
      When I read scripts/review.sh
      Then the notice shows “old mode 100644” above “new mode 100755”
      And “No text changes in this patch” follows without counts or source rows

  Rule: The heading reads “src/retry.rs → src/retry_policy.rs” with status “Renamed”

    Scenario: Read the rename
      Given Renamed file is selected
      When I read the rename
      Then the heading reads “src/retry.rs → src/retry_policy.rs” with status “Renamed”
      And “similarity index 100%”, “rename from src/retry.rs” and “rename to src/retry_policy.rs” appear in order
      And “No text changes in this patch” follows without counts or source rows

  Rule: The clipboard contains enabled=true, one line break and limit=100 with no trailing line break

    Scenario: Copy both new lines of config/review.conf
      Given Missing final newline is selected
      When I copy both new lines of config/review.conf
      Then the clipboard contains enabled=true, one line break and limit=100 with no trailing line break

  Rule: Line 1 changes “// Greeting for every visitor” to “// 为每位访客生成问候”

    Scenario: Compare src/greeting.rs
      Given Unicode is selected
      When I compare src/greeting.rs
      Then line 1 changes “// Greeting for every visitor” to “// 为每位访客生成问候”
      And line 3 keeps its leading tab and changes format!("Hello, {name} 👋") to format!("你好，{name} 🌏")
      And line 6 changes “// café: é, 中文，مرحبا” to “// café: é, 中文，مرحبا”

  Rule: After 24 repetitions of scope=repository& the limit changes from 20 to 100 on line 1

    Scenario: Scroll to the right edge of src/endpoint.rs
      Given Long lines is selected with wrapping off
      When I scroll to the right edge of src/endpoint.rs
      Then after 24 repetitions of scope=repository& the limit changes from 20 to 100 on line 1

  Rule: Each version occupies one horizontally scrollable row

    Scenario: Disable Wrap long lines
      Given the endpoint is wrapped
      When I disable Wrap long lines
      Then each version occupies one horizontally scrollable row

  Rule: Minus and plus signs return beside removed and added rows

    Scenario: Choose Signs
      Given all change indicators are hidden
      When I choose Signs
      Then minus and plus signs return beside removed and added rows

  Rule: Each supplied range returns above its source

    Scenario: Choose Hunk header
      Given the separator is a divider
      When I choose Hunk header
      Then each supplied range returns above its source

  Rule: Removed rows regain red backgrounds and added rows regain green backgrounds

    Scenario: Enable Tint changed lines
      Given line backgrounds are clear
      When I enable Tint changed lines
      Then removed rows regain red backgrounds and added rows regain green backgrounds

  Rule: Moving the pointer no longer highlights the row

    Scenario: Disable Highlight hovered line
      Given hover highlighting is active
      When I disable Highlight hovered line
      Then moving the pointer no longer highlights the row

  Rule: HEAD has 5 attempts and 100 milliseconds

    Scenario: Compare the two alternatives
      Given Merge conflict is open
      When I compare the two alternatives
      Then HEAD has 5 attempts and 100 milliseconds
      And retry-backoff has 3 attempts and 250 milliseconds

  Rule: Only the 5 attempts and 100 millisecond delay remain

    Scenario: Choose Accept Current
      Given both alternatives are visible
      When I choose Accept Current
      Then only the 5 attempts and 100 millisecond delay remain

  Rule: Only the 3 attempts and 250 millisecond delay remain

    Scenario: Choose Accept Incoming
      Given both alternatives are visible
      When I choose Accept Incoming
      Then only the 3 attempts and 250 millisecond delay remain

  Rule: The 5 and 100 pair precedes the 3 and 250 pair

    Scenario: Choose Accept Both
      Given both alternatives are visible
      When I choose Accept Both
      Then the 5 and 100 pair precedes the 3 and 250 pair

  Rule: HEAD and retry-backoff return with both original alternatives and all three choices

    Scenario: Choose Undo for the conflict
      Given the conflict has been resolved
      When I choose Undo for the conflict
      Then HEAD and retry-backoff return with both original alternatives and all three choices

  Rule: Read the complete unchanged retry file. The complete text matches these lines including indentation

    Scenario: Read the complete unchanged retry file
      Given Source file is selected
      When I read the complete unchanged retry file
      Then the complete text matches these lines including indentation
        """
        use std::time::Duration;

        /// How often a failed request is retried.
        pub struct RetryPolicy {
            pub max_attempts: u32,
            pub base_delay: Duration,
        }

        impl RetryPolicy {
            /// Returns the delay before the next attempt.
            pub fn delay(&self, attempt: u32) -> Duration {
                self.base_delay * 2_u32.pow(attempt.min(6))
            }
        }
        """

  Rule: Read the three numbered rows on the right. The complete text matches these lines including indentation

    Scenario: Read the three numbered rows on the right
      Given Added file is open in Split with the opposite column empty
      When I read the three numbered rows on the right
      Then the complete text matches these lines including indentation
        """
        pub fn retry_delay(attempt: u32) -> u64 {
            100 * 2_u64.pow(attempt.min(6))
        }
        """

  Rule: Read the three numbered rows on the left. The complete text matches these lines including indentation

    Scenario: Read the three numbered rows on the left
      Given Deleted file is open in Split with the opposite column empty
      When I read the three numbered rows on the left
      Then the complete text matches these lines including indentation
        """
        pub fn retry_delay(_: u32) -> u64 {
            1000
        }
        """

  Rule: Lines 17 through 36 appear and lines 1 through 16 stay hidden

    Scenario: Expand upward before line 37
      Given the leading gap hides lines 1 through 36
      When I expand upward before line 37
      Then lines 17 through 36 appear and lines 1 through 16 stay hidden
      And there is no downward expansion at the start

  Rule: Lines 44 through 63 appear before the remaining gap

    Scenario: Expand downward after line 43
      Given the first internal gap follows line 43
      When I expand downward after line 43
      Then lines 44 through 63 appear before the remaining gap

  Rule: Lines 2477 through 2496 appear immediately above line 2497

    Scenario: Expand upward before line 2497
      Given the first internal gap ends before line 2497
      When I expand upward before line 2497
      Then lines 2477 through 2496 appear immediately above line 2497

  Rule: Lines 44 through 2496 become visible and the second internal gap stays folded

    Scenario: Expand that entire gap
      Given the first internal gap hides lines 44 through 2496
      When I expand that entire gap
      Then lines 44 through 2496 become visible and the second internal gap stays folded

  Rule: Lines 4964 through 4983 appear with no upward expansion at the end

    Scenario: Expand downward after line 4963
      Given the trailing gap starts after line 4963
      When I expand downward after line 4963
      Then lines 4964 through 4983 appear with no upward expansion at the end

  Rule: Split remains active and the first change is visible again

    Scenario: Choose Words under Inline changes
      Given Split is scrolled to the last change with inline highlighting disabled
      When I choose Words under Inline changes
      Then Split remains active and the first change is visible again
      And changed words receive stronger highlighting within their rows

  Rule: The clipboard contains the following three lines without numbers or signs

    Scenario: Copy all three added lines
      Given the added retry file is open
      When I copy all three added lines
      Then the clipboard contains the following three lines without numbers or signs
        """
        pub fn retry_delay(attempt: u32) -> u64 {
            100 * 2_u64.pow(attempt.min(6))
        }
        """

  Rule: The selection spans new lines 12 and 13 without the removed line

    Scenario: Press Shift and Down Arrow
      Given the added line 12 is selected
      When I press Shift and Down Arrow
      Then the selection spans new lines 12 and 13 without the removed line

  Rule: Only the new line 12 remains selected

    Scenario: Press Shift and Up Arrow
      Given new lines 12 and 13 are selected
      When I press Shift and Up Arrow
      Then only the new line 12 remains selected

  Rule: Only the three new lines are selected with no file heading or review text

    Scenario: Select all source
      Given the modified column of the added file has focus
      When I select all source
      Then only the three new lines are selected with no file heading or review text

  Rule: The final context below entry_4960 comes into view

    Scenario: Press End in the source
      Given the first change is visible in Large file
      When I press End in the source
      Then the final context below entry_4960 comes into view

  Rule: The first context above entry_0040 returns

    Scenario: Press Home in the source
      Given the final change is visible in Large file
      When I press Home in the source
      Then the first context above entry_0040 returns

  Rule: Later entries replace the top entries without moving the file heading

    Scenario: Press Page Down in the source
      Given the first page of all supplied context is visible
      When I press Page Down in the source
      Then later entries replace the top entries without moving the file heading

  Rule: The first page returns beneath the same file heading

    Scenario: Press Page Up in the source
      Given the second page of all supplied context is visible
      When I press Page Up in the source
      Then the first page returns beneath the same file heading

  Rule: The page title reads exactly “Diff”

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then the page title reads exactly “Diff”
      And each heading has this text
        | Heading | Description |
        | Page | Readonly unified and Git patches, merge conflicts and source files, with review comments. |

  Rule: The paired chevrons reveal the complete gap and single arrows reveal twenty rows from one side

    Scenario: Inspect the controls for disclosing context
      Given the first fold contains more than twenty hidden rows
      When I inspect the controls for disclosing context
      Then the paired chevrons reveal the complete gap and single arrows reveal twenty rows from one side
      And a gap of twenty rows or fewer offers only the downward chevron
```

<!-- gallery-cases-end -->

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

<a id="scenario-reference-1"></a>

### Kit reference – The review action resolves the comment on the modified line

```gherkin
Rule: The review action resolves the comment on the modified line
Scenario: Resolve the review on the modified line
  Given I open the comment on modified line 21
  When I choose Resolve
  Then the comment shows Resolved
  And Reopen replaces Resolve
  And the source change stays in place
```

<a id="scenario-reference-2"></a>

### Kit reference – The exact Diff title opens diff review examples

```gherkin
Rule: The exact Diff title opens diff review examples
Scenario: Choose Diff among matching titles
  Given the sidebar search contains "diff"
  When I choose the row named "Diff"
  Then the highlighted row, heading and status name all read "Diff"
  And the sidebar search still contains "diff"
  And the body shows the Diff example
```

<a id="scenario-reference-3"></a>

### Kit reference – A failed retry exposes warning details

```gherkin
Rule: A failed retry exposes warning details
Scenario: Inspect the retry warning
  Given the first comparison shows src/retry.rs
  And the modified line 21 has a triangular warning in its margin
  And pointing to the warning shows "Possible overflow"
  When I press the warning
  Then a notification reads "2_u32.pow(attempt) overflows for attempts above 31"
```

<a id="scenario-reference-4"></a>

### Kit reference – Diff examples retain changes, conflict alternatives and long lines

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

## Kit sections and images

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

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
