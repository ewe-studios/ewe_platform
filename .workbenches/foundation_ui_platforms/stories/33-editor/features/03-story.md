# Editor · Gallery story

## Context

The Kit registers [EditorStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L94) for Editor. The [source record](../research/01-source.md) lists the example and its visual references.

<!-- kit-reference-start -->
## Kit reference for Editor

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/editor_story.rs`.

Page title — **Editor**

Page description — “Code editor with theme-aware syntax highlighting and folding.”

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[Plus](../../../design/kit-icons/plus.svg) · [Minus](../../../design/kit-icons/minus.svg) · [StarFill](../../../design/kit-icons/star-fill.svg)

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/plus.svg" width="24" height="24" alt="Plus"> | Plus | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/minus.svg" width="24" height="24" alt="Minus"> | Minus | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/star-fill.svg" width="24" height="24" alt="StarFill"> | StarFill | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/case-sensitive.svg" width="24" height="24" alt="CaseSensitive"> | CaseSensitive | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/whole-word.svg" width="24" height="24" alt="WholeWord"> | WholeWord | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/replace.svg" width="24" height="24" alt="Replace"> | Replace | 24 × 24 | 2 |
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
| [light/28-editor.jpg](../../../design/explorer-review/reference/light/28-editor.jpg) | 1141 × 1399 | 200, 1353 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 28-editor](../../../design/explorer-review/reference/light/28-editor.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Editor | 272 | 61 | 63 | 18 |
| Code editor with theme-aware syntax highlighting and folding. | 272 | 99 | 448 | 16 |
| Code | 272 | 163 | 33 | 11 |
| Options | 1066 | 164 | 49 | 14 |
| v_flex}; | 326 | 253 | 59 | 13 |
| Self { progress: 72. } | 389 | 413 | 171 | 14 |
| v_flex() | 389 | 494 | 59 | 12 |
| v_flex() | 389 | 734 | 59 | 12 |
| h_flex() | 452 | 834 | 59 | 12 |
| v_flex() | 514 | 914 | 59 | 12 |
| h_flex() | 452 | 1074 | 59 | 12 |
| v_flex() | 451 | 1214 | 60 | 12 |
| h_flex() | 514 | 1334 | 59 | 12 |

</details>

### Keyboard commands by focus context

A command applies while its control has focus and the action is available.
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

### Protect the source in Readonly mode

Start on the first tab with editing enabled. The Rust example uses editor_preview.rs with 72 as its progress value.
Options separates Readonly, Font family, Font size and Completion highlight. The completion choices are Prefix, Contains and Characters.

[See the scenarios for Readonly mode protects the source text](#scenario-reference-1).

### Open Editor from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/28-editor.jpg)

The desktop sidebar places **Editor** at position 28, counting Introduction as the first page.
The filter `editor` returns Editor Diff, Editor in that order. Initially it opens Editor Diff.

[See the scenarios for The exact Editor title opens the code editor gallery](#scenario-reference-2).

### Follow the insertion point

With the default blink setting, the focused insertion point is one pixel wide. It alternates visible and hidden phases every 500 milliseconds.
The default setting has no idle cutoff. With steady display, the focused insertion point stays visible.

Kit sources under `crates` — `base/src/input/base/blink_cursor.rs`.

### Live Kit observation on Mac

The first tab group reads Code, Decorations and Completions. Code alone starts selected. Options precedes a single editor containing ProjectOverview.

### Symbols by state

The search controls use [CaseSensitive](../../../design/kit-icons/case-sensitive.svg) and [WholeWord](../../../design/kit-icons/whole-word.svg) for match options, [Replace](../../../design/kit-icons/replace.svg) for replacement and [Close](../../../design/kit-icons/close.svg) for dismissal.
Use [ChevronLeft](../../../design/kit-icons/chevron-left.svg) and [ChevronRight](../../../design/kit-icons/chevron-right.svg) for match navigation.

Kit source under `crates/component/src` — `input/search.rs`.

### Read Code and Decorations at the same width

In the 953 × 1038 light Mac window, the Code frame spans x 271–936 and y 200–992.
The active tab has a dark underline. The first line number centers near x 298 and source text starts near x 326.
The complete 64-line Code example equals Original in [Editor Diff](../../34-editor-diff/features/03-story.md#search-one-pane-and-keep-both-documents-aligned).
At the default 13-pixel font, lines 1, 2, 13 and 25 wrap. Continuation lines have no repeated number.
The first line wraps before `Window, div};`. The second wraps before `progress::Progress, v_flex};`.

Options starts with Readonly off. The Font family group offers Theme default, Menlo, Consolas and Monaco.
Font size offers 11px, 13px, 16px and 20px. Theme default and 13px start checked.
Completion highlight offers Prefix, Contains and Characters. Prefix starts checked.

The Decorations tab has twelve lines. Text begins at x 350 after the gutter at the left.
The first line centers at y 219. Successive lines advance 20 pixels. Blank lines 5, 7 and 9 preserve their height.

| Line | Text | Appearance |
| ---: | --- | --- |
| 1 | Decoration styles | Bold red text over pale yellow |
| 2 | Color highlights important text. | Green emphasized Color |
| 3 | Italic adds emphasis. | Cyan slanted Italic and an amber change strip |
| 4 | Underline marks review text. | Yellow wave below Underline and a green change strip |
| 6 | Fill: marks a tracked range. | Gray fill on the words after the colon |
| 8 | Frame: outlines a tracked range. | Thin dark box around the words after the colon |
| 10 | Added: a line background and a gutter icon. | Green plus on a pale green line |
| 11 | Removed: asked again on every frame. | Red minus on a pale red line |
| 12 | Bookmark: a gutter icon alone. | Cyan filled star with no full-line tint |

The red deletion mark sits immediately before Fill. Repeat the amber, green and red marks at the right edge.
At this width the left marks sit near x 279 and the right marks near x 922.

### Compare completion matching and insertion

Selecting Completions shows “Type fl or log to compare highlights.” above an empty numbered line.
The editor starts at y 228. The completion menu starts near y 261. It has a pale selected row and blue matching letters.
The live Mac preview shows all six results below. Each query starts on an empty or fully selected line.
With Contains, the single row for fl spans x 336–657 and y 261–296.
The two rows for log span x 344–665 and y 261–324.

| Mode | Query | Results from top to bottom |
| --- | --- | --- |
| Prefix | fl | flag |
| Prefix | log | No matching word |
| Contains | fl | flag |
| Contains | log | dialog_log, catalog |
| Characters | fl | flag, profile, file_loader, fallback |
| Characters | log | dialog_log, catalog |

[See the scenarios for Editor completions preserve match order and insert the selected text](#scenario-reference-3).

In the live window the four-row menu spans approximately x 336–657 and y 261–380.
The two-row menu for log starts eight pixels farther right and ends near y 324.


### Filter and dismiss suggestions

[See the scenarios for Substring completions leave text intact until the user selects one](#scenario-reference-4).

### Search and fold the read-only document

These measurements use the live 953 × 1038 Mac window, Code, Theme default and 13px.
Enable Readonly in Options. The editor begins at (271, 200).
Command+F inserts a 41-pixel search strip. The first text baseline moves down with the document.
At y 221, read left to right from the query to Aa, Whole Word, previous, next, count and close.
The two filter centers sit near x 700 and 716. The arrows sit near x 750 and 778.
The count starts at x 795. The close cross sits near x 914.

[See the scenarios for A locked editor supports search and folding while protecting source text](#scenario-reference-5).

### Editing checks that still need live evidence

These expectations come from Kit source. Capture the selection, the folded lines and the completion menu separately.
The source requests a 420 pixel tab strip. Check the visible underline and Options alignment at each window width.
At 1141 by 1399 the second import wraps. At 1600 by 1200 both imports fit on single rows.

- Drag across 72 on line 10. Replace only those digits. Undo and redo with Command+Z and Command+Shift+Z on Mac.
- Double-click ProjectOverview to select the word. Triple-click to select the line. Shift-click to extend the selection.
- For inline indentation, place the caret immediately before Self. Tab adds four spaces there.
- Fold lines 9 through 11. Keep both boundary lines visible. Expand before testing insertion and undo separately.
- Check the family name against installed fonts. A menu check alone cannot establish which font draws the text.
- Open Options with suggestions visible. Check whether the list stays open before expecting the new matching mode to refresh it.
- Compare each draft before and after changing tabs. Check selection and undo separately.
- Verify history after enabling Readonly. The active editor clears its undo and redo history when it stops accepting edits.

Read `crates/story/src/stories/editor_story.rs` lines 422–513 for the menu and toolbar.
Under `crates/base/src/input/`, see `base/state.rs` lines 1601–1614 and 3052–3107 and `base/undo_manager.rs` lines 344–350.
See `editor/indent.rs` lines 312–324 and 411–448 and `editor/display_map/fold_map.rs` lines 440–450.

### Kit window at 1600 × 1200

The tab labels start at the left. Align Options with the right edge of the document.
The button spans x 1515–1583 and y 158–181. The menu spans x 1409–1584 and y 185–627.
Keep the menu above the document without moving the tabs or text.
Code and Decorations start at y 200. The instruction moves the Completions frame down to y 228.
With Prefix active, type fl. Return inserts flag. Command+Z restores fl.
The open Options image shows the restored text.

![Code opens with a numbered ProjectOverview document.](../../../design/explorer-review/reference/states/kit-editor-code.png)

![Decorations adds gutter icons, range marks and two tinted rows.](../../../design/explorer-review/reference/states/kit-editor-decorations.png)

![Completions begins with an instruction above line 1.](../../../design/explorer-review/reference/states/kit-editor-completions.png)

![Prefix offers flag for fl below the caret.](../../../design/explorer-review/reference/states/kit-editor-fl.png)

![Options opens below the right edge of the toolbar.](../../../design/explorer-review/reference/states/kit-editor-options.png)

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: Editor in the component gallery

  Background:
    Given I repeat the example in Local and signed Server modes

  Rule: Code is selected beside Decorations and Completions with Options on the right

    Scenario: Open Editor
      Given I have the component gallery open
      When I open Editor
      Then Code is selected beside Decorations and Completions with Options on the right
      And the numbered source begins with the Kit imports and defines ProjectOverview
      And line 10 sets progress to 72 and line 38 contains the original schedule message
      And keywords, numbers and strings use distinct readable treatments
      And the active underline sits below Code and Options aligns with the right edge of the editor
      And the editor fills the remaining height below the toolbar

  Rule: The edit changes only the progress value and the caret follows 84

    Scenario: Replace 72 with 84 on line 10
      Given the editable Code document has only 72 selected on line 10
      When I replace 72 with 84 on line 10
      Then the edit changes only the progress value and the caret follows 84

  Rule: The complete original source returns with 72 and the larger font remains

    Scenario: Undo the text edit
      Given the edited source uses a larger font
      When I undo the text edit
      Then the complete original source returns with 72 and the larger font remains

  Rule: Insert x in the document. The value becomes x72 and the rest of the line stays unchanged

    Scenario: Insert x in the document
      Given the original source has returned with the caret just before 72
      When I insert x in the document
      Then the value becomes x72 and the rest of the line stays unchanged

  Rule: Line 10 disappears and the visible numbers run 9, 11, 12 and 13

    Scenario: Fold the function
      Given the new function spans lines 9 through 11
      And the caret follows new before the opening parenthesis
      And the pointer rests in the gutter beside the current line 9
      When I press the downward chevron beside line 9
      Then line 10 disappears and the visible numbers run 9, 11, 12 and 13
      And the closing brace stays visible on line 11
      And the right chevron replaces the downward chevron without changing the source

  Rule: Line 10 returns with its original indentation and progress value 72 followed by the closing brace on line 11

    Scenario: Expand the function
      Given the new function is folded at line 9
      And the caret follows new before the opening parenthesis
      When I click the right chevron beside line 9
      Then line 10 returns with its original indentation and progress value 72 followed by the closing brace on line 11

  Rule: Only new() changes to newx()

    Scenario: Edit after expanding the constructor
      Given the expanded line 9 has the caret between new and the opening parenthesis
      When I type x
      Then only new() changes to newx()

  Rule: The constructor reads new() again and the original source returns

    Scenario: Undo the constructor edit
      Given my last edit changes new() to newx()
      When I press Command+Z on Mac
      Then the constructor reads new() again and the original source returns

  Rule: The document starts with Decoration styles

    Scenario: Choose Decorations
      Given the code contains an unsaved edit
      When I choose Decorations
      Then the document starts with Decoration styles
      And Color, Italic and Underline have distinct treatments
      And Fill highlights a range and Frame outlines another
      And Added and Removed have different line marks and Bookmark has only a gutter icon

  Rule: The prior edit from 72 to 84 remains and the decoration sample does not replace it

    Scenario: Return to Code
      Given I changed 72 to 84 in Code before selecting Decorations
      When I return to Code
      Then the prior edit from 72 to 84 remains and the decoration sample does not replace it

  Rule: Readonly starts clear and the font choices include Menlo, Consolas and Monaco

    Scenario: Read the editor choices
      Given Options is open
      When I read the editor choices
      Then Readonly starts clear and the font choices include Menlo, Consolas and Monaco
      And font sizes include 11, 13, 16 and 20
      And completion matching offers Prefix, Contains and Characters

  Rule: The full source stays unchanged and the text remains selectable

    Scenario: Try to type in Code
      Given Readonly is checked
      When I try to type in Code
      Then the full source stays unchanged and the text remains selectable

  Rule: The text grows and all 64 lines retain every character

    Scenario: Choose size 20
      Given the full project example is at size 11
      When I choose size 20
      Then the text grows and all 64 lines retain every character

  Rule: Flag appears with fl highlighted and profile is absent

    Scenario: Type fl
      Given Completions uses Prefix
      When I type fl
      Then flag appears with fl highlighted and profile is absent

  Rule: Dialog_log and catalog appear with their matching letters highlighted

    Scenario: Type log
      Given Completions uses Contains
      When I type log
      Then dialog_log and catalog appear with their matching letters highlighted

  Rule: Flag, profile, file_loader and fallback match in order with the matching letters highlighted

    Scenario: Type fl in Characters mode
      Given Completions uses Characters
      When I type fl in Characters mode
      Then flag, profile, file_loader and fallback match in order with the matching letters highlighted

  Rule: The chosen word replaces the query once and the suggestions close

    Scenario: Accept the suggestion
      Given a completion is highlighted
      When I accept the suggestion
      Then the chosen word replaces the query once and the suggestions close

  Rule: Line 2 continues with only “v_flex};” without an extra line number

    Scenario: Read the full project example
      Given Code uses the default font in a 1141 by 1399 window
      When I read the full project example
      Then line 2 continues with only “v_flex};” without an extra line number
      And lines 45 to 47 pair Open tasks with 24, Completed with 86% and Contributors with 12
      And Release progress follows and the source ends on line 64

  Rule: The first two imports each fit on one row

    Scenario: Read Code at the wider size
      Given the gallery window measures 1600 by 1200 with the default font
      When I open Editor
      Then the first two imports each fit on one row
      And the Code frame starts at x 271 and y 200

  Rule: The comment has a different color from 72 and the fn keyword on line 9

    Scenario: Append the comment // ready
      Given line 10 contains progress 72
      When I append the comment // ready
      Then the comment has a different color from 72 and the fn keyword on line 9

  Rule: Only the progress value returns to 84

    Scenario: Redo the edit
      Given the edit from 72 to 84 has been undone
      When I redo the edit
      Then only the progress value returns to 84

  Rule: Pasting in an empty field gives ProjectOverview without the line number

    Scenario: Copy the selection
      Given the word ProjectOverview is selected
      When I copy the selection
      Then pasting in an empty field gives ProjectOverview without the line number

  Rule: The text starts after twelve spaces

    Scenario: Indent the line with Tab
      Given the caret sits after eight spaces immediately before Self on line 10
      When I indent the line with Tab
      Then the text starts after twelve spaces

  Rule: The indentation returns to eight spaces without changing the text

    Scenario: Press Shift and Tab
      Given the caret sits after twelve spaces immediately before Self on line 10
      When I press Shift and Tab
      Then the indentation returns to eight spaces without changing the text

  Rule: The match highlights only those words on line 45

    Scenario: Find Open tasks
      Given Code is active
      When I find Open tasks
      Then the match highlights only those words on line 45

  Rule: Only the label changes and its value stays 24

    Scenario: Replace it with Remaining tasks
      Given Code is editable and Open tasks is the selected search result
      When I replace it with Remaining tasks
      Then only the label changes and its value stays 24

  Rule: The search closes and the source keeps its last edit

    Scenario: Press Escape in Find
      Given Find is open
      When I press Escape in Find
      Then the search closes and the source keeps its last edit

  Rule: Readonly is clear above Font family, Font size and Completion highlight in that order

    Scenario: Open Options
      Given the font settings are unchanged
      When I open Options
      Then Readonly is clear above Font family, Font size and Completion highlight in that order
      And Theme default, the theme monospace size (13 in the light example) and Prefix are the only checked values

  Rule: The original font returns and the active text and selection survive

    Scenario: Select Theme default
      Given a named font is active
      When I select Theme default
      Then the original font returns and the active text and selection survive

  Rule: Decoration styles is bold with danger-colored letters on a pale warning background

    Scenario: Compare the first four lines
      Given Decorations is open
      When I compare the first four lines
      Then Decoration styles is bold with danger-colored letters on a pale warning background
      And Color is bold, green and italic, Italic uses italic information text and Underline has a two-pixel wavy warning line

  Rule: Only “marks a tracked range.” has a fill and only “outlines a tracked range.” has a frame

    Scenario: Compare Fill and Frame
      Given the decoration document is visible
      When I compare Fill and Frame
      Then only “marks a tracked range.” has a fill and only “outlines a tracked range.” has a frame

  Rule: Added has a green background with a plus and Removed a red background with a minus

    Scenario: Compare their icons
      Given the last three decoration rows are visible
      When I compare their icons
      Then Added has a green background with a plus and Removed a red background with a minus
      And Bookmark shows a cyan filled star in the light theme without a row tint
      And rows 10, 11 and 12 use Plus, Minus and StarFill in success, danger and information colors
      And the first two row tints use 12 percent opacity

  Rule: The added, removed and bookmark marks follow their original text down one row

    Scenario: Insert one line before Added
      Given the decoration example is editable
      When I insert one line before Added
      Then the added, removed and bookmark marks follow their original text down one row

  Rule: The plus and the corresponding line tint disappear

    Scenario: Delete the Added: prefix
      Given an Added line is marked
      When I delete the Added: prefix
      Then the plus and the corresponding line tint disappear

  Rule: The plus and line tint disappear from line 10

    Scenario: Move the Added prefix away from the line start
      Given Added: starts line 10 in Decorations
      When I insert a space before Added:
      Then the plus and line tint disappear from line 10
      And Removed and Bookmark keep their marks

  Rule: The empty field sits below “Type fl or log to compare highlights.”

    Scenario: Open Completions
      Given the completion tab has no draft
      When I open Completions
      Then the empty field sits below “Type fl or log to compare highlights.”

  Rule: Only flag appears with its first two letters highlighted

    Scenario: Type FL
      Given Contains is selected
      When I type FL
      Then only flag appears with its first two letters highlighted

  Rule: Dialog_log highlights its first log and catalog highlights its last three letters

    Scenario: Type LOG
      Given Contains is selected
      When I type LOG
      Then dialog_log highlights its first log and catalog highlights its last three letters

  Rule: File_loader highlights its first f and the first l separately

    Scenario: Enter fl
      Given Characters is selected
      When I enter fl
      Then file_loader highlights its first f and the first l separately
      And the rows read flag, profile, file_loader and fallback in that order

  Rule: The list closes and fl remains in the field

    Scenario: Press Escape in completions
      Given the suggestion list is open for fl
      When I press Escape in completions
      Then the list closes and fl remains in the field

  Rule: Press Enter in completions. The field reads flag with the caret after g

    Scenario: Press Enter in completions
      Given flag is selected for fl
      When I press Enter in completions
      Then the field reads flag with the caret after g

  Rule: Catalog replaces the query once and the caret follows its final g

    Scenario: Click catalog
      Given Contains shows dialog_log above catalog for log
      When I click catalog
      Then catalog replaces the query once and the caret follows its final g

  Rule: The suggestions expand from flag to flag, profile, file_loader and fallback without changing fl

    Scenario: Change the matching mode to Characters
      Given the list for fl uses Prefix and stays open while I choose a mode
      When I change the matching mode to Characters
      Then the suggestions expand from flag to flag, profile, file_loader and fallback without changing fl

  Rule: Line 1 still reads fl and no list opens

    Scenario: Change matching with a dismissed list
      Given Prefix has a closed list and line 1 contains fl
      When I choose Characters
      Then line 1 still reads fl and no list opens

  Rule: The complete suggestion list in order is the matching suggestions

    Scenario Outline: Match <query> with <mode>
      Given the completion field is empty in <mode> mode
      When I enter <query>
      Then the complete suggestion list in order is <matches>

      Examples:
        | mode | query | matches |
        | Prefix | FL | flag |
        | Prefix | log | empty |
        | Contains | fl | flag |
        | Contains | log | dialog_log, catalog |
        | Characters | fl | flag, profile, file_loader, fallback |
        | Characters | LOG | dialog_log, catalog |
        | Prefix | zzz | empty |
        | Contains | zzz | empty |
        | Characters | zzz | empty |

  Rule: Only the selected size is checked and the source uses that size

    Scenario Outline: Set editor size to <size>
      Given the full project source is open at the default size
      When I choose <size> in Font size
      Then only <size> is checked and the source uses that size
      And the complete text remains unchanged

      Examples:
        | size |
        | 11 |
        | 13 |
        | 16 |
        | 20 |

  Rule: Read the entire Code document. The complete text matches these lines including indentation

    Scenario: Read the entire Code document
      Given Code is open without edits
      When I read the entire Code document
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

  Rule: Read every decoration example. The complete text matches these lines including indentation

    Scenario: Read every decoration example
      Given Decorations is open without edits
      When I read every decoration example
      Then the complete text matches these lines including indentation
        """
        Decoration styles
        Color highlights important text.
        Italic adds emphasis.
        Underline marks review text.

        Fill: marks a tracked range.

        Frame: outlines a tracked range.

        Added: a line background and a gutter icon.
        Removed: asked again on every frame.
        Bookmark: a gutter icon alone.
        """

  Rule: Italic has a modification mark, Underline an addition mark and Fill a deletion mark at its start

    Scenario: Compare the margin and scrollbar marks
      Given Decorations is visible
      When I compare the margin and scrollbar marks
      Then Italic has a modification mark, Underline an addition mark and Fill a deletion mark at its start
      And the left lane of the right scrollbar repeats the three marks at 60 percent opacity

  Rule: Only line 10 changes from 72 to 84 and the caret follows 84

    Scenario: Paste 84 into Code
      Given the source is editable and 72 is selected
      When I paste 84 into Code
      Then only line 10 changes from 72 to 84 and the caret follows 84

  Rule: The option clears and Code accepts text again

    Scenario: Turn Readonly off
      Given Readonly is enabled
      When I turn Readonly off
      Then the option clears and Code accepts text again

  Rule: Only the first log in dialog_log and the final log in catalog have emphasis

    Scenario: Inspect the matched spans
      Given Contains shows dialog_log followed by catalog for log
      When I inspect the matched spans
      Then only the first log in dialog_log and the final log in catalog have emphasis

  Rule: Flag emphasizes 1 and 2, profile 4 and 6, file_loader 1 and 3, fallback 1 and 3

    Scenario: Read the highlighted positions counting from one
      Given Characters shows results for fl
      When I read the highlighted positions counting from one
      Then flag emphasizes 1 and 2, profile 4 and 6, file_loader 1 and 3, fallback 1 and 3

  Rule: Catalog becomes highlighted while the field still reads log

    Scenario: Press Down in suggestions
      Given dialog_log is highlighted for log in Contains
      When I press Down in suggestions
      Then catalog becomes highlighted while the field still reads log

  Rule: Dialog_log becomes highlighted while the field still reads log

    Scenario: Press Up in suggestions
      Given catalog is highlighted for log in Contains
      When I press Up in suggestions
      Then dialog_log becomes highlighted while the field still reads log

  Rule: The caret sits between 7 and 2 without changing either character

    Scenario: Press Right Arrow in Code
      Given the caret precedes the 7 on line 10
      When I press Right Arrow in Code
      Then the caret sits between 7 and 2 without changing either character

  Rule: Only ProjectOverview has a selection highlight

    Scenario: Select an identifier with the pointer
      Given Code has no selection
      When I double-click ProjectOverview on line 4
      Then only ProjectOverview has a selection highlight

  Rule: Only 72 has a selection highlight

    Scenario: Select digits by dragging
      Given line 10 shows progress: 72.
      When I drag from before 7 to just after 2
      Then only 72 has a selection highlight

  Rule: The selection contains only 72

    Scenario: Extend the selection by one character
      Given I select 7 from left to right on line 10 with the caret before 2
      When I press Shift+Right
      Then the selection contains only 72

  Rule: The selection still covers only 72 and the editor retains the same source

    Scenario: Switch back to Code
      Given 72 is selected in Code and I have switched through Decorations and Completions
      When I switch back to Code
      Then the selection still covers only 72 and the editor retains the same source

  Rule: the selected font is the only checked family and the text uses that font

    Scenario Outline: Use <family> for Code
      Given Code shows the original document with 72 selected and <family> is available on this machine
      When I choose <family> under Font family
      Then <family> is the only checked family and the text uses that font
      And the complete source and selection stay unchanged

      Examples:
        | family |
        | Menlo |
        | Consolas |
        | Monaco |

  Rule: the entered text stays intact and I can still select the text

    Scenario Outline: Block changes in <tab>
      Given Readonly is enabled with <text> selected in <tab>
      When I type 9
      Then <text> stays intact and I can still select the text

      Examples:
        | tab | text |
        | Code | 72 |
        | Decorations | Color |
        | Completions | fl |

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Editor | Code editor with theme-aware syntax highlighting and folding. |

  Rule: The suggestion menu disappears without replacing flzzz

    Scenario: Extend the query to flzzz
      Given flag appears for fl
      When I extend the query to flzzz
      Then the suggestion menu disappears without replacing flzzz

  Rule: No completion replaces flzzz

    Scenario: Press Enter without a highlighted suggestion
      Given the query flzzz has no match
      When I press Enter without a highlighted suggestion
      Then no completion replaces flzzz

  Rule: The line reads fl

    Scenario: Undo a completion without losing the query
      Given I accept flag for fl with Return in Completions
      When I press Command+Z on Mac
      Then the line reads fl
      And the suggestion list stays closed

  Rule: The menu opens directly below the button with their right edges aligned

    Scenario: Open Options above the completion document
      Given Completions shows fl at the default settings in a 1600 by 1200 window
      When I choose Options
      Then the menu opens directly below the button with their right edges aligned
      And Theme default, 13px and Prefix have check marks
      And Readonly has no check mark
      And the instruction and fl stay in place
```

