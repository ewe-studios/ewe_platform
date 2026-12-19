# EditorDiff · Gallery story

## Context

The Kit registers [EditorDiffStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L93) for EditorDiff. The [source record](../research/01-source.md) lists the example and its visual references.

<!-- kit-reference-start -->
## Kit reference for EditorDiff

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/editor_diff_story.rs`.

Page title — **Editor Diff**

Page description — “Compare two source versions with ordinary or center-facing gutters.”

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[Minus](../../../design/kit-icons/minus.svg) · [Plus](../../../design/kit-icons/plus.svg)

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/minus.svg" width="24" height="24" alt="Minus"> | Minus | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/plus.svg" width="24" height="24" alt="Plus"> | Plus | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/case-sensitive.svg" width="24" height="24" alt="CaseSensitive"> | CaseSensitive | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/whole-word.svg" width="24" height="24" alt="WholeWord"> | WholeWord | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/close.svg" width="24" height="24" alt="Close"> | Close | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/chevron-left.svg" width="24" height="24" alt="ChevronLeft"> | ChevronLeft | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/chevron-right.svg" width="24" height="24" alt="ChevronRight"> | ChevronRight | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/27-editor-diff.jpg](../../../design/explorer-review/reference/light/27-editor-diff.jpg) | 1141 × 1399 | 188, 228, 1353 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 27-editor-diff](../../../design/explorer-review/reference/light/27-editor-diff.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Editor Diff | 272 | 61 | 107 | 18 |
| Compare two source versions with ordinary or center-facing gutters. | 272 | 100 | 492 | 15 |
| Options | 1066 | 158 | 49 | 14 |
| use gpui_kit::component::{ActiveTheme, Icon | 293 | 261 | 335 | 14 |
| Self { progress: 72. } | 355 | 421 | 171 | 14 |
| fn metric(&amp;self, label: &amp;'static str, v | 324 | 482 | 304 | 12 |
| v_flex() | 355 | 502 | 60 | 12 |
| v_flex() | 831 | 502 | 59 | 12 |
| v_flex() | 355 | 742 | 60 | 12 |
| v_flex() | 831 | 742 | 59 | 12 |
| h_flex() | 418 | 842 | 59 | 12 |
| h_flex() | 894 | 842 | 59 | 12 |
| v_flex() | 480 | 922 | 60 | 12 |
| v_flex() | 956 | 922 | 59 | 12 |
| h_flex() | 418 | 1082 | 59 | 12 |
| h_flex() | 894 | 1082 | 59 | 12 |
| v_flex() | 418 | 1222 | 59 | 12 |
| v_flex() | 893 | 1222 | 60 | 12 |

</details>

### Keyboard commands by focus context

This table lists shared input shortcuts. Both documents allow selection, copying, folding and Find.
Neither document accepts insertion, deletion, cut, paste or replacement.
The Find field accepts a query. Editing that query never changes the source.
The Replace shortcut opens Find in the focused pane. Both panes omit the replacement field.
Kit can assign different actions to the same key in different contexts.
Read each source location from the Kit `crates` directory.

| Key combination | Kit action | Desktop | Source location |
| --- | --- | --- | --- |
| `backspace` | Backspace | Shared | `base/src/input/base/state.rs#L175` |
| `shift-backspace` | Backspace | Shared | `base/src/input/base/state.rs#L176` |
| `ctrl-h` | Backspace | macOS | `base/src/input/base/state.rs#L178` |
| `ctrl-backspace` | Backspace | macOS | `base/src/input/base/state.rs#L180` |
| `delete` | Delete | Shared | `base/src/input/base/state.rs#L181` |
| `shift-delete` | Delete | Shared | `base/src/input/base/state.rs#L182` |
| `cmd-backspace` | Delete To Beginning Of Line | macOS | `base/src/input/base/state.rs#L184` |
| `ctrl-k` | Delete To End Of Line | macOS | `base/src/input/base/state.rs#L186` |
| `cmd-delete` | Delete To End Of Line | macOS | `base/src/input/base/state.rs#L188` |
| `alt-backspace` | Delete To Previous Word Start | macOS | `base/src/input/base/state.rs#L190` |
| `ctrl-backspace` | Delete To Previous Word Start | Other desktops | `base/src/input/base/state.rs#L192` |
| `alt-delete` | Delete To Next Word End | macOS | `base/src/input/base/state.rs#L194` |
| `ctrl-delete` | Delete To Next Word End | Other desktops | `base/src/input/base/state.rs#L196` |
| `enter` | Enter | Shared | `base/src/input/base/state.rs#L197` |
| `shift-enter` | Enter | Shared | `base/src/input/base/state.rs#L205` |
| `escape` | Escape | Shared | `base/src/input/base/state.rs#L225` |
| `up` | Move Up | Shared | `base/src/input/base/state.rs#L226` |
| `down` | Move Down | Shared | `base/src/input/base/state.rs#L227` |
| `ctrl-b` | Move Left | macOS | `base/src/input/base/state.rs#L229` |
| `left` | Move Left | Shared | `base/src/input/base/state.rs#L230` |
| `ctrl-f` | Move Right | macOS | `base/src/input/base/state.rs#L232` |
| `right` | Move Right | Shared | `base/src/input/base/state.rs#L233` |
| `pageup` | Move Page Up | Shared | `base/src/input/base/state.rs#L234` |
| `pagedown` | Move Page Down | Shared | `base/src/input/base/state.rs#L235` |
| `tab` | Indent Inline | Shared | `base/src/input/base/state.rs#L236` |
| `shift-tab` | Outdent Inline | Shared | `base/src/input/base/state.rs#L237` |
| `cmd-]` | Indent | macOS | `base/src/input/base/state.rs#L239` |
| `ctrl-]` | Indent | Other desktops | `base/src/input/base/state.rs#L241` |
| `cmd-[` | Outdent | macOS | `base/src/input/base/state.rs#L243` |
| `ctrl-[` | Outdent | Other desktops | `base/src/input/base/state.rs#L245` |
| `shift-left` | Select Left | Shared | `base/src/input/base/state.rs#L246` |
| `shift-right` | Select Right | Shared | `base/src/input/base/state.rs#L247` |
| `shift-up` | Select Up | Shared | `base/src/input/base/state.rs#L248` |
| `shift-down` | Select Down | Shared | `base/src/input/base/state.rs#L249` |
| `shift-alt-left` | Select Left | Shared | `base/src/input/base/state.rs#L251` |
| `shift-alt-right` | Select Right | Shared | `base/src/input/base/state.rs#L253` |
| `cmd-alt-up` | Add Cursor Above | macOS | `base/src/input/base/state.rs#L256` |
| `cmd-alt-down` | Add Cursor Below | macOS | `base/src/input/base/state.rs#L258` |
| `ctrl-alt-up` | Add Cursor Above | Shared | `base/src/input/base/state.rs#L260` |
| `shift-alt-up` | Add Cursor Above | Shared | `base/src/input/base/state.rs#L262` |
| `ctrl-alt-down` | Add Cursor Below | Shared | `base/src/input/base/state.rs#L264` |
| `shift-alt-down` | Add Cursor Below | Shared | `base/src/input/base/state.rs#L266` |
| `home` | Move Home | Shared | `base/src/input/base/state.rs#L267` |
| `end` | Move End | Shared | `base/src/input/base/state.rs#L268` |
| `ctrl-home` | Move To Start | Other desktops | `base/src/input/base/state.rs#L270` |
| `ctrl-end` | Move To End | Other desktops | `base/src/input/base/state.rs#L272` |
| `ctrl-shift-home` | Select To Start | Other desktops | `base/src/input/base/state.rs#L274` |
| `ctrl-shift-end` | Select To End | Other desktops | `base/src/input/base/state.rs#L276` |
| `shift-home` | Select To Start Of Line | Shared | `base/src/input/base/state.rs#L277` |
| `shift-end` | Select To End Of Line | Shared | `base/src/input/base/state.rs#L278` |
| `ctrl-shift-a` | Select To Start Of Line | macOS | `base/src/input/base/state.rs#L280` |
| `ctrl-shift-e` | Select To End Of Line | macOS | `base/src/input/base/state.rs#L282` |
| `shift-cmd-left` | Select To Start Of Line | macOS | `base/src/input/base/state.rs#L284` |
| `shift-cmd-right` | Select To End Of Line | macOS | `base/src/input/base/state.rs#L286` |
| `alt-shift-left` | Select To Previous Word Start | Shared | `base/src/input/base/state.rs#L288` |
| `ctrl-shift-left` | Select To Previous Word Start | Other desktops | `base/src/input/base/state.rs#L290` |
| `alt-shift-right` | Select To Next Word End | Shared | `base/src/input/base/state.rs#L292` |
| `ctrl-shift-right` | Select To Next Word End | Other desktops | `base/src/input/base/state.rs#L294` |
| `ctrl-cmd-space` | Show Character Palette | macOS | `base/src/input/base/state.rs#L296` |
| `cmd-a` | Select All | macOS | `base/src/input/base/state.rs#L298` |
| `ctrl-a` | Select All | Other desktops | `base/src/input/base/state.rs#L300` |
| `cmd-c` | Copy | macOS | `base/src/input/base/state.rs#L302` |
| `ctrl-c` | Copy | Other desktops | `base/src/input/base/state.rs#L304` |
| `cmd-x` | Cut | macOS | `base/src/input/base/state.rs#L306` |
| `ctrl-x` | Cut | Other desktops | `base/src/input/base/state.rs#L308` |
| `cmd-v` | Paste | macOS | `base/src/input/base/state.rs#L310` |
| `ctrl-v` | Paste | Other desktops | `base/src/input/base/state.rs#L312` |
| `ctrl-a` | Move Home | macOS | `base/src/input/base/state.rs#L314` |
| `cmd-left` | Move Home | macOS | `base/src/input/base/state.rs#L316` |
| `ctrl-e` | Move End | macOS | `base/src/input/base/state.rs#L318` |
| `cmd-right` | Move End | macOS | `base/src/input/base/state.rs#L320` |
| `cmd-z` | Undo | macOS | `base/src/input/base/state.rs#L322` |
| `cmd-shift-z` | Redo | macOS | `base/src/input/base/state.rs#L324` |
| `cmd-up` | Move To Start | macOS | `base/src/input/base/state.rs#L326` |
| `cmd-down` | Move To End | macOS | `base/src/input/base/state.rs#L328` |
| `alt-left` | Move To Previous Word | macOS | `base/src/input/base/state.rs#L330` |
| `alt-right` | Move To Next Word | macOS | `base/src/input/base/state.rs#L332` |
| `ctrl-left` | Move To Previous Word | Other desktops | `base/src/input/base/state.rs#L334` |
| `ctrl-right` | Move To Next Word | Other desktops | `base/src/input/base/state.rs#L336` |
| `cmd-shift-up` | Select To Start | macOS | `base/src/input/base/state.rs#L338` |
| `cmd-shift-down` | Select To End | macOS | `base/src/input/base/state.rs#L340` |
| `ctrl-z` | Undo | Other desktops | `base/src/input/base/state.rs#L342` |
| `ctrl-y` | Redo | Other desktops | `base/src/input/base/state.rs#L344` |
| `cmd-.` | Toggle Code Actions | macOS | `base/src/input/base/state.rs#L346` |
| `ctrl-.` | Toggle Code Actions | Other desktops | `base/src/input/base/state.rs#L348` |
| `cmd-f` | Search | macOS | `base/src/input/base/state.rs#L350` |
| `ctrl-f` | Search | Other desktops | `base/src/input/base/state.rs#L352` |
| `cmd-shift-f` | Replace | macOS | `base/src/input/base/state.rs#L354` |
| `ctrl-h` | Replace | Other desktops | `base/src/input/base/state.rs#L356` |

