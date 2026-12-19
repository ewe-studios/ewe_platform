# Feature: ThemeColors — Story

## Context

This example tracks the preview and active theme. Kit registers `ThemeColorsStory` for this panel. Compare the preview with the active theme before and after Set Theme. Inspect the active Check in the theme selector. Options controls inheritance and expansion.

<!-- kit-reference-start -->
## Kit reference for ThemeColors

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/theme_story/color_theme_story.rs`.

Page title — **Theme Colors**

Page description — “A color theme viewer to explore colors organized by categories.”

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[Check](../../../design/kit-icons/check.svg) · [Search](../../../design/kit-icons/search.svg)

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/check.svg" width="24" height="24" alt="Check"> | Check | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/search.svg" width="24" height="24" alt="Search"> | Search | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/78-theme-colors-visual-only.jpg](../../../design/explorer-review/reference/light/78-theme-colors-visual-only.jpg) | 1141 × 1399 | No continuous line in the measured area |
| [light/78-theme-colors-visual-only-page2.jpg](../../../design/explorer-review/reference/light/78-theme-colors-visual-only-page2.jpg) | 1141 × 1399 | No continuous line in the measured area |
| [light/78-theme-colors-visual-only-page3.jpg](../../../design/explorer-review/reference/light/78-theme-colors-visual-only-page3.jpg) | 1141 × 1399 | No continuous line in the measured area |
| [light/78-theme-colors-visual-only-page4.jpg](../../../design/explorer-review/reference/light/78-theme-colors-visual-only-page4.jpg) | 1141 × 1399 | No continuous line in the measured area |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 78-theme-colors-visual-only](../../../design/explorer-review/reference/light/78-theme-colors-visual-only.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Theme Colors | 271 | 61 | 151 | 18 |
| A color theme viewer to explore colors organized by categories. | 272 | 100 | 458 | 15 |
| Options | 1066 | 202 | 49 | 14 |
| Global | 605 | 260 | 47 | 12 |
| Global | 292 | 300 | 39 | 11 |
| Background | 681 | 313 | 76 | 14 |
| Background | 317 | 330 | 76 | 14 |
| Foreground | 681 | 393 | 73 | 14 |
| Foreground | 317 | 395 | 73 | 13 |
| Primary | 605 | 546 | 58 | 16 |
| Background | 917 | 600 | 76 | 14 |
| Base | 292 | 637 | 30 | 10 |
| Foreground | 681 | 680 | 73 | 14 |
| Secondary | 605 | 754 | 80 | 15 |
| Input | 292 | 781 | 32 | 13 |
| Background | 917 | 807 | 76 | 14 |
| List | 292 | 817 | 22 | 10 |
| Foreground | 681 | 888 | 73 | 13 |
| Accent | 604 | 961 | 53 | 12 |
| Background | 681 | 1014 | 76 | 14 |
| Foreground | 917 | 1015 | 73 | 13 |
| Base | 605 | 1088 | 36 | 12 |

[Light · 78-theme-colors-visual-only-page2](../../../design/explorer-review/reference/light/78-theme-colors-visual-only-page2.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Theme Colors | 271 | 61 | 151 | 18 |
| A color theme viewer to explore colors organized by categories. | 272 | 100 | 458 | 15 |
| Options | 1066 | 202 | 49 | 14 |
| Global | 292 | 300 | 39 | 11 |
| Background | 317 | 330 | 76 | 14 |
| Foreground | 317 | 394 | 73 | 14 |
| Base | 292 | 637 | 30 | 10 |
| Input | 292 | 781 | 32 | 13 |
| List | 292 | 817 | 22 | 10 |
| Background | 681 | 968 | 76 | 14 |
| Foreground | 917 | 968 | 73 | 14 |
| Background | 681 | 1095 | 76 | 14 |
| Foreground | 917 | 1095 | 73 | 14 |
| Input | 605 | 1169 | 38 | 15 |

[Light · 78-theme-colors-visual-only-page3](../../../design/explorer-review/reference/light/78-theme-colors-visual-only-page3.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Theme Colors | 271 | 61 | 151 | 18 |
| A color theme viewer to explore colors organized by categories. | 272 | 100 | 458 | 15 |
| Options | 1066 | 202 | 49 | 14 |
| List | 605 | 261 | 26 | 12 |
| Global | 292 | 300 | 39 | 11 |
| Background | 317 | 330 | 76 | 14 |
| Background | 681 | 394 | 76 | 14 |
| Foreground | 317 | 395 | 73 | 13 |
| Base | 292 | 637 | 30 | 10 |
| Background | 681 | 681 | 76 | 14 |
| Foreground | 917 | 681 | 73 | 14 |
| Sidebar | 605 | 754 | 57 | 13 |
| Input | 292 | 781 | 32 | 13 |
| List | 292 | 817 | 22 | 10 |
| Background | 681 | 888 | 76 | 14 |
| Foreground | 681 | 969 | 73 | 13 |
| Background | 681 | 1175 | 76 | 14 |

[Light · 78-theme-colors-visual-only-page4](../../../design/explorer-review/reference/light/78-theme-colors-visual-only-page4.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Theme Colors | 271 | 61 | 151 | 18 |
| A color theme viewer to explore colors organized by categories. | 272 | 100 | 458 | 15 |
| Options | 1066 | 202 | 49 | 14 |
| Global | 292 | 300 | 39 | 11 |
| Background | 317 | 330 | 76 | 14 |
| Background | 681 | 331 | 76 | 14 |
| Foreground | 917 | 331 | 73 | 14 |
| Foreground | 317 | 395 | 73 | 13 |
| Background | 681 | 458 | 76 | 14 |
| Base | 292 | 637 | 30 | 10 |
| Background | 681 | 665 | 76 | 14 |
| Foreground | 917 | 665 | 73 | 14 |
| Input | 292 | 781 | 32 | 13 |
| Background | 681 | 792 | 76 | 14 |
| List | 292 | 817 | 22 | 10 |
| Background | 681 | 999 | 76 | 14 |
| Background | 681 | 1286 | 76 | 14 |
| Foreground | 917 | 1286 | 73 | 14 |

</details>

### Search a color by its hexadecimal prefix

Trim the query and ignore case. Match any part of a category or entry name. A category match keeps all entries in that category.
For a hexadecimal value, ignore a leading # and match from the start of the digits.

[See the scenarios for A hexadecimal prefix finds matching color values](#scenario-reference-1).

### Open Theme Colors from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/78-theme-colors-visual-only.jpg)

The desktop sidebar places **Theme Colors** at position 78, counting Introduction as the first page.
Searching for `theme colors` leaves only **Theme Colors**. Keep the heading and status name equal to the selected row.

### Distinguish the two search fields

[Search themes...](../../98-welcome/features/03-story.md#preview-and-restore-a-gallery-theme) opens in a separate window overlay.
The page field says “Search...”. It filters swatches within Theme Colors.
Typing a color prefix in the page field keeps the active theme unchanged.

### Symbols in the example

The drawings below use a common preview size. The Kit image gives the final proportions.

| Symbol | Placement and state |
| --- | --- |
| <img src="../../../design/kit-icons/search.svg" width="24" height="24" alt="search"> | Place the lens before the category filter inside the 300-pixel sidebar. |
| <img src="../../../design/kit-icons/check.svg" width="24" height="24" alt="check"> | Reserve a 16-pixel square before every theme name. Only the active theme shows a check in the primary color. |


### Theme preview, category search and value filters

Kit defines these rules in `theme_story/color_theme_story.rs` and `theme_story/checkerboard.rs`.
The 300-pixel selector lists theme names alphabetically without regard to letter case.
The check marks the active application theme. Selecting another theme previews it in the right panel.
Set Theme applies the preview to the application and moves the check.
Selecting another theme clears a value filter. Preserve the text in Search...

The left sidebar measures 300 pixels across. Leave 16 pixels between panels.
Only the first category starts open. A category click switches its open state.
Its context menu offers Expand All followed by Collapse All.
Options offers Inherited Colors and Expand All with separate checks. Both start clear.
Inherited colors have a six-pixel dot. Each sidebar entry ends with a 16-pixel sample and a one-pixel border.

The preview has a one-pixel border and 16 pixels of horizontal padding.
The checkerboard uses 12-pixel squares. Light mode alternates white and 95 percent lightness.
Dark mode alternates 10 and 13 percent lightness.
Each group starts with a semibold heading above a horizontal rule. Leave 12 pixels before the samples.
Each item uses 220 pixels across. Leave 16 pixels between items. Wrap the row before an item crosses the panel edge.
The sample square measures 64 pixels. Leave 12 pixels before the name and color value.
Use muted names for inherited colors. Put the value below the name.
Hover over the group to reveal Copy. Copy includes the leading number sign.
The notification reads “Copied” followed by the value and “to clipboard”, with spaces between parts.

| Input or action | Expected result |
| --- | --- |
| Text with outer spaces | Remove the outer spaces before matching. Ignore letter case. |
| Part of a category name | Keep all available entries in the matching category. |
| Part of a color name | Keep matching entries and their category headings. |
| Start of a hexadecimal color | Accept the prefix with or without a leading number sign. Match from the first digit. |
| No matches | Hide every empty category. |
| Filter By Value on a sidebar color | Compare the red, green, blue and opacity values rounded to eight bits each. Include inherited matches. |
| Show All Values | Clear the color restriction. Apply the current inherited option and text search. |

Display lowercase hexadecimal digits. Use six digits for an opaque color. Add two opacity digits for a transparent or translucent color.
The displayed digits omit fractional parts after multiplication by 255. Value matching rounds each channel instead.

[See the scenarios for Theme previews support combined filters before application](#scenario-reference-2).


### Live Kit observation on Mac

The visual preview uses the pinned Kit revision at 953 by 1038 pixels.
It omits the graphics library debug assertions because of [issue 2441](https://github.com/ewe-studios/ewe_platform/issues/2441).
Use this observation for visible results only. It cannot establish accessibility behavior.

The Default Light selector spans x=271–570. Set Theme follows at x=579.
At this width, Options sits on the next line at the right. Both panels start at y=236.
The category search spans x=283–558. The checkerboard occupies x=587–936.
The first six samples start at x=604. Their names start at x=680.
Their top edges start near y=300 and advance by 80 pixels.

| Global color in order | Displayed value |
| --- | --- |
| Background | `#ffffff` |
| Border | `#e5e5e5` |
| Foreground | `#0a0a0a` |
| Link | `#0a0a0a` |
| Overlay | `#0000000d` |
| Ring | `#a3a3a3` |

