# Feature: Welcome — Story

<!-- kit-reference-start -->
## Kit reference for Welcome

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/welcome_story.rs`.

Page title — **Introduction**

Page description — “UI components for building fantastic desktop application by using GPUI.”

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/palette.svg" width="24" height="24" alt="palette"> | palette | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/check.svg" width="24" height="24" alt="check"> | check | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/01-introduction.jpg](../../../design/explorer-review/reference/light/01-introduction.jpg) | 1141 × 1399 | No continuous line in the measured area |
| [light/01-introduction-page2.jpg](../../../design/explorer-review/reference/light/01-introduction-page2.jpg) | 1141 × 1399 | 381, 420, 459, 522, 585, 1219, 1258, 1297, 1336 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 01-introduction](../../../design/explorer-review/reference/light/01-introduction.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Introduction | 272 | 61 | 131 | 18 |
| GPUI Kit | 666 | 299 | 64 | 13 |
| Build fantastic, high-performance desktop apps with Rust and GPUI. | 272 | 414 | 492 | 16 |
| application-grade data, layout, and editing capabilities, all built on a reusable foundation of behavior, state, and | 272 | 478 | 799 | 16 |
| text | 1090 | 613 | 21 | 8 |
| gpui-kit | 289 | 634 | 61 | 13 |
| The one crate applications depend on | 452 | 634 | 281 | 13 |
| Unstyled behavior, state, and infrastructure | 453 | 655 | 343 | 13 |
| GPUI Component: the complete styled UI system | 453 | 676 | 351 | 13 |
| supplies the styled catalog. | 272 | 777 | 196 | 16 |
| verification commands. | 271 | 841 | 168 | 13 |
| Features | 272 | 903 | 84 | 15 |
| polished interactions and productive defaults. | 294 | 963 | 329 | 16 |
| commercial desktop application. | 294 | 1019 | 233 | 16 |
| covered by tests. | 294 | 1105 | 122 | 16 |
| assert state, focus, layout, and accessibility. | 294 | 1161 | 316 | 16 |
| thousands of rows. | 293 | 1277 | 137 | 13 |

[Light · 01-introduction-page2](../../../design/explorer-review/reference/light/01-introduction-page2.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Introduction | 272 | 61 | 131 | 18 |
| every capability granted explicitly. | 294 | 136 | 243 | 16 |
| Framework Architecture | 272 | 227 | 234 | 16 |
| Three layers. One ecosystem. | 272 | 266 | 248 | 17 |
| should be extensible in JavaScript after it ships. | 272 | 349 | 342 | 16 |
| gpui-component | 289 | 396 | 108 | 14 |
| gpui-base | 539 | 396 | 69 | 14 |
| gpui-shell | 841 | 396 | 77 | 14 |
| Complete, styled components | 285 | 435 | 203 | 14 |
| Unstyled behavior and infrastructure | 535 | 435 | 248 | 14 |
| JavaScript runtime hosted by Rust | 837 | 435 | 233 | 14 |
| Full control over structure and visual | 535 | 474 | 246 | 11 |
| Productive defaults with theming | 285 | 486 | 223 | 14 |
| Capabilities granted one at a time | 837 | 486 | 227 | 14 |
| design | 535 | 498 | 44 | 14 |
| Best for plugins and scripted | 837 | 537 | 194 | 14 |
| Best for building applications | 285 | 549 | 196 | 14 |
| Best for building design systems | 535 | 549 | 220 | 14 |
| applications | 837 | 561 | 81 | 14 |
| text | 1090 | 611 | 21 | 8 |
| APPLICATION | 515 | 633 | 85 | 9 |
| gpui-base | 516 | 905 | 69 | 13 |
| GPUI | 531 | 1011 | 30 | 9 |
| Behavior belongs to the foundation. Presentation belongs to the application. | 288 | 1059 | 587 | 16 |
| should own its component source, layout, styling, and motion while reusing difficult interaction behavior. Add | 272 | 1123 | 784 | 16 |
| GPUI Kit ecosystem | 285 | 1234 | 133 | 14 |
| Web ecosystem | 618 | 1234 | 107 | 14 |
| GPUI | 285 | 1273 | 33 | 11 |
| HTML + Tailwind CSS | 618 | 1273 | 145 | 11 |
| Base UI | 618 | 1312 | 50 | 11 |
| shadcn's styled component layer | 618 | 1351 | 224 | 14 |
| gpui-component | 289 | 1352 | 108 | 13 |

</details>

### Read and select the introduction

Render the pinned Kit README as selectable Markdown. The content has 16 pixels of horizontal padding and no extra panel padding.

```gherkin
Rule: The welcome text can be read and selected
Scenario: Read and select the introduction
  Given I open Introduction
  When I drag across a phrase in the document
  Then only that text is selected
  And the document remains scrollable