<!-- gallery-cases-end -->

```gherkin
Feature: Editor Gallery story

  Rule: The user can undo after a font change

    Scenario: Undo after a font change
      Given the Editor example contains one text edit and uses a larger font
      When I undo the text edit
      Then the original source returns and the editor can continue accepting input
```

<a id="scenario-reference-1"></a>

### Kit reference – Readonly mode protects the source text

```gherkin
Rule: Readonly mode protects the source text
Scenario: Protect the source in Readonly mode
  Given I enable Readonly and select "Everything is moving on schedule." in the Rust sample
  When I type replacement text
  Then the original sentence remains intact
  And the two spacing calls at lines 44 and 51 still read ".gap_3()"
```

<a id="scenario-reference-2"></a>

### Kit reference – The exact Editor title opens the code editor gallery

```gherkin
Rule: The exact Editor title opens the code editor gallery
Scenario: Choose Editor among matching titles
  Given the sidebar search contains "editor"
  When I choose the row named "Editor"
  Then the highlighted row, heading and status name all read "Editor"
  And the sidebar search still contains "editor"
  And the body shows the Editor example
```

<a id="scenario-reference-3"></a>

### Kit reference – Editor completions preserve match order and insert the selected text

```gherkin
Rule: Editor completions preserve match order and insert the selected text
Scenario: Insert the second character match
  Given Characters is active and I type fl on an empty line
  And the menu highlights f and l separately in profile
  And I move down once from flag
  When I press Return
  Then the line contains only profile
  And the completion menu closes

Scenario: Read an earlier match before a repeated suffix
  Given Characters is active in an empty Completions editor
  When I type log
  Then dialog_log appears above catalog
  And the first log in dialog_log is blue while the suffix after the underscore keeps its ordinary color
  And the last three letters of catalog are blue
```

