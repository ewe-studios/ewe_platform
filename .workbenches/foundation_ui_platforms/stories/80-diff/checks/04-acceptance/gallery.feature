Feature: Diff in the component gallery

  Background:
    Given I start with fresh data in Local or signed Server mode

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

  Scenario: Read the first change
    Given the retry file is expanded
    When I read the first change
    Then line 12 changes max_attempts from 3 to 5 with a red removed row and green added row
    And the unchanged delay below still reads Duration::from_millis(100)

  Scenario: Choose Next change
    Given line 12 sits below the pinned retry heading
    When I choose Next change
    Then line 21 scrolls below the pinned heading with the old expression self.base_delay * attempt
    And the new expression reads self.base_delay * 2_u32.pow(attempt.min(6))
    And Alex asks “Should callers be able to configure the 6.4-second delay cap?” below line 21

  Scenario: Choose Previous change
    Given line 21 sits below the pinned retry heading
    When I choose Previous change
    Then line 12 returns below the pinned heading in the same file

  Scenario: Choose Split
    Given the added expression on line 21 is selected with the view scrolled right
    When I choose Split
    Then the old and new delay expressions align across the two columns
    And line 21 keeps its selection, review and vertical position
    And both columns return to their left edges

  Scenario: Choose Unified
    Given the added expression on line 21 is selected in Split after horizontal scrolling
    When I choose Unified
    Then the two versions stack in removal and addition order with the comment below the addition
    And line 21 keeps its selection and vertical position as the view returns left

  Scenario: Scroll to the description change
    Given the second change is visible
    When I scroll to the description change
    Then the third change adds “Up to ” before the attempt count and preserves the format argument

  Scenario: Choose Resolve
    Given the review is unresolved
    When I choose Resolve
    Then Resolved replaces Review comment and Reopen replaces Resolve
    And the question disappears while the retry code stays unchanged

  Scenario: Copy the selected source
    Given a source range spans two modified lines
    When I copy the selected source
    Then pasting reproduces their exact indentation and line break without numbers, signs or comments

  Scenario: Search for max_attempts
    Given the pull request is open
    When I search for max_attempts
    Then only matching source text receives search highlighting and the patch stays unchanged

  Scenario: Read Example
    Given Options is open
    When I read Example
    Then Pull request, Added file, Deleted file, Unicode, Long lines and Large file appear first
    And Renamed file, Missing final newline, File mode, Merge conflict and Source file follow

  Scenario: Read the unchanged source
    Given Source file is selected
    When I read the unchanged source
    Then the retry code has no addition or deletion marks and both change arrows are unavailable

  Scenario: Switch to Split
    Given the source file is unchanged
    When I switch to Split
    Then neither side gains change marks

  Scenario: Read Added file
    Given the file is marked added
    When I read Added file
    Then only the new side has numbered source

  Scenario: Read Deleted file
    Given the file is marked deleted
    When I read Deleted file
    Then only the old side has numbered source

  Scenario: Copy the new greeting
    Given the Unicode example is open
    When I copy the new greeting
    Then the Chinese message, punctuation, tab and globe survive pasting

  Scenario: Enable Wrap long lines
    Given a long line exceeds the visible width
    When I enable Wrap long lines
    Then the complete text wraps under the same line number

  Scenario: Disable Tint changed lines
    Given the retry file has colored lines
    When I disable Tint changed lines
    Then the background tint disappears without losing the signs or source

  Scenario: Move the pointer between lines
    Given Highlight hovered line is on
    When I move the pointer between lines
    Then the highlight follows the pointer without changing the selected source text

  Scenario: Choose Characters under Inline changes
    Given the first change is visible
    When I choose Characters under Inline changes
    Then only the changed characters receive the stronger highlight

  Scenario: Choose Whole lines
    Given Characters is selected
    When I choose Whole lines
    Then the line remains marked without an extra word or character highlight

  Scenario: Choose Hidden line count
    Given the header shows line ranges
    When I choose Hidden line count
    Then the separator reports omitted lines and both neighboring changes remain in order

  Scenario: Choose Divider
    Given the separator shows hidden line counts
    When I choose Divider
    Then a divider replaces the count

  Scenario: Choose Bars
    Given Signs is selected
    When I choose Bars
    Then bars replace the plus and minus signs

  Scenario: Choose None under Change indicator
    Given Bars is selected
    When I choose None under Change indicator
    Then the indicator disappears and the tinted source remains

  Scenario: Choose All supplied context
    Given three lines of context are selected
    When I choose All supplied context
    Then all available context returns without manufacturing missing lines

  Scenario: Choose Collapse all
    Given Large file shows all 5000 rows with Three context lines selected and all gaps expanded
    When I choose Collapse all
    Then the three changes remain with lines 37–43, 2497–2503 and 4957–4963
    And the intervening unchanged lines fold away

  Scenario: Choose Expand all
    Given Large file shows only three lines of context around each change
    When I choose Expand all
    Then lines 1 through 5000 appear with the same three changes

  Scenario: Choose Next change from the opening position
    Given the pull request has just opened
    When I choose Next change from the opening position
    Then line 12 moves below the pinned src/retry.rs heading

  Scenario: Advance to the third change
    Given line 21 is at the top of the source
    When I advance to the third change
    Then line 31 shows the description change as close to the top as the scroll limit permits

  Scenario: Advance past the description change
    Given line 31 is at the top and the list has room to scroll
    When I advance past the description change
    Then the added src/retry.rs starts at line 1 if the view has room to scroll
    And at the bottom Next wraps to the first change

  Scenario: Advance beyond the last change
    Given the last change is at the top
    When I advance beyond the last change
    Then the first retry change returns below its heading

  Scenario: Go back before the first change
    Given line 12 is at the top of the first file
    When I go back before the first change
    Then the last change returns within view

  Scenario: Read all four file headings in order
    Given Pull request is selected
    When I read all four file headings in order
    Then the files have these changes in one scrolling view
      | File | Change | Added | Removed |
      | src/retry.rs | Modified | 3 | 3 |
      | src/retry.rs | Added | 3 | 0 |
      | src/legacy_retry.rs | Deleted | 0 | 3 |
      | scripts/review.sh | 100644 to 100755 | 0 | 0 |

  Scenario: Click its disclosure arrow
    Given the first retry file is expanded
    When I click its disclosure arrow
    Then both entries named src/retry.rs hide their source because Kit shares disclosure by path
    And the deleted file remains open
    And its name and change totals stay visible

  Scenario: Expand the first file again
    Given the first retry file is closed
    When I expand the first file again
    Then all three changes and the review return with the added retry file also open

  Scenario: Expand all context from Options
    Given the deleted file is closed
    When I expand all context from Options
    Then the deleted file remains closed

  Scenario: Choose Reopen
    Given the review below line 21 is resolved
    When I choose Reopen
    Then Review comment and Resolve return with Alex’s original question

  Scenario: Hover over the warning triangle on line 21
    Given the modified delay is visible
    When I hover over the warning triangle on line 21
    Then the tooltip reads Possible overflow

  Scenario: Click the overflow warning
    Given the warning triangle is visible
    When I click the overflow warning
    Then the notification reads “2_u32.pow(attempt) overflows for attempts above 31”

  Scenario: Click the plus beside line 21
    Given the pointer rests on line 21
    When I click the plus beside line 21
    Then a new review from Alex below line 21 reads “New comment on line 21.”

  Scenario: Click the plus at the end of the selection
    Given lines 20 through 21 are selected
    When I click the plus at the end of the selection
    Then Alex’s comment below line 21 reads “New comment on lines 20–21.”

  Scenario: Read Options before changing anything
    Given the default pull request is open
    When I read Options before changing anything
    Then Example, Context, Inline changes, Hunk separator and Change indicator appear in order
    And Pull request, Three context lines, Words, Hunk header and Signs are checked
    And Tint changed lines is checked and Highlight hovered line and Wrap long lines are clear

  Scenario: Read its three hunk headers
    Given the retry file is open
    When I read its three hunk headers
    Then the old and new ranges are 9,7 then 18,7 then 29,4

  Scenario: Switch the hunk separator to Hidden line count
    Given the retry file shows hunk headers
    When I switch the hunk separator to Hidden line count
    Then the first heading reads “8 lines not in patch”
    And the gaps read “2 lines not in patch” and “4 lines not in patch”

  Scenario: Search for MAX_ATTEMPTS
    Given the pull request is open
    When I search for MAX_ATTEMPTS
    Then both versions of lines 12 and 31 highlight only max_attempts

  Scenario: Change the query to zzzzzz
    Given the four matches are highlighted
    When I change the query to zzzzzz
    Then no source text is highlighted and all four file headings remain

  Scenario: Clear Find in the diff
    Given matching source text is highlighted
    When I clear Find in the diff
    Then all match highlights disappear without changing the source
    And the complete prompt “Find in the diff” returns within the field edges in both themes

  Scenario: Read the changes in config/features.conf
    Given Large file is active
    When I read the changes in config/features.conf
    Then the three removed values read enabled and their replacements follow
      | Line | Entry | Replacement |
      | 40 | entry_0040 | disabled |
      | 2500 | entry_2500 | pending |
      | 4960 | entry_4960 | disabled |

  Scenario: Choose Three context lines
    Given the 5000 supplied lines are shown
    When I choose Three context lines
    Then only three unchanged lines remain on each side of each change

  Scenario: Read scripts/review.sh
    Given File mode is selected
    When I read scripts/review.sh
    Then the notice shows “old mode 100644” above “new mode 100755”
    And “No text changes in this patch” follows without counts or source rows

  Scenario: Read the rename
    Given Renamed file is selected
    When I read the rename
    Then the heading reads “src/retry.rs → src/retry_policy.rs” with status “Renamed”
    And “similarity index 100%”, “rename from src/retry.rs” and “rename to src/retry_policy.rs” appear in order
    And “No text changes in this patch” follows without counts or source rows

  Scenario: Copy both new lines of config/review.conf
    Given Missing final newline is selected
    When I copy both new lines of config/review.conf
    Then the clipboard contains enabled=true, one line break and limit=100 with no trailing line break

  Scenario: Compare src/greeting.rs
    Given Unicode is selected
    When I compare src/greeting.rs
    Then line 1 changes “// Greeting for every visitor” to “// 为每位访客生成问候”
    And line 3 keeps its leading tab and changes format!("Hello, {name} 👋") to format!("你好，{name} 🌏")
    And line 6 changes “// café: é, 中文，مرحبا” to “// café: é, 中文，مرحبا”

  Scenario: Scroll to the right edge of src/endpoint.rs
    Given Long lines is selected with wrapping off
    When I scroll to the right edge of src/endpoint.rs
    Then after 24 repetitions of scope=repository& the limit changes from 20 to 100 on line 1

  Scenario: Disable Wrap long lines
    Given the endpoint is wrapped
    When I disable Wrap long lines
    Then each version occupies one horizontally scrollable row

  Scenario: Choose Signs
    Given all change indicators are hidden
    When I choose Signs
    Then minus and plus signs return beside removed and added rows

  Scenario: Choose Hunk header
    Given the separator is a divider
    When I choose Hunk header
    Then each supplied range returns above its source

  Scenario: Enable Tint changed lines
    Given line backgrounds are clear
    When I enable Tint changed lines
    Then removed rows regain red backgrounds and added rows regain green backgrounds

  Scenario: Disable Highlight hovered line
    Given hover highlighting is active
    When I disable Highlight hovered line
    Then moving the pointer no longer highlights the row

  Scenario: Compare the two alternatives
    Given Merge conflict is open
    When I compare the two alternatives
    Then HEAD has 5 attempts and 100 milliseconds
    And retry-backoff has 3 attempts and 250 milliseconds

  Scenario: Choose Accept Current
    Given both alternatives are visible
    When I choose Accept Current
    Then only the 5 attempts and 100 millisecond delay remain

  Scenario: Choose Accept Incoming
    Given both alternatives are visible
    When I choose Accept Incoming
    Then only the 3 attempts and 250 millisecond delay remain

  Scenario: Choose Accept Both
    Given both alternatives are visible
    When I choose Accept Both
    Then the 5 and 100 pair precedes the 3 and 250 pair

  Scenario: Choose Undo for the conflict
    Given the conflict has been resolved
    When I choose Undo for the conflict
    Then HEAD and retry-backoff return with both original alternatives and all three choices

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

  Scenario: Read the three numbered rows on the right
    Given Added file is open in Split with the opposite column empty
    When I read the three numbered rows on the right
    Then the complete text matches these lines including indentation
      """
      pub fn retry_delay(attempt: u32) -> u64 {
          100 * 2_u64.pow(attempt.min(6))
      }
      """

  Scenario: Read the three numbered rows on the left
    Given Deleted file is open in Split with the opposite column empty
    When I read the three numbered rows on the left
    Then the complete text matches these lines including indentation
      """
      pub fn retry_delay(_: u32) -> u64 {
          1000
      }
      """

  Scenario: Expand upward before line 37
    Given the leading gap hides lines 1 through 36
    When I expand upward before line 37
    Then lines 17 through 36 appear and lines 1 through 16 stay hidden
    And there is no downward expansion at the start

  Scenario: Expand downward after line 43
    Given the first internal gap follows line 43
    When I expand downward after line 43
    Then lines 44 through 63 appear before the remaining gap

  Scenario: Expand upward before line 2497
    Given the first internal gap ends before line 2497
    When I expand upward before line 2497
    Then lines 2477 through 2496 appear immediately above line 2497

  Scenario: Expand that entire gap
    Given the first internal gap hides lines 44 through 2496
    When I expand that entire gap
    Then lines 44 through 2496 become visible and the second internal gap stays folded

  Scenario: Expand downward after line 4963
    Given the trailing gap starts after line 4963
    When I expand downward after line 4963
    Then lines 4964 through 4983 appear with no upward expansion at the end

  Scenario: Choose Words under Inline changes
    Given Split is scrolled to the last change with inline highlighting disabled
    When I choose Words under Inline changes
    Then Split remains active and the first change is visible again
    And changed words receive stronger highlighting within their rows

  Scenario: Copy all three added lines
    Given the added retry file is open
    When I copy all three added lines
    Then the clipboard contains the following three lines without numbers or signs
      """
      pub fn retry_delay(attempt: u32) -> u64 {
          100 * 2_u64.pow(attempt.min(6))
      }
      """

  Scenario: Press Shift and Down Arrow
    Given the added line 12 is selected
    When I press Shift and Down Arrow
    Then the selection spans new lines 12 and 13 without the removed line

  Scenario: Press Shift and Up Arrow
    Given new lines 12 and 13 are selected
    When I press Shift and Up Arrow
    Then only the new line 12 remains selected

  Scenario: Select all source
    Given the modified column of the added file has focus
    When I select all source
    Then only the three new lines are selected with no file heading or review text

  Scenario: Press End in the source
    Given the first change is visible in Large file
    When I press End in the source
    Then the final context below entry_4960 comes into view

  Scenario: Press Home in the source
    Given the final change is visible in Large file
    When I press Home in the source
    Then the first context above entry_0040 returns

  Scenario: Press Page Down in the source
    Given the first page of all supplied context is visible
    When I press Page Down in the source
    Then later entries replace the top entries without moving the file heading

  Scenario: Press Page Up in the source
    Given the second page of all supplied context is visible
    When I press Page Up in the source
    Then the first page returns beneath the same file heading

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then the page title reads exactly “Diff”
    And each heading has this text
      | Heading | Description |
      | Page | Readonly unified and Git patches, merge conflicts and source files, with review comments. |

  Scenario: Inspect the controls for disclosing context
    Given the first fold contains more than twenty hidden rows
    When I inspect the controls for disclosing context
    Then the paired chevrons reveal the complete gap and single arrows reveal twenty rows from one side
    And a gap of twenty rows or fewer offers only the downward chevron
