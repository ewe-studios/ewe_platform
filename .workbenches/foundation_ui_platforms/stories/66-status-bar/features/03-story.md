# StatusBar — Story

<!-- kit-reference-start -->
## Kit reference for StatusBar

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/status_bar_story.rs`.

Page title — **StatusBar**

Page description — “A horizontal bar with left/center/right regions, usually placed at the bottom.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Editor | Places repository state on the left and document state on the right. |
| Application | Combines connectivity, progress, save state, and notifications. |
| Alignment | Center content adapts when either side is empty or populated. |

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[Github](../../../design/kit-icons/github.svg) · [CircleCheck](../../../design/kit-icons/circle-check.svg) · [Info](../../../design/kit-icons/info.svg) · [Check](../../../design/kit-icons/check.svg) · [Bell](../../../design/kit-icons/bell.svg)

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/github.svg" width="24" height="24" alt="Github"> | Github | 24 × 24 | See drawing |
| <img src="../../../design/kit-icons/circle-check.svg" width="24" height="24" alt="CircleCheck"> | CircleCheck | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/info.svg" width="24" height="24" alt="Info"> | Info | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/check.svg" width="24" height="24" alt="Check"> | Check | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/bell.svg" width="24" height="24" alt="Bell"> | Bell | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/71-statusbar.jpg](../../../design/explorer-review/reference/light/71-statusbar.jpg) | 1141 × 1399 | 203, 265, 365, 427, 527, 796 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 71-statusbar](../../../design/explorer-review/reference/light/71-statusbar.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| StatusBar | 272 | 61 | 107 | 18 |
| Editor | 272 | 156 | 42 | 12 |
| Places repository state on the left and document state on the right. | 272 | 179 | 374 | 11 |
| Application | 272 | 317 | 80 | 16 |
| Combines connectivity, progress, save state, and notifications. | 272 | 341 | 349 | 11 |
| Alignment | 272 | 480 | 72 | 15 |
| Center content adapts when either side is empty or populated. | 272 | 503 | 352 | 11 |
| Left | 327 | 606 | 21 | 9 |
| Left | 327 | 710 | 21 | 9 |
| Right | 1041 | 710 | 28 | 11 |
| Left | 327 | 762 | 21 | 9 |

</details>

### Activate the cursor position

The left branch displays the GitHub symbol and main. The hint says “Git branch” and activation reports “Switch branch”.
On the right, UTF-8 and Rust follow the position. Their actions report “Select encoding” and “Select language”.

```gherkin
Rule: The cursor position item can open its action
Scenario: Activate the cursor position
  Given the Editor status bar shows "Ln 12, Col 34"
  When I click that position
  Then the notification reads "Go to Line/Column"
  And the branch remains main
```

### Open StatusBar from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/71-statusbar.jpg)

The desktop sidebar places **StatusBar** at position 71, counting Introduction as the first page.
The filter `bar` returns Scrollbar, Sidebar, StatusBar, Toolbar in that order. Initially it opens Scrollbar.

```gherkin
Rule: The exact StatusBar title opens the status controls
Scenario: Choose StatusBar among matching titles
  Given the sidebar search contains "bar"
  When I choose the row named "StatusBar"
  Then the highlighted row, heading and status name all read "StatusBar"
  And the sidebar search still contains "bar"
  And the body shows the StatusBar example
```

### Live Kit observation on Mac

The branch reads “main” with help “Git branch”. The cursor reads “Ln 12, Col 34” with help “Go to Line/Column”.
“UTF-8” and “Rust” follow. Progress reads 45. The final button reads “3” with help “3 notifications”.


### Text by example and state

| Example or state | Exact Kit text |
| --- | --- |
| Alignment, center alone | Center only → start-aligned |
| Alignment, left and center | Center → end (only left) |
| Alignment, center and right | Center → start (only right) |
| Alignment, all three | Center → centered (left + right) |

<!-- kit-reference-end -->

## Context

Follow a visible example from the component explorer.

The gallery registers [StatusBarStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L138). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/status_bar_story.rs#L58).

## Verbs (actions)

- Inspect Editor, Application and all five Alignment rows.

## Scope

Use the controls and examples named below in the component explorer or the linked shared example.

## Laws

- The editor values remain readable and the alignment example keeps distinct regions.

## Invariants

- Start and end items remain in their assigned regions.

## Scenarios

```gherkin
Rule: The editor values remain readable and the alignment example keeps distinct regions

  Scenario: The editor values remain readable and the alignment example keeps distinct regions
    Given Editor displays Ln 12, Col 34 and Rust
    When I inspect the Editor and Alignment examples
    Then The editor values remain readable and the alignment example keeps distinct regions
```

```gherkin
Rule: A notification reads “Go to Line/Column”

  Scenario: A notification reads “Go to Line/Column”
    Given The Editor status bar displays Ln 12, Col 34
    When I activate Ln 12, Col 34
    Then A notification reads “Go to Line/Column”
```

## Gallery acceptance checks

- **Editor**. Check the main branch at the start and document values at the end. Activate the line command and read its notification. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/status_bar_story.rs#L65-L142)
- **Application**. Read Connected, Syncing, All changes saved and the notification count. Activate the count to show its notice. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/status_bar_story.rs#L145-L178)
- **Alignment**. Compare start, end and center placement as left and right regions are added or removed. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/status_bar_story.rs#L182-L207)

## Kit sections and images

Use the [measured visual checks](../checks/04-acceptance/visuals.md) for each section.
Check the [five commands and three tooltips](../checks/04-acceptance/gallery.feature) in both delivery modes.

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Editor | Github precedes main with the Git branch tooltip. A green CircleCheck precedes 0 and a blue Info precedes 2. Position, encoding and language use text on the right. |
| Application | Check precedes Connected at left. A 45 percent progress ring precedes Syncing… in the center. Bell precedes 3 at right with the tooltip 3 notifications. |
| Alignment | The first four captions start, end, start and center in the available space. Only Left and Right remain on row five. |

### Light · Editor, Application, Alignment

[![Light · Editor, Application, Alignment](../../../design/explorer-review/reference/light/71-statusbar.jpg)](../../../design/explorer-review/reference/light/71-statusbar.jpg)

<!-- end Kit sections -->

## Verification

Use the [proposed plan](../plans/03-story.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)