The sidebar starts with Global, Primary, Secondary, Accent, Base, Chart, Danger, Info, Input and List.
The remaining groups are Muted, Sidebar, Skeleton, Slider, Success, Switch, Tab, Tab Bar, Table and Warning.

[See the scenarios for Color search supports shared values and categories](#scenario-reference-3).

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: ThemeColors in the component gallery

  Rule: A category panel with Search sits beside the color samples

    Scenario: Open Theme Colors
      Given I have the component gallery open
      When I open Theme Colors
      Then a category panel with Search sits beside the color samples
      And the first headings are Global, Primary, Secondary, Accent and Base without a Structure heading
      And Global includes the Background and Foreground entries

  Rule: Nested color names become visible and each swatch retains its value

    Scenario: Choose Expand All
      Given the categories are collapsed
      When I choose Expand All
      Then nested color names become visible and each swatch retains its value

  Rule: Nested rows hide while the parent categories remain available

    Scenario: Choose Collapse All
      Given the tree is expanded
      When I choose Collapse All
      Then nested rows hide while the parent categories remain available

  Rule: Primary keeps Active Background, Background, Foreground and Hover Background

    Scenario: Search for Primary
      Given the viewer contains Primary colors
      When I search for Primary
      Then Primary keeps Active Background, Background, Foreground and Hover Background
      And Sidebar keeps only Primary Background and Primary Foreground
      And no other category remains

  Rule: All original color groups return without changing the theme

    Scenario: Clear Search
      Given the search has text
      When I clear Search
      Then all original color groups return without changing the theme

  Rule: Only Global Overlay "#0000000d" and Tab Background "#00000000" remain

    Scenario: Search for a displayed color value
      Given the value filter is off
      When I search for "#000000"
      Then only Global Overlay "#0000000d" and Tab Background "#00000000" remain

  Rule: Only Global Overlay "#0000000d" remains

    Scenario: Search without the leading hash
      Given the value filter is off
      When I search for "0000000d"
      Then only Global Overlay "#0000000d" remains

  Rule: The clipboard reads "#0000000d" and the notification reads "Copied #0000000d to clipboard"

    Scenario: Copy the swatch
      Given Global Overlay shows "#0000000d"
      When I copy the swatch
      Then the clipboard reads "#0000000d" and the notification reads "Copied #0000000d to clipboard"

  Rule: Thumb disappears and only Switch Background "#d4d4d4" remains

    Scenario: Disable Inherited Colors
      Given I search for switch with Inherited Colors on and see Thumb with a dot
      When I disable Inherited Colors
      Then Thumb disappears and only Switch Background "#d4d4d4" remains

  Rule: Global Background reads "#0a0a0a" and the window stays light

    Scenario: Choose a different theme
      Given the theme menu is open
      When I choose Default Dark
      Then Global Background reads "#0a0a0a" and the window stays light
      And only Default Light has the active Check in the reopened list

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Page | A color theme viewer to explore colors organized by categories. |

  Rule: The surrounding window adopts the preview and the active mark moves to that theme

    Scenario: Choose Set Theme
      Given a different theme is in preview
      When I choose Set Theme
      Then the surrounding window adopts the preview and the active mark moves to that theme

  Rule: Both choices start clear

    Scenario: Inspect Inherited Colors and Expand All
      Given the initial options are visible
      When I inspect Inherited Colors and Expand All
      Then both choices start clear

  Rule: The menu check disappears and the categories collapse

    Scenario: Clear Expand All
      Given Expand All is checked
      When I clear Expand All
      Then the menu check disappears and the categories collapse

  Rule: A Copy icon appears beside that value

    Scenario: Hover over that swatch
      Given the right-hand swatch shows a hexadecimal value
      When I hover over that swatch
      Then a Copy icon appears beside that value

  Rule: The clipboard reads #ffffff and the icon changes briefly to Check

    Scenario: Activate its Copy icon
      Given a swatch shows #ffffff
      When I activate its Copy icon
      Then the clipboard reads #ffffff and the icon changes briefly to Check
      And the notification reads Copied #ffffff to clipboard

  Rule: Only Global Overlay "#0000000d" remains and transparent Tab Background is absent

    Scenario: Choose Filter By Value from its context menu
      Given I select Global Overlay in Default Light
      When I choose Filter By Value from its context menu
      Then only Global Overlay "#0000000d" remains and transparent Tab Background is absent

  Rule: All six Global entries return without other categories

    Scenario: Choose Show All Values from the context menu
      Given I search for Global and filter by the Overlay value
      When I choose Show All Values from the context menu
      Then all six Global entries return without other categories

  Rule: The 300 pixel category pane begins with Search and the samples sit on a checkerboard

    Scenario: Compare the category and sample panes
      Given Default Light is selected at the reference window width
      When I inspect the two panes
      Then the 300 pixel category pane begins with Search and the samples sit on a checkerboard
      And each sample occupies a 220 pixel column with its color name and value

  Rule: Tab Bar, Table and Warning appear in that order

    Scenario: Read the final categories
      Given Default Light is selected with Inherited Colors off and no filter
      When I scroll to the bottom of the sample pane
      Then Tab Bar, Table and Warning appear in that order
      And Warning contains Background and Foreground

  Rule: Both panes have zero groups and Default Light stays active

    Scenario: Search without matches
      Given I view Default Light
      When I search for "zzzzzz"
      Then both panes have zero groups and Default Light stays active

  Rule: The 20 groups and 81 names and values match visuals.md in reading order

    Scenario: Compare all samples
      Given I view Default Light with both options clear
      When I scroll through the sample pane
      Then the 20 groups and 81 names and values match visuals.md in reading order
      And no extra group or sample follows

  Rule: The category input has an empty value and the exact placeholder "Search..."

    Scenario: Read the category search prompt
      Given I have the component gallery open
      When I open Theme Colors
      Then the category input has an empty value and the exact placeholder "Search..."

  Rule: Compare exposed checker squares. The same pale gray and white squares alternate across both rows and columns

    Scenario: Compare exposed checker squares
      Given Default Light shows alternating 12 pixel squares behind Global
      When I scroll the sample pane to Warning
      Then the same pale gray and white squares alternate across both rows and columns
      And the upper left square inside the border stays pale gray
```

<!-- gallery-cases-end -->

```gherkin
Feature: Preview colors before applying a theme

  Rule: The active mark follows the applied theme

    Scenario: B4 — I choose Set Theme for the preview
      Given I preview a theme different from the active one
      When I choose Set Theme for the preview
      Then the surrounding window adopts the selected colors

    Scenario: B5 — I reopen the theme list
      Given I have applied the preview
      When I reopen the theme list
      Then the selected theme carries the active mark
```

<a id="scenario-reference-1"></a>

### Kit reference – A hexadecimal prefix finds matching color values

```gherkin
Rule: A hexadecimal prefix finds matching color values
Scenario: Search a color by its hexadecimal prefix
  Given a swatch shows a six-digit hexadecimal color
  When I enter # followed by its first four digits in Search
  Then the swatch remains in the results
  And swatches with the same prefix also remain
```

<a id="scenario-reference-2"></a>

### Kit reference – Theme previews support combined filters before application

```gherkin
Rule: Theme previews support combined filters before application
Scenario: Preview a different theme
  Given the selector marks the active light theme
  When I select a dark theme for preview
  Then the right panel uses the dark colors and dark checkerboard
  And the application still uses the light theme

Scenario: Combine text and value restrictions
  Given I choose Filter By Value on a color
  When I enter part of a color name
  Then the remaining entries match both restrictions
  And no empty category remains

Scenario: Apply the preview
  Given a different theme appears in the right panel
  When I click Set Theme
  Then the application uses that theme
  And the selector marks its name with a check
```

<a id="scenario-reference-3"></a>

### Kit reference – Color search supports shared values and categories

```gherkin
Rule: Color search supports shared values and categories
Scenario Outline: Identify four samples with one value
  Given the preview shows Default Light with inherited colors hidden
  When I enter "<query>" in the category search
  Then Global shows Foreground followed by Link
  And Primary shows only Active Background
  And Input shows only Caret
  And all four values read "#0a0a0a"
  And no other category remains

  Examples:
    | query   |
    | #0A0A0A |
    | 0a0a0a  |

Scenario: Search a complete category
  Given the preview shows Default Light
  When I enter "gLoBaL" in the category search
  Then only Global remains with its six colors in the order above

Scenario: Remove all matching colors
  Given the preview shows Default Light
  When I enter "no-match-987" in the category search
  Then no category and no color copy action remain
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B4 | I choose Set Theme for the preview | the surrounding window adopts the selected colors |
| B5 | I reopen the theme list | the selected theme carries the active mark |

## Scope

The gallery owns the example data and navigation. The component supplies the visible result.

## Laws

L1. The active mark follows the applied theme.

## Invariants

I1. Only an explicit application changes the active theme.
I2. Repeating an observation leaves the preview and active theme unchanged.

## Kit sections and images

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Theme selector | ChevronDown follows the theme name. In the menu a primary-colored Check precedes the active theme. Preview another theme and reopen the list before and after Set Theme. |
| Category sidebar and Options | Search precedes the filter text. Category chevrons indicate expansion. Small trailing squares show color samples. Check marks enabled Inherited Colors and Expand All. |

### Light · Theme selector, Set Theme, Options, category search, Global, Primary, Secondary, Accent, Base (partial)

[![Light · Theme selector, Set Theme, Options, category search, Global, Primary, Secondary, Accent, Base (partial)](../../../design/explorer-review/reference/light/78-theme-colors-visual-only.jpg)](../../../design/explorer-review/reference/light/78-theme-colors-visual-only.jpg)

### Light · Base (continued), Chart, Danger, Info, Input

[![Light · Base (continued), Chart, Danger, Info, Input](../../../design/explorer-review/reference/light/78-theme-colors-visual-only-page2.jpg)](../../../design/explorer-review/reference/light/78-theme-colors-visual-only-page2.jpg)

### Light · List, Muted, Sidebar, Skeleton, Slider

[![Light · List, Muted, Sidebar, Skeleton, Slider](../../../design/explorer-review/reference/light/78-theme-colors-visual-only-page3.jpg)](../../../design/explorer-review/reference/light/78-theme-colors-visual-only-page3.jpg)

### Light · Success, Switch, Tab, Tab Bar, Table, Warning

[![Light · Success, Switch, Tab, Tab Bar, Table, Warning](../../../design/explorer-review/reference/light/78-theme-colors-visual-only-page4.jpg)](../../../design/explorer-review/reference/light/78-theme-colors-visual-only-page4.jpg)

<!-- end Kit sections -->

## Verification

Run each scenario with independent data. Run desktop cases in Local and in-process Server modes. Verify signed Server separately. Compare preview and detail where available.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

### Named acceptance checks

[Explorer sections](../../../checks/explorer-coverage/01-language.md#themecolors) · [Reference images](../research/01-source.md#reference-images)

Record the actual observation and capture for each row in Local and in-process Server modes.
Compare preview and detail. Report any missing example separately.
The observations below define expectations. They do not report product results.

| Named check | Expected observation | Source |
| --- | --- | --- |
| 01 Reference behavior | Select a different theme. Its named color groups replace the previous preview. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/theme_story/color_theme_story.rs#L155) |
| 02 Reference behavior | Inspect Options. Inherited Colors and Expand All are separate choices. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/theme_story/color_theme_story.rs#L783) |
| 03 Theme color families | Open a color family. Each swatch has a name and readable value. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/theme_story/color_theme_story.rs#L294) |
| 04 Palette groups | Open a palette group. Each shade stays beside its value. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/theme_story/color_theme_story.rs#L294) |
| 05 Set Theme | Apply the preview. The surrounding window takes the selected colors. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/theme_story/color_theme_story.rs#L736) |
| 06 Inherited Colors | Toggle inherited colors. Inherited entries appear and disappear while the theme stays selected. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/theme_story/color_theme_story.rs#L788) |
| 07 Expand All | Enable Expand All. Every group opens without another selection. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/theme_story/color_theme_story.rs#L793) |

## Code layout

See the [proposed plan](../plans/03-story.md) for the test and production boundaries.

## Kit comparison

Use the [visual comparison](../checks/04-acceptance/visuals.md) and [gallery scenarios](#scenarios).
Check the exact `Search...` prompt and [adjacent checker squares](../checks/04-acceptance/visuals.md#search-prompt-and-checkerboard-evidence).
Compare all 20 groups and 81 explicit samples in reading order. Keep the two panes independent during scrolling.
Use the category context menu for Expand All and Collapse All. Use the leaf menu for value filters.
Check the selector before and after Set Theme. Reject a reset button or Paper and Ink substitutes.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).