```

### Gallery navigation and search

The desktop gallery has 84 pages. Shell requires a desktop host.
The sidebar is 255 pixels wide. Its header pairs a 32-pixel [gallery mark](../../../design/kit-icons/gallery-vertical-end.svg) with GPUI Component above Component showcase.
The rounded search field below it says “Search…”. The selected row, main heading and bottom status name refer to one page.

The detail header uses 16 pixels of padding. A four-pixel gap separates the semibold title and the muted description.
Scroll the body vertically while the header and status strip stay in place.
The bottom strip shows the total page count, a vertical rule and the current page.
The other end shows the theme name, version and [repository icon](../../../design/kit-icons/github.svg).

| Input | Visible result |
| --- | --- |
| Edit Search… | Ignore outer spaces and letter case. Keep titles containing the query in their original order. Select the first matching page. |
| Clear Search… | Restore every row and select Introduction. |
| Click a matching row | Change the highlighted row, heading, description, body and status name together. Keep the search text. |
| Up or Down in the sidebar | Move focus one enabled row. Stop at either end. The page stays selected until activation. |
| Home or End in the sidebar | Focus the first or last enabled result. |
| Enter or Space on a focused row | Open that page once. Holding the key does not repeat activation. |
| Control+Shift+P | Open the component picker. Focus “Search components...”. Its maximum height is 400 pixels. |
| Control+Shift+P with the picker open | Return focus to that picker. Keep its query. |
| Confirm a component | Close the picker, clear the sidebar query and select that component in the full list. |
| Command+K on macOS or Control+K elsewhere | Open the theme picker. |
| Slash outside a text input | Show “You have toggled search.” Typing in an input suppresses this notice. |
| [Hide sidebar](../../../design/kit-icons/panel-left-close.svg) | Hide the entire sidebar. Change the button to [Show sidebar](../../../design/kit-icons/panel-left-open.svg). Preserve selection and filter. |
| Show sidebar | Restore the sidebar and its previous filter. |
| Activate the repository icon | Open https://github.com/longbridge/gpui-kit. The hint reads “GPUI Component GitHub repository”. |

```gherkin
Rule: Gallery filtering clears stale details and allows a new selection
Scenario: Remove stale detail when the sidebar has no match
  Given I am reading Icon
  When I enter "zz-no-such-panel" in the sidebar search
  Then the sidebar contains no story rows
  And the header has no title or description
  And the body has no selected example
  And the status strip still says "84 components" without a page name

Scenario: Pick a component outside the current filter
  Given the sidebar search contains "Bubble"
  And I open the component picker with Control+Shift+P
  When I confirm Editor in the picker
  Then the picker closes
  And the sidebar search is empty
  And Editor is selected between Editor Diff and Empty
  And the heading and status name both read "Editor"
```

Kit sources under `crates` are `story/src/gallery.rs` lines 55–67, 172–256 and 265–469.
See also `story/src/lib.rs` lines 258–273, 982–996 and 1121–1209, and `component/src/sidebar/menu.rs` lines 177–275.

### Preview and restore a gallery theme

The gallery theme picker changes the entire window. The Theme Colors page has a separate search field for individual colors.
Use Command+K on macOS or Control+K on other desktops. The input receives focus. A second shortcut returns focus to the same picker.

![Light themes over the scrolled DataTable](images/palette.jpg)

In this 1141 × 1399 image, the picker extends from approximately x=347 to 794 and y=140 to 574.
Its center aligns with the window center horizontally. A thin divider below the search field crosses y=173.
The [search lens](../../../design/kit-icons/search.svg) precedes “Search themes...”. The Light heading starts near x=360, y=189.
The highlighted row spans x=352–789 and y=209–243. Each row advances 35 pixels.
Place the [palette](../../../design/kit-icons/palette.svg) at x=368 and the label at x=384.
The active Default Light row has a trailing [check](../../../design/kit-icons/check.svg) near x=776.
The next visible rows are Aurora Light, Ayu Light, Catppuccin Latte, Everforest Light and Flexoki Light.
Gruvbox Light, Hybrid Light, macOS Classic Light and Mellifluous Light follow.
The list scrolls. It groups light themes before dark themes. The picker has no close button.

![A single Default Dark result changes the entire window](images/palette-dark.jpg)

Filtering to Default Dark leaves one row under Dark. The bottom edge rises to y=248.
Keep the top, search divider, row spacing and width fixed. The highlighted row has no trailing check in this preview.
The sidebar, table, header and status strip all preview the dark colors. The query stays visible and the picker stays open.

```gherkin
Rule: Theme previews can be canceled or confirmed
Scenario: Cancel a theme preview
  Given Default Light is active on DataTable
  And the theme picker previews Default Dark
  When I press Escape
  Then the picker disappears
  And Default Light returns across the window
  And the selected page and table scroll position stay unchanged