<a id="scenario-reference-4"></a>

### Kit reference – Substring completions leave text intact until the user selects one

```gherkin
Rule: Substring completions leave text intact until the user selects one
Scenario: Find a substring twice in the same suggestion
  Given I select Contains under Completion highlight
  When I type log on an empty line
  Then dialog_log is selected above catalog
  And the blue letters in dialog_log are the first log only
  And catalog ends with a blue log

Scenario: Keep an unmatched prefix
  Given I select Prefix under Completion highlight
  When I type log on an empty line
  Then line 1 reads log
  And no suggestion panel covers the next line

Scenario: Dismiss without inserting
  Given Contains shows flag for fl
  When I press Escape
  Then line 1 still reads fl
  And the menu closes
```

<a id="scenario-reference-5"></a>

### Kit reference – A locked editor supports search and folding while protecting source text

```gherkin
Rule: A locked editor supports search and folding while protecting source text
Scenario: Search across the two spellings on line 2
  Given both search filters are off in the read-only Code document
  When I search for progress
  Then the count reads 1/8
  And the first progress in progress::Progress has the active blue highlight
  And the capitalized Progress beside it has a muted highlight

Scenario Outline: Wrap around the matching words
  Given the query is progress and both filters are off
  And the count reads <start>
  When I press <key>
  Then the count reads <end>

  Examples:
    | start | key          | end |
    | 1/8   | Shift+Return | 8/8 |
    | 8/8   | Return       | 1/8 |

Scenario: Separate capitalization from word boundaries
  Given progress has eight matches with both filters off
  When I turn on Aa
  Then the count reads 1/6
  And the capitalized Progress on line 2 loses its highlight

Scenario: Remove partial matches
  Given Aa is on and prog shows 1/6
  When I turn on Whole Word
  Then the count reads 0/0
  And the previous and next arrows stay visible in a lighter shade
  And no document text has a match highlight

Scenario: Fold while editing is locked
  Given I close Find with Escape
  And line 5 reads progress: f32, inside ProjectOverview
  When I click the gutter arrow beside line 4
  Then line 6 follows line 4 directly
  And its closing brace stays visible
  And the next implementation still begins at line 8

Scenario: Restore the folded line
  Given line 5 is folded inside ProjectOverview
  When I click the gutter arrow beside line 4 again
  Then line 5 returns between lines 4 and 6
  And the closing brace moves down by 20 pixels

Scenario: Reject replacement in Readonly
  Given I double-click progress on line 5 in Readonly
  When I type x
  Then the field declaration still reads progress: f32,
  And the rest of the document stays unchanged
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Undo after a font change | The original source returns and the editor can continue accepting input. |

## Scope

Own the example setup and observation needed to undo after a font change. The base and themed features own reusable behavior.

## Laws

L1. The keyboard can resume editing the same document after a size change.

## Invariants

I1. Font changes add no text edit to undo history.

## Kit sections and images

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Decorations | Use success Plus, danger Minus and information-colored StarFill in the line gutter for their decorated lines. The initial Code capture does not demonstrate Decorations. |

### Light · Code, Decorations, Completions and Options toolbar, Code example

[![Light · Code, Decorations, Completions and Options toolbar, Code example](../../../design/explorer-review/reference/light/28-editor.jpg)](../../../design/explorer-review/reference/light/28-editor.jpg)

<!-- end Kit sections -->

## Verification

Run the case in the preview and detail where available. Record each result for Local and signed Server modes. See the [proposed plan](../plans/03-story.md).

## Named acceptance checks

Run the [gallery examples](#scenarios) in Local and signed Server modes.

| Section | Expected outcome |
| --- | --- |
| Code | Start with all 64 lines of [editor_preview.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_preview.rs). Fold lines 9–11 without editing them. |
| Decorations | Match all 12 lines. After insertion, move the three gutter icons with their prefixes. Remove the plus and tint when Added: disappears. |
| Completions | Start empty below “Type fl or log to compare highlights.” Change Prefix to Characters with fl open. Keep fl while the list grows from one to four. |
| Options | Apply Readonly across tabs. Keep text and selection through font changes. Reopen Options to compare all checks. |

See the [layout and color checks](../checks/02-visual-reference/check.md) for the initial Code view and source-only states.

[Section measurements and visual checks](../checks/04-acceptance/visuals.md)
