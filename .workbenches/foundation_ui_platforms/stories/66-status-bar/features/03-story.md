# StatusBar — Story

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

<!-- kit-reference-start -->
## Kit reference for StatusBar

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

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

[See the scenarios for The cursor position item can open its action](#scenario-reference-1).

### Open StatusBar from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/71-statusbar.jpg)

The desktop sidebar places **StatusBar** at position 71, counting Introduction as the first page.
The filter `bar` returns Scrollbar, Sidebar, StatusBar, Toolbar in that order. Initially it opens Scrollbar.

[See the scenarios for The exact StatusBar title opens the status controls](#scenario-reference-2).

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

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: StatusBar in the component gallery

  Rule: Editor shows main, a green circled check with 0 and blue Info with 2 on the left

    Scenario: Open StatusBar
      Given I have the component gallery open
      When I open StatusBar
      Then Editor shows main, a green circled check with 0 and blue Info with 2 on the left
      And Github precedes main and a vertical separator follows main
      And Ln 12, Col 34, a vertical separator, UTF-8 and Rust remain on the right
      And the center stays empty without toggle or reset commands

  Rule: The hint reads Git branch

    Scenario: Hover over main
      Given Editor shows main beside Github without a hint or notification
      When I hover over main
      Then the hint reads Git branch
      And main stays visible without a notification

  Rule: The hint reads Go to Line/Column

    Scenario: Hover over the line position
      Given Editor shows Ln 12, Col 34 without a hint or notification
      When I hover over Ln 12, Col 34
      Then the hint reads Go to Line/Column
      And Ln 12, Col 34 stays visible without a notification

  Rule: Check precedes Connected at the start

    Scenario: Read its groups
      Given Application shows the status bar before any interaction
      When I read the bar from left to right
      Then Check precedes Connected at the start
      And the progress ring precedes Syncing… between the pinned groups
      And All changes saved precedes Bell and 3 at the end
      And no notification appears

  Rule: Click Connected. No notification appears

    Scenario: Click Connected
      Given Application shows Check beside Connected
      And no notification is visible
      When I click Connected
      Then no notification appears
      And Check stays beside Connected after the next redraw

  Rule: Click All changes saved. No notification appears

    Scenario: Click All changes saved
      Given Application shows All changes saved before Bell and 3
      And no notification is visible
      When I click All changes saved
      Then no notification appears
      And All changes saved stays before Bell and 3 after the next redraw

  Rule: Click Syncing…. No notification appears

    Scenario: Click Syncing…
      Given Application shows a 45 percent ring before Syncing…
      And no notification is visible
      When I click Syncing…
      Then no notification appears
      And the ring stays at 45 percent before Syncing… after the next redraw

  Rule: Click the Info count. No notification appears

    Scenario: Click the Info count
      Given Editor shows blue Info beside 2
      And no notification is visible
      When I click the Info count
      Then no notification appears
      And blue Info stays beside 2 after the next redraw

  Rule: Click the CircleCheck count. No notification appears

    Scenario: Click the CircleCheck count
      Given Editor shows green CircleCheck beside 0
      And no notification is visible
      When I click the CircleCheck count
      Then no notification appears
      And green CircleCheck stays beside 0 after the next redraw

  Rule: The hint reads 3 notifications

    Scenario: Hover over the count
      Given Application shows Bell beside 3 without a hint or notification
      When I hover over the count
      Then the hint reads 3 notifications
      And the count stays at 3 without a notification

  Rule: A lone center starts at the left and a center with only a left neighbor moves to the end

    Scenario: Compare the five rows
      Given the alignment examples are visible
      When I compare the five rows
      Then a lone center starts at the left and a center with only a left neighbor moves to the end
      And a center with only a right neighbor stays at the start and a center with both neighbors stays centered
      And the fifth row shows Left and Right without center content

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Page | A horizontal bar with left/center/right regions, usually placed at the bottom. |
        | Editor | Places repository state on the left and document state on the right. |
        | Application | Combines connectivity, progress, save state, and notifications. |
        | Alignment | Center content adapts when either side is empty or populated. |

  Rule: The notification reads Switch branch

    Scenario: Click main
      Given the branch reads main
      When I click main
      Then the notification reads Switch branch

  Rule: The notification reads Go to Line/Column

    Scenario: Click the line position
      Given the line position reads Ln 12, Col 34
      When I click the line position
      Then the notification reads Go to Line/Column

  Rule: The progress ring stays at 45% while the notification count stays at 3

    Scenario: Inspect Syncing…
      Given the application bar is visible
      When I inspect Syncing…
      Then the progress ring stays at 45% while the notification count stays at 3

  Rule: The notification reads Select encoding

    Scenario: Activate UTF-8
      Given the status bars are visible
      When I press UTF-8
      Then the notification reads Select encoding

  Rule: The notification reads Select language

    Scenario: Activate Rust
      Given the status bars are visible
      When I press Rust
      Then the notification reads Select language

  Rule: The notification reads 3 notifications

    Scenario: Activate the Bell beside 3
      Given the status bars are visible
      When I press the Bell beside 3
      Then the notification reads 3 notifications

  Rule: The captions appear in this order

    Scenario: Read the alignment captions
      Given Alignment is visible
      When I read the first four center labels
      Then the captions appear in this order
        | Caption |
        | Center only → start-aligned |
        | Center → end (only left) |
        | Center → start (only right) |
        | Center → centered (left + right) |
```

<!-- gallery-cases-end -->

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

<a id="scenario-reference-1"></a>

### Kit reference – The cursor position item can open its action

```gherkin
Rule: The cursor position item can open its action
Scenario: Activate the cursor position
  Given the Editor status bar shows "Ln 12, Col 34"
  When I click that position
  Then the notification reads "Go to Line/Column"
  And the branch remains main
```

<a id="scenario-reference-2"></a>

### Kit reference – The exact StatusBar title opens the status controls

```gherkin
Rule: The exact StatusBar title opens the status controls
Scenario: Choose StatusBar among matching titles
  Given the sidebar search contains "bar"
  When I choose the row named "StatusBar"
  Then the highlighted row, heading and status name all read "StatusBar"
  And the sidebar search still contains "bar"
  And the body shows the StatusBar example
```

## Gallery acceptance checks

- **Editor**. Check the main branch at the start and document values at the end. Activate the line command and read its notification. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/status_bar_story.rs#L65-L142)
- **Application**. Read Connected, Syncing, All changes saved and the notification count. Activate the count to show its notice. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/status_bar_story.rs#L145-L178)
- **Alignment**. Compare start, end and center placement as left and right regions are added or removed. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/status_bar_story.rs#L182-L207)

## Kit sections and images

Use the [measured visual checks](../checks/04-acceptance/visuals.md) for each section.
Check the [five commands and three tooltips](#scenarios) in both delivery modes.

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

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