Scenario: Keep the preview
  Given the theme picker highlights Default Dark
  When I press Enter
  Then the picker closes
  And the window keeps Default Dark

Scenario: Reopen after confirmation
  Given I confirmed Default Dark and closed the picker
  When I open the theme picker again
  Then the search field is empty and focused
  And the active check belongs to Default Dark
```

![The restored light window retains DataTable at row 226](images/theme-restored.jpg)

The restored frame shows the expected appearance after returning to Default Light. It cannot identify which key restored it.
All three images come from the original Mac Kit review on 15 December 2026.
The confirmation and cancellation rules come from `crates/story/src/lib.rs` lines 998–1119.
The grouping and check marks come from `crates/story/src/themes.rs` lines 184–227.

### Live Kit observation on Mac

The selectable article starts with GPUI Kit. English and 简体中文 precede the first sentence about desktop applications.

### Symbols in the example

The drawings below use a common preview size. The Kit image gives the final proportions.

| Symbol | Placement and state |
| --- | --- |
| <img src="../../../design/kit-icons/gallery-vertical-end.svg" width="24" height="24" alt="gallery-vertical-end"> | Place this drawing in the square by the gallery title. Repeat it before the component count. |
| <img src="../../../design/kit-icons/panel-left-close.svg" width="24" height="24" alt="panel-left-close"> | Use this action while the sidebar is visible. |
| <img src="../../../design/kit-icons/panel-left-open.svg" width="24" height="24" alt="panel-left-open"> | Use this action after the sidebar closes. |

<!-- kit-reference-end -->

## Context

This example tracks the introduction and selection. Kit registers `WelcomeStory` for this panel. Check the scrollable project introduction without a zoom button. Select text near the end.

## Scenarios

```gherkin
Feature: Read the introduction

  Rule: Introduction opens the Introduction document

    Scenario: B4 — I open Introduction
      Given the gallery lists Introduction
      When I open Introduction
      Then the panel title reads Introduction

    Scenario: B5 — I scroll down the introduction
      Given the introduction extends beyond the visible area
      When I scroll down the introduction
      Then I can select a new passage without opening another panel
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B4 | I open Introduction | the panel title reads Introduction |
| B5 | I scroll down the introduction | I can select a new passage without opening another panel |

## Scope

The gallery owns the example data and navigation. The component supplies the visible result.

## Laws

L1. Introduction opens the Introduction document.

## Invariants

I1. One introduction serves repeated requests.
I2. Repeating an observation leaves the introduction and selection unchanged.

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Header | Introduction and its description stay above the scrolling article. |
| Opening | Center the Kit logo above GPUI Kit. Align languages, badges and prose left. |
| Dependencies | Show the three tree rows, extension note and recipe link before Features. |
| Features | Keep the 15 ordered labels and descriptions. |
| Framework Architecture | Show the layer table, diagram, quotation, guidance and ecosystem pairs in order. |
| Showcase through License | Follow case 11. Keep Desktop Gallery (Story) selectable under Development. |

### Light · GPUI Kit, English and Chinese links, documentation, dependency tree, Features through Code Editor

[![Light · GPUI Kit, English and Chinese links, documentation, dependency tree, Features through Code Editor](../../../design/explorer-review/reference/light/01-introduction.jpg)](../../../design/explorer-review/reference/light/01-introduction.jpg)

### Light · Features tail, Framework Architecture, three layers, architecture diagram and ecosystem comparison

[![Light · Features tail, Framework Architecture, three layers, architecture diagram and ecosystem comparison](../../../design/explorer-review/reference/light/01-introduction-page2.jpg)](../../../design/explorer-review/reference/light/01-introduction-page2.jpg)

<!-- end Kit sections -->

## Verification

Run each scenario with independent data. Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

### Named acceptance checks

[Explorer sections](../../../checks/explorer-coverage/04-navigation.md#welcome) · [Reference images](../research/01-source.md#reference-images)

Record the actual observation and capture for each row in Local and signed Server modes.
Compare preview and detail. Report any missing example separately.
The observations below define expectations. They do not report product results.

| Named check | Expected observation | Source |
| --- | --- | --- |
| 01 Reference behavior | Open Introduction twice. One document remains open with selectable text after scrolling. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/welcome_story.rs#L53) |

## Code layout

See the [proposed plan](../plans/03-story.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).

[Measured Kit layout and visual checks](../checks/04-acceptance/visuals.md)
