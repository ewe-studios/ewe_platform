# Editor · Gallery story

<!-- kit-reference-start -->
## Kit reference for Editor

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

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

```gherkin
Rule: Readonly mode protects the source text
Scenario: Protect the source in Readonly mode
  Given I enable Readonly and select "Everything is moving on schedule." in the Rust sample
  When I type replacement text
  Then the original sentence remains intact
  And the two spacing calls at lines 44 and 51 still read ".gap_3()"
```

### Open Editor from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/28-editor.jpg)

The desktop sidebar places **Editor** at position 28, counting Introduction as the first page.
The filter `editor` returns Editor Diff, Editor in that order. Initially it opens Editor Diff.

```gherkin
Rule: The exact Editor title opens the code editor gallery
Scenario: Choose Editor among matching titles
  Given the sidebar search contains "editor"
  When I choose the row named "Editor"
  Then the highlighted row, heading and status name all read "Editor"
  And the sidebar search still contains "editor"
  And the body shows the Editor example
```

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

In the live window the four-row menu spans approximately x 336–657 and y 261–380.
The two-row menu for log starts eight pixels farther right and ends near y 324.


### Filter and dismiss suggestions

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

### Search and fold the read-only document

These measurements use the live 953 × 1038 Mac window, Code, Theme default and 13px.
Enable Readonly in Options. The editor begins at (271, 200).
Command+F inserts a 41-pixel search strip. The first text baseline moves down with the document.
At y 221, read left to right from the query to Aa, Whole Word, previous, next, count and close.
The two filter centers sit near x 700 and 716. The arrows sit near x 750 and 778.
The count starts at x 795. The close cross sits near x 914.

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

## Context

The Kit registers [EditorStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L94) for Editor. The [source record](../research/01-source.md) lists the example and its visual references.

## Scenarios

```gherkin
Feature: Editor Gallery story

  Rule: The user can undo after a font change

    Scenario: Undo after a font change
      Given the Editor example contains one text edit and uses a larger font
      When I undo the text edit
      Then the original source returns and the editor can continue accepting input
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

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Decorations | Use success Plus, danger Minus and information-colored StarFill in the line gutter for their decorated lines. The initial Code capture does not demonstrate Decorations. |

### Light · Code, Decorations, Completions and Options toolbar, Code example

[![Light · Code, Decorations, Completions and Options toolbar, Code example](../../../design/explorer-review/reference/light/28-editor.jpg)](../../../design/explorer-review/reference/light/28-editor.jpg)

<!-- end Kit sections -->

## Verification

Run the case in the preview and detail where available. Record each result for Local and signed Server modes. See the [proposed plan](../plans/03-story.md).

## Named acceptance checks

Run the [gallery examples](../checks/04-acceptance/gallery.feature) in Local and signed Server modes.

| Section | Expected outcome |
| --- | --- |
| Code | Start with all 64 lines of [editor_preview.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/editor_preview.rs). Fold lines 9–11 without editing them. |
| Decorations | Match all 12 lines. After insertion, move the three gutter icons with their prefixes. Remove the plus and tint when Added: disappears. |
| Completions | Start empty below “Type fl or log to compare highlights.” Change Prefix to Characters with fl open. Keep fl while the list grows from one to four. |
| Options | Apply Readonly across tabs. Keep text and selection through font changes. Reopen Options to compare all checks. |

See the [layout and color checks](../checks/02-visual-reference/check.md) for the initial Code view and source-only states.

[Section measurements and visual checks](../checks/04-acceptance/visuals.md)