### Move gutters without losing any changed lines

Both panes use Rust syntax, folding and unwrapped lines. The left header reads “Original · editor_preview.rs”. The right reads “Modified · editor_preview.rs”.

| Line | Original | Modified |
| --- | --- | --- |
| 10 | `progress: 72.` | `progress: 84.` |
| 38 | Everything is moving on schedule. | One milestone needs attention before the release can go ahead, and two reviews are still waiting on it. |
| 44 | `.gap_3()` | `.gap_4()` |
| 51 | `.gap_3()` | `.gap_4()` |

Facing center puts original numbers on the right and modified numbers on the left. Icons before line numbers changes the order within the gutters.

[See the scenarios for Gutter placement changes preserve diff markers](#scenario-reference-1).

### Open Editor Diff from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/27-editor-diff.jpg)

The desktop sidebar places **Editor Diff** at position 27, counting Introduction as the first page.
The filter `editor` returns Editor Diff, Editor in that order. Initially it opens Editor Diff.

[See the scenarios for The exact Editor Diff title opens the comparison editor](#scenario-reference-2).

### Follow the insertion point

With the default blink setting, the focused insertion point is one pixel wide. It alternates visible and hidden phases every 500 milliseconds.
The default setting has no idle cutoff. With steady display, the focused insertion point stays visible.

Kit sources under `crates` — `base/src/input/base/blink_cursor.rs`.

### Live Kit observation on Mac

The Mac exposes two text areas. Both documents are read-only. The original has 72, the schedule sentence and two gap_3 calls.
The modified text has 84, the milestone sentence and two gap_4 calls. Each pane contains the complete document.

### Symbols by state

The search controls use [CaseSensitive](../../../design/kit-icons/case-sensitive.svg) and [WholeWord](../../../design/kit-icons/whole-word.svg) for match options and [Close](../../../design/kit-icons/close.svg) for dismissal.
Use [ChevronLeft](../../../design/kit-icons/chevron-left.svg) and [ChevronRight](../../../design/kit-icons/chevron-right.svg) for match navigation.

Neither pane shows a Replace button. Check each Find row independently.
See `crates/base/src/input/editor/search.rs` lines 166–168 and `crates/component/src/input/search.rs` lines 432–444.

### Text by example and state

| Example or state | Exact Kit text |
| --- | --- |
| Comparison toolbar | Gutter layout |


### Search one pane and keep both documents aligned

The live light Mac window measures 953 × 1038 pixels. The comparison frame spans x 271–936 and y 188–992.
The center rule sits at x 603. The two headings start at x 284 and 616.
Original and Modified each contain 64 source lines. Their text differs only at 10, 38, 44 and 51.
Original matches the [Code example](../../33-editor/features/03-story.md#read-code-and-decorations-at-the-same-width).
The two panes keep long lines on one row. Each line occupies 20 pixels vertically.

The Options menu spans x 729–937 and y 179–303. Gutter layout labels the first group.
Both on left precedes Facing center. Facing center starts checked. Icons before line numbers follows a divider.
With Facing center, the Original line 10 number and minus center near x 566 and 591.
The Modified plus and number center near x 616 and 642. Both marks share y 427.
With Both on left, Original moves its minus to x 284 and its number near x 310.
The Modified gutter stays fixed. The original text now starts near x 342.

[See the scenarios for Each diff pane supports local search and restores aligned scrolling](#scenario-reference-3).

The temporary height difference belongs to the Find row. Keep all four change markers associated with their source lines.

### Compare search results in the two documents

Use Command+F on Mac or Control+F on other desktops.
Find starts with the selected text. With no selection, it can reuse the previous query.
Return moves forward. Shift+Return moves backward. Escape closes Find and returns focus to its pane.
The expected counts below come from the two documents. Start with both match options off.

| Query | Original | Modified | After changing one option |
| --- | --- | --- | --- |
| schedule | 1 | 0 | |
| milestone | 0 | 1 | |
| gap_3 | 2 | 0 | |
| gap_4 | 0 | 2 | |
| progress | 8 | 8 | Case-sensitive matching leaves six in each document. |
| project | 4 | 4 | Whole Word leaves only “Project” on line 37. |

### Compare scrolling with both panes unfolded

Moving the Original gutter moves the numbers, change signs and fold controls together.
The vertical scrollbar stays opposite that gutter. Modified keeps its own gutter and scrollbar.
Scroll vertically with both Find rows closed to compare line positions.
Long lines never wrap. Each pane keeps its own horizontal position.
At the lower limit, blank space follows the closing brace on line 64.
Kit reserves half the visible editor height or three line heights, whichever is larger.
See `crates/base/src/input/base/element.rs` lines 106 and 1138–1156.

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: EditorDiff in the component gallery

  Background:
    Given I use Local or signed Server mode at a width of 640 or 1320 pixels

  Rule: Original · editor_preview.rs and Modified · editor_preview.rs appear above two equally wide panes

    Scenario: Open Editor Diff
      Given I have the component gallery open
      When I open Editor Diff
      Then Original · editor_preview.rs and Modified · editor_preview.rs appear above two equally wide panes
      And line numbers face the center and the Rust text uses matching syntax colors
      And unchanged rows align without red or green change markers

  Rule: The original progress value is 72 and the modified value is 84

    Scenario: Compare line 10
      Given the first source lines are visible
      When I compare line 10
      Then the original progress value is 72 and the modified value is 84
      And a red minus and green plus identify those two rows

  Rule: The original says Everything is moving on schedule.

    Scenario: Compare line 38
      Given the two sources are aligned
      When I compare line 38
      Then the original says Everything is moving on schedule.
      And the replacement reads exactly
        | One milestone needs attention before the release can go ahead, and two reviews are still waiting on it. |

  Rule: Each original gap_3() becomes gap_4() on the right

    Scenario: Compare lines 44 and 51
      Given both revisions are visible
      When I compare lines 44 and 51
      Then each original gap_3() becomes gap_4() on the right
      And the intervening rows retain their original numbers and text

  Rule: Modified follows by the same distance and both headings stay fixed

    Scenario: Scroll Original down 200 pixels
      Given both panes are unfolded at the top with Find closed and at least 200 pixels of vertical travel
      When I scroll Original down 200 pixels
      Then Modified follows by the same distance and both headings stay fixed

  Rule: Original returns to the same first line and both revisions retain their values

    Scenario: Scroll Modified back to the top
      Given both panes are away from the start
      When I scroll Modified back to the top
      Then Original returns to the same first line and both revisions retain their values

  Rule: The right pane follows vertically and keeps its own horizontal position

    Scenario: Scroll the left pane vertically
      Given the right pane has a horizontal offset
      When I scroll the left pane vertically
      Then the right pane follows vertically and keeps its own horizontal position

  Rule: Original moves its numbers, signs and fold controls to the left

    Scenario: Choose gutters on the left
      Given the line numbers face the center
      When I choose gutters on the left
      Then Original moves its numbers, signs and fold controls to the left
      And its vertical scrollbar moves to the right
      And Modified keeps its gutter on the left and line 10 stays aligned

  Rule: The left number column moves to the right of Original and the other stays left of Modified

    Scenario: Choose center-facing gutters
      Given both gutters are on the left
      When I choose center-facing gutters
      Then the left number column moves to the right of Original and the other stays left of Modified

  Rule: Original shows source, minus and number in that order

    Scenario: Choose Icons before line numbers
      Given Facing center is checked and Icons before line numbers is clear
      When I choose Icons before line numbers
      Then Original shows source, minus and number in that order
      And Modified shows number, plus and source in that order

  Rule: The original still shows 72 and the modified version still shows 84

    Scenario: Type in Original
      Given line 10 is visible
      When I type in Original
      Then the original still shows 72 and the modified version still shows 84
      And neither source changes

  Rule: The modified version still shows 84 and the original still shows 72

    Scenario: Type in Modified
      Given line 10 is visible
      When I type in Modified
      Then the modified version still shows 84 and the original still shows 72
      And neither source changes

  Rule: Gutter layout lists Both on left followed by Facing center with only Facing center checked

    Scenario: Read Options
      Given the comparison is open
      When I read Options
      Then Gutter layout lists Both on left followed by Facing center with only Facing center checked
      And Icons before line numbers follows a separator and starts clear

  Rule: Only lines 10, 38, 44 and 51 have marks

    Scenario: Read all change markers
      Given the panes face the center
      When I read all change markers
      Then only lines 10, 38, 44 and 51 have marks
      And Original has red tints and minus signs while Modified has green tints and plus signs on those rows
      And the Minus and Plus drawings use image assets without text substitutes
      And each tint spans one row without a separate background behind the changed words

  Rule: The original scrollbar moves from the left edge to the right

    Scenario: Choose Both on left
      Given the gutters face the center
      When I choose Both on left
      Then the original scrollbar moves from the left edge to the right
      And both source texts keep their independent horizontal positions

  Rule: Each changed row shows its number, then the symbol, then its own source

    Scenario: Enable Icons before line numbers
      Given both gutters are on the left
      When I enable Icons before line numbers
      Then each changed row shows its number, then the symbol, then its own source

  Rule: The sentence ends with “still waiting on it.” before the closing quotation mark, parentheses and comma

    Scenario: Scroll Modified horizontally to the end of line 38
      Given both panes have long lines
      When I scroll Modified horizontally to the end of line 38
      Then the sentence ends with “still waiting on it.” before the closing quotation mark, parentheses and comma
      And the numbers stay fixed and Original does not move horizontally

  Rule: Modified keeps its previous horizontal position

    Scenario: Scroll Original horizontally
      Given Modified shows the right edge
      When I scroll Original horizontally
      Then Modified keeps its previous horizontal position

  Rule: The final closing braces on line 64 remain level

    Scenario: Scroll Modified to the bottom
      Given both panes are unfolded with Find closed and enough space to show more than six rows
      When I scroll Modified to the bottom
      Then the final closing braces on line 64 remain level
      And blank space follows both braces without another change marker

  Rule: The clipboard reads “progress: 72.” without its number or minus sign

    Scenario: Copy from Original
      Given Original has the text “progress: 72.” selected
      When I copy from Original
      Then the clipboard reads “progress: 72.” without its number or minus sign

  Rule: The clipboard reads “progress: 84.” without its number or plus sign

    Scenario: Copy from Modified
      Given Modified has the text “progress: 84.” selected
      When I copy from Modified
      Then the clipboard reads “progress: 84.” without its number or plus sign

  Rule: Original hides the function body while Modified still shows progress 84

    Scenario: Fold the function on line 9 in Original
      Given the new function is expanded in both panes
      When I fold the function on line 9 in Original
      Then Original hides the function body while Modified still shows progress 84

  Rule: Modified hides the function body while Original still shows progress 72

    Scenario: Fold the function on line 9 in Modified
      Given the new function is expanded in both panes
      When I fold the function on line 9 in Modified
      Then Modified hides the function body while Original still shows progress 72

  Rule: Both complete documents still match their opening text

    Scenario Outline: Reject <operation> in <pane>
      Given the progress number on line 10 in <pane> is selected and the clipboard contains 91
      When I <operation> the selected number
      Then both complete documents still match their opening text
      And Original shows 72 and Modified shows 84 with the same four changed lines

      Examples:
        | pane | operation |
        | Original | paste over |
        | Original | cut |
        | Original | delete |
        | Modified | paste over |
        | Modified | cut |
        | Modified | delete |

  Rule: Read the entire Modified document. The complete text matches these lines including indentation

    Scenario: Read the entire Modified document
      Given both panes are open
      When I read the entire Modified document
      Then the complete text matches these lines including indentation
        """
        use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Window, div};
        use gpui_kit::component::{ActiveTheme, Icon, IconName, StyledExt, h_flex, progress::Progress, v_flex};

        pub struct ProjectOverview {
            progress: f32,
        }

        impl ProjectOverview {
            pub fn new() -> Self {
                Self { progress: 84. }
            }

            fn metric(&self, label: &'static str, value: &'static str) -> impl IntoElement {
                v_flex()
                    .gap_1()
                    .p_4()
                    .rounded(cx.theme().radius_lg)
                    .border_1()
                    .child(div().text_sm().child(label))
                    .child(div().text_2xl().font_semibold().child(value))
            }
        }

        impl Render for ProjectOverview {
            fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                v_flex()
                    .size_full()
                    .gap_5()
                    .p_6()
                    .child(
                        h_flex()
                            .items_center()
                            .justify_between()
                            .child(
                                v_flex()
                                    .gap_1()
                                    .child(div().text_2xl().font_semibold().child("Project overview"))
                                    .child(div().text_sm().child("One milestone needs attention before the release can go ahead, and two reviews are still waiting on it.")),
                            )
                            .child(Icon::new(IconName::ChartNoAxesCombined)),
                    )
                    .child(
                        h_flex()
                            .gap_4()
                            .child(self.metric("Open tasks", "24"))
                            .child(self.metric("Completed", "86%"))
                            .child(self.metric("Contributors", "12")),
                    )
                    .child(
                        v_flex()
                            .gap_4()
                            .p_4()
                            .rounded(cx.theme().radius_lg)
                            .bg(cx.theme().muted)
                            .child(
                                h_flex()
                                    .justify_between()
                                    .child("Release progress")
                                    .child(format!("{}%", self.progress)),
                            )
                            .child(Progress::new("release").value(self.progress)),
                    )
            }
        }
        """

  Rule: Read the entire Original document. The complete text matches these lines including indentation

    Scenario: Read the entire Original document
      Given both panes are open
      When I read the entire Original document
      Then the complete text matches these lines including indentation
        """
        use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Window, div};
        use gpui_kit::component::{ActiveTheme, Icon, IconName, StyledExt, h_flex, progress::Progress, v_flex};

        pub struct ProjectOverview {
            progress: f32,
        }

        impl ProjectOverview {
            pub fn new() -> Self {
                Self { progress: 72. }
            }

            fn metric(&self, label: &'static str, value: &'static str) -> impl IntoElement {
                v_flex()
                    .gap_1()
                    .p_4()
                    .rounded(cx.theme().radius_lg)
                    .border_1()
                    .child(div().text_sm().child(label))
                    .child(div().text_2xl().font_semibold().child(value))
            }
        }

        impl Render for ProjectOverview {
            fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                v_flex()
                    .size_full()
                    .gap_5()
                    .p_6()
                    .child(
                        h_flex()
                            .items_center()
                            .justify_between()
                            .child(
                                v_flex()
                                    .gap_1()
                                    .child(div().text_2xl().font_semibold().child("Project overview"))
                                    .child(div().text_sm().child("Everything is moving on schedule.")),
                            )
                            .child(Icon::new(IconName::ChartNoAxesCombined)),
                    )
                    .child(
                        h_flex()
                            .gap_3()
                            .child(self.metric("Open tasks", "24"))
                            .child(self.metric("Completed", "86%"))
                            .child(self.metric("Contributors", "12")),
                    )
                    .child(
                        v_flex()
                            .gap_3()
                            .p_4()
                            .rounded(cx.theme().radius_lg)
                            .bg(cx.theme().muted)
                            .child(
                                h_flex()
                                    .justify_between()
                                    .child("Release progress")
                                    .child(format!("{}%", self.progress)),
                            )
                            .child(Progress::new("release").value(self.progress)),
                    )
            }
        }
        """

  Rule: Original reads source, number, minus and Modified reads plus, number, source

    Scenario: Disable the icons option with Facing center
      Given Icons before line numbers is enabled with Facing center
      When I disable the icons option with Facing center
      Then Original reads source, number, minus and Modified reads plus, number, source

  Rule: Each changed row shows its symbol, number and source in that order

    Scenario: Disable the icons option with Both on left
      Given Icons before line numbers is enabled with Both on left
      When I disable the icons option with Both on left
      Then each changed row shows its symbol, number and source in that order

  Rule: Line 38 stays on one row and its heading and gutter stay fixed

    Scenario: Scroll across the modified schedule sentence
      Given both panes are narrow
      When I scroll across the modified schedule sentence
      Then line 38 stays on one row and its heading and gutter stay fixed
      And the full sentence ends with “waiting on it.”

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Page | Compare two source versions with ordinary or center-facing gutters. |

  Rule: Drag the Original scrollbar thumb toward the bottom. The same line remains level across both panes before I release the thumb

    Scenario: Drag the Original scrollbar thumb toward the bottom
      Given both panes are unfolded at the top with Find closed
      When I drag the Original scrollbar thumb toward the bottom
      Then the same line remains level across both panes before I release the thumb

  Rule: Both panes show line 1 before release and the headings remain fixed

    Scenario: Drag the Modified scrollbar thumb to the top
      Given both panes are unfolded near the bottom with Find closed
      When I drag the Modified scrollbar thumb to the top
      Then both panes show line 1 before release and the headings remain fixed

  Rule: Only Original shows a Find row below its heading

    Scenario: Open an empty Find row in Original
      Given both Find rows are closed
      And Original has focus without a selection or a previous query
      And both panes show line 1
      When I open Find
      Then only Original shows a Find row below its heading
      And the counter reads 0/0 and both navigation arrows are unavailable
      And the row has case and whole word controls without a Replace button
      And the first line moves down only in Original

  Rule: The active pane shows the query with its text selected

    Scenario Outline: Find the selected text in <pane>
      Given both Find rows are closed
      And I select “<text>” on line 10 of <pane>
      When I open Find
      Then the query in <pane> contains “<text>” with its text selected
      And the counter reads 1/1
      And the other pane has no Find row

      Examples:
        | pane     | text          |
        | Original | progress: 72. |
        | Modified | progress: 84. |

  Rule: Search the active pane for “query” without changing the other revision. The counter shows the number of matches

    Scenario Outline: Search <pane> for “<query>” without changing the other revision
      Given only <pane> has Find open with an empty query
      When I enter “<query>” in Find
      Then the counter reads <count>
      And the other pane has no highlighted match

      Examples:
        | pane     | query     | count |
        | Original | schedule  | 1/1   |
        | Modified | schedule  | 0/0   |
        | Original | milestone | 0/0   |
        | Modified | milestone | 1/1   |

  Rule: Original reveals “schedule” on line 38

    Scenario: Reveal the end of the schedule sentence
      Given Original shows 1/1 for “schedule” outside the visible width
      And both panes have room to scroll down to line 38
      When I press Return in Find
      Then Original reveals “schedule” on line 38
      And both panes move by the same vertical distance
      And Modified keeps its horizontal position

  Rule: Find closes and Original regains focus

    Scenario: Return focus to Original after Find
      Given Original shows “schedule” on line 38 with Find open
      And the full end of the schedule sentence is visible
      And Modified has no Find row and both panes are unfolded
      When I press Escape
      Then Find closes and Original regains focus
      And the two rows on line 38 align again
      And the end of the schedule sentence remains visible

  Rule: Six matches remain and neither capitalized “Progress” matches

    Scenario: Match case in Original
      Given Original shows eight matches for “progress” with both filters off
      When I enable case-sensitive matching
      Then six matches remain and neither capitalized “Progress” matches

  Rule: Only “Project” in “Project overview” matches on line 37

    Scenario: Find whole words in Modified
      Given Modified shows four matches for “project” with both filters off
      When I enable Whole Word
      Then only “Project” in “Project overview” matches on line 37

  Rule: The active match moves to the expected line

    Scenario Outline: Move between repeated matches in <pane> with <key>
      Given Find in <pane> highlights “<query>” on line <start>
      When I press <key> in Find
      Then the active match moves to line <end>
      And the counter reads <count>

      Examples:
        | pane     | query | start | key          | end | count |
        | Original | gap_3 | 44    | Return       | 51  | 2/2   |
        | Original | gap_3 | 51    | Shift+Return | 44  | 1/2   |
        | Modified | gap_4 | 44    | Return       | 51  | 2/2   |
        | Modified | gap_4 | 51    | Shift+Return | 44  | 1/2   |

  Rule: Find opens with “84” selected and the counter reads 1/1

    Scenario: Reject replacement in Modified
      Given Modified has focus with “84” selected on line 10
      When I press the Replace shortcut
      Then Find opens with “84” selected and the counter reads 1/1
      And no replacement field appears
      And Modified still shows 84 and Original still shows 72
```

<!-- gallery-cases-end -->

```gherkin
Feature: EditorDiff Gallery story

  Rule: The user can compare synchronized scrolling

    Scenario: Compare synchronized scrolling
      Given the Editor Diff panes show the same start position with mirrored gutters
      When I scroll Original
      Then Modified follows and the original and modified contents are intact

  Rule: Compare both revisions of editor_preview.rs

    Scenario: Open the comparison
      Given I open the component gallery in English
      When I choose Editor Diff
      Then Options sits above equal panes labeled Original · editor_preview.rs and Modified · editor_preview.rs
      And only lines 10, 38, 44 and 51 show a red minus and a green plus

    Scenario: Copy a changed value
      Given I select progress: 84. in Modified
      When I copy the selection
      Then the clipboard reads progress: 84. without a number or a plus sign
```

<a id="scenario-reference-1"></a>

### Kit reference – Gutter placement changes preserve diff markers

```gherkin
Rule: Gutter placement changes preserve diff markers
Scenario: Move gutters without losing any changed lines
  Given the two gutters face the center
  When I select Both on left in Options
  Then each pane shows its line numbers at its left edge
  And the four marked line pairs retain their original and modified text
```

<a id="scenario-reference-2"></a>

### Kit reference – The exact Editor Diff title opens the comparison editor

```gherkin
Rule: The exact Editor Diff title opens the comparison editor
Scenario: Choose Editor Diff among matching titles
  Given the sidebar search contains "editor"
  When I choose the row named "Editor Diff"
  Then the highlighted row, heading and status name all read "Editor Diff"
  And the sidebar search still contains "editor"
  And the body shows the Editor Diff example
```

<a id="scenario-reference-3"></a>

### Kit reference – Each diff pane supports local search and restores aligned scrolling

```gherkin
Rule: Each diff pane supports local search and restores aligned scrolling
Scenario: Find a word in Original alone
  Given Both on left is active and Original has focus without a selection or a previous query
  When I press Command+F
  Then a Find row opens below the Original heading only
  And the empty counter reads 0/0 with both arrows dimmed
  And Original line 10 moves down by 41 pixels
  And Modified line 10 stays at y 427

Scenario: Reveal a match beyond the right edge
  Given I type schedule into the Original search and the counter reads 1/1
  When I press Return
  Then Original exposes the highlighted word near the end of line 38
  And the top visible source line in both panes is 5
  And Modified retains its own horizontal position
  And the red line 38 centers near y 934 and the green line near y 893

Scenario: Restore vertical alignment
  Given the search exposes schedule on line 38
  When I press Escape
  Then the Find row disappears
  And both changed rows align near y 893
  And the original sentence remains horizontally scrolled to its ending
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Compare synchronized scrolling | Modified follows and the original and modified contents are intact. |

## Scope

Own the example setup and observation needed to compare synchronized scrolling. The base and themed features own reusable behavior.

## Laws

L1. A scroll update preserves the horizontal offset of the receiving pane.

## Invariants

I1. The two source buffers remain distinct.

## Kit sections and images

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Changed lines | Place a danger Minus on removed lines and a success Plus on added lines. Keep markers with their source when gutter placement changes. |

### Light · Options, Original and Modified editor_preview.rs with center-facing gutters

[![Light · Options, Original and Modified editor_preview.rs with center-facing gutters](../../../design/explorer-review/reference/light/27-editor-diff.jpg)](../../../design/explorer-review/reference/light/27-editor-diff.jpg)

<!-- end Kit sections -->

## Verification

Run the case in the preview and detail where available. Record each result for Local and signed Server modes. See the [proposed plan](../plans/03-story.md).

## Named acceptance checks

Use the [section measurements](../checks/04-acceptance/visuals.md) and [gallery scenarios](#scenarios).
Check the page title and description, Options menu, both pane labels, complete sources, marks, gutters, copying and rejected edits.
Check both scroll directions, independent horizontal movement, folding and dragging before release.
