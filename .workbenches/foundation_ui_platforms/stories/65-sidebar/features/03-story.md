# Sidebar — Story

## Context

Follow a visible example from the component explorer.

The gallery registers [SidebarStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L133). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L433).

## Verbs (actions)

- Choose a nested item.

## Scope

Use the controls and examples named below in the component explorer or the linked shared example.

## Laws

- The breadcrumb shows the chosen parent and child.

## Invariants

- The selected route retains its identity after a sidebar placement change.

<!-- kit-reference-start -->
## Kit reference for Sidebar

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/sidebar_story.rs`.

Page title — **Sidebar**

Page description — “A composable, themeable and customizable sidebar component.”

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[CircleCheck](../../../design/kit-icons/circle-check.svg) · [File](../../../design/kit-icons/file.svg) · [CircleUser](../../../design/kit-icons/circle-user.svg) · [SquareTerminal](../../../design/kit-icons/square-terminal.svg) · [Bot](../../../design/kit-icons/bot.svg) · [BookOpen](../../../design/kit-icons/book-open.svg) · [Settings2](../../../design/kit-icons/settings-2.svg) · [Frame](../../../design/kit-icons/frame.svg) · [ChartPie](../../../design/kit-icons/chart-pie.svg) · [Map](../../../design/kit-icons/map.svg) · [GalleryVerticalEnd](../../../design/kit-icons/gallery-vertical-end.svg) · [ChevronsUpDown](../../../design/kit-icons/chevrons-up-down.svg) · [Plus](../../../design/kit-icons/plus.svg) · [Bell](../../../design/kit-icons/bell.svg)

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/circle-check.svg" width="24" height="24" alt="CircleCheck"> | CircleCheck | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/file.svg" width="24" height="24" alt="File"> | File | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/circle-user.svg" width="24" height="24" alt="CircleUser"> | CircleUser | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/square-terminal.svg" width="24" height="24" alt="SquareTerminal"> | SquareTerminal | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/bot.svg" width="24" height="24" alt="Bot"> | Bot | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/book-open.svg" width="24" height="24" alt="BookOpen"> | BookOpen | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/settings-2.svg" width="24" height="24" alt="Settings2"> | Settings2 | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/frame.svg" width="24" height="24" alt="Frame"> | Frame | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/chart-pie.svg" width="24" height="24" alt="ChartPie"> | ChartPie | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/map.svg" width="24" height="24" alt="Map"> | Map | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/gallery-vertical-end.svg" width="24" height="24" alt="GalleryVerticalEnd"> | GalleryVerticalEnd | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/chevrons-up-down.svg" width="24" height="24" alt="ChevronsUpDown"> | ChevronsUpDown | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/plus.svg" width="24" height="24" alt="Plus"> | Plus | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/bell.svg" width="24" height="24" alt="Bell"> | Bell | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/panel-left-open.svg" width="24" height="24" alt="PanelLeftOpen"> | PanelLeftOpen | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/panel-left-close.svg" width="24" height="24" alt="PanelLeftClose"> | PanelLeftClose | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/panel-right-open.svg" width="24" height="24" alt="PanelRightOpen"> | PanelRightOpen | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/panel-right-close.svg" width="24" height="24" alt="PanelRightClose"> | PanelRightClose | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/chevron-right.svg" width="24" height="24" alt="ChevronRight"> | ChevronRight | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/chevron-left.svg" width="24" height="24" alt="ChevronLeft"> | ChevronLeft | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/66-sidebar.jpg](../../../design/explorer-review/reference/light/66-sidebar.jpg) | 1141 × 1399 | 152, 1353 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 66-sidebar](../../../design/explorer-review/reference/light/66-sidebar.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Sidebar | 272 | 61 | 83 | 18 |
| A composable, themeable and customizable sidebar component. | 272 | 100 | 467 | 15 |
| Enterprise | 333 | 193 | 56 | 11 |
| Options | 1049 | 215 | 49 | 14 |
| Playground | 509 | 220 | 121 | 23 |
| Platform | 293 | 236 | 46 | 9 |
| A quick view of your workspace activity. | 509 | 258 | 255 | 13 |
| History | 318 | 296 | 45 | 13 |
| Active projects | 526 | 315 | 95 | 12 |
| Team members | 730 | 315 | 97 | 10 |
| Tasks completed | 934 | 315 | 107 | 12 |
| Starred | 318 | 327 | 46 | 11 |
| Settings | 318 | 359 | 52 | 14 |
| +2 this week | 526 | 391 | 70 | 9 |
| 4 online | 730 | 391 | 43 | 9 |
| +6% this month | 934 | 391 | 88 | 9 |
| Recent activity | 526 | 461 | 106 | 16 |
| Today | 1058 | 463 | 32 | 11 |
| Projects | 293 | 500 | 45 | 11 |
| Design review completed | 570 | 507 | 161 | 14 |
| 12 minutes ago | 570 | 531 | 84 | 11 |
| Project brief updated | 570 | 575 | 135 | 14 |
| 3 hours ago | 570 | 667 | 65 | 11 |

</details>

### Move navigation without changing the dashboard

Options offers Icon mode, Offcanvas mode, Fixed mode and Right Side. The summary shows 12 active projects, 28 team members and 84% completion.

[See the scenarios for Sidebar position changes preserve dashboard content](#scenario-reference-1).

### Pointer and keyboard behavior

Up and Down move through the menu. Home and End reach its ends. In left-to-right layouts Right opens and Left closes a branch. Reverse those two keys for right-to-left layouts.

### Open Sidebar from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/66-sidebar.jpg)

The desktop sidebar places **Sidebar** at position 66, counting Introduction as the first page.
The filter `bar` returns Scrollbar, Sidebar, StatusBar, Toolbar in that order. Initially it opens Scrollbar.

[See the scenarios for The exact Sidebar title opens the dashboard navigation examples](#scenario-reference-2).

### Follow the sidebar edge

The default transition takes 200 milliseconds. It starts and ends slowly.
In Icon mode the compact rail remains visible. In Offcanvas mode the whole sidebar leaves the content area.
Right Side moves the transition to the opposite edge. Fixed mode retains the full sidebar.

Kit sources under `crates` — `component/src/sidebar/mod.rs`.

### Symbols by state

The left toggle uses [PanelLeftOpen](../../../design/kit-icons/panel-left-open.svg) or [PanelLeftClose](../../../design/kit-icons/panel-left-close.svg). The right toggle uses [PanelRightOpen](../../../design/kit-icons/panel-right-open.svg) or [PanelRightClose](../../../design/kit-icons/panel-right-close.svg).
Menu branches use [ChevronRight](../../../design/kit-icons/chevron-right.svg) or [ChevronLeft](../../../design/kit-icons/chevron-left.svg) according to the reading direction.

Kit source under `crates/component/src` — `sidebar/mod.rs`, `sidebar/menu.rs`.

### Live Kit observation on Mac

Platform starts with Playground selected and expanded. Its children read History, Starred and Settings. The switch beside History starts off.
Models, Documentation and another Settings follow as separate branches.
Projects offers New Project before Design Engineering and Sales and Marketing.


### Text by example and state

| Example or state | Exact Kit text |
| --- | --- |
| Sidebar label | This is a label |
| Content trail | Breadcrumb |


### Distinguish the sidebar menus

Kit `sidebar_story.rs` starts expanded on the left in Icon mode with Playground active.
Options lists Icon mode, Offcanvas mode and Fixed mode before a divider.
Right Side, Click to Open and Dynamic Children follow the divider. All three start clear.

[See the scenarios for Sidebar company choices remain visible in the menu](#scenario-reference-3).

About belongs to the Platform group. New Project belongs to Projects.

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: Sidebar in the component gallery

  Rule: Company Name and Enterprise identify the organization

    Scenario: Open Sidebar
      Given I have the component gallery open
      When I open Sidebar
      Then Company Name and Enterprise identify the organization
      And Platform groups Playground, Models, Documentation and Settings
      And Projects includes Design Engineering, Sales and Marketing and Travel
      And Jason Lee appears in the footer
      And only Playground is selected and open on the left
      And the breadcrumb reads Breadcrumb, Home, Playground
      And the heading reads Playground above "A quick view of your workspace activity."
      And Travel is disabled and no Research project appears
      And Plus sits beside Projects above Design Engineering without a tooltip

  Rule: Company Name and Enterprise stay visible and Sales and Marketing stays selected

    Scenario: Choose Google Inc.
      Given Sales and Marketing is selected and the organization chooser is open
      When I choose Google Inc.
      Then Company Name and Enterprise stay visible and Sales and Marketing stays selected

  Rule: History, Starred and Settings appear under Playground in that order

    Scenario: Expand Playground
      Given Playground is collapsed
      When I expand Playground
      Then History, Starred and Settings appear under Playground in that order
      And the History switch is off

  Rule: Genesis, Explorer and Quantum appear together in order with Quantum disabled

    Scenario: Expand Models
      Given Playground is selected and Models is collapsed
      When I press the Models disclosure arrow
      Then Genesis, Explorer and Quantum appear together in order with Quantum disabled
      And the Playground selection stays unchanged

  Rule: The breadcrumb shows Documentation then Tutorial and the dashboard heading reads Documentation

    Scenario: Choose Tutorial
      Given Documentation is open
      When I choose Tutorial
      Then the breadcrumb shows Documentation then Tutorial and the dashboard heading reads Documentation
      And Tutorial alone is selected

  Rule: General, Team, Billing and Limits appear under Settings in that order

    Scenario: Read its children
      Given Settings is open
      When I read its children
      Then General, Team, Billing and Limits appear under Settings in that order

  Rule: Active projects shows 12 and +2 this week

    Scenario: Read the workspace figures
      Given the dashboard shows three equal cards in one row
      When I read the workspace figures
      Then Active projects shows 12 and +2 this week
      And Team members shows 28 and 4 online
      And Tasks completed shows 84% and +6% this month

  Rule: I see exactly these rows in order

    Scenario: Read Today
      Given Recent activity is visible
      When I read Today
      Then I see exactly these rows in order
        | Title | Time |
        | Design review completed | 12 minutes ago |
        | Project brief updated | 1 hour ago |
        | Maya joined the workspace | 3 hours ago |

  Rule: The rail measures 48 pixels and hides labels, suffixes and children

    Scenario: Collapse it
      Given Playground is selected in the expanded left sidebar in Icon mode
      When I collapse it
      Then the rail measures 48 pixels and hides labels, suffixes and children
      And the Playground icon stays selected and the breadcrumb ends at Playground

  Rule: The navigation releases its full width and its rows disappear

    Scenario: Collapse the sidebar
      Given Tutorial is selected under Documentation in Offcanvas mode
      When I collapse the sidebar
      Then the navigation releases its full width and its rows disappear
      And the breadcrumb still reads Breadcrumb, Home, Documentation, Tutorial

  Rule: The sidebar measures 220 pixels and the toggle and divider disappear

    Scenario: Select Fixed mode
      Given Sales and Marketing is selected in the collapsed left icon rail
      When I select Fixed mode
      Then the sidebar measures 220 pixels and the toggle and divider disappear
      And Sales and Marketing remains selected

  Rule: The expanded navigation moves to the right at 220 pixels

    Scenario: Enable Right Side
      Given Tutorial is selected under Documentation in the expanded left sidebar in Icon mode
      When I enable Right Side
      Then the expanded navigation moves to the right at 220 pixels
      And Tutorial remains selected under Documentation

  Rule: Child A and Child B appear beneath Design Engineering in order

    Scenario: Open the dynamic branch
      Given Dynamic Children is on and Design Engineering is closed
      And Sales and Marketing is selected
      When I press the Design Engineering disclosure arrow
      Then Child A and Child B appear beneath Design Engineering in order
      And Sales and Marketing stays selected

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Sidebar | A composable, themeable and customizable sidebar component. |

  Rule: Twitter Inc., Meta Platforms and Google Inc. appear in order

    Scenario: Open the company menu
      Given the company control is visible
      When I open the company menu
      Then Twitter Inc., Meta Platforms and Google Inc. appear in order

  Rule: Documentation opens with Introduction, Get Started, Tutorial and Changelog in order

    Scenario: Expand Documentation
      Given Click to Open is enabled and Documentation is closed
      And Models is closed and the breadcrumb reads Breadcrumb, Home, Models, Genesis
      When I activate the Documentation row
      Then Documentation opens with Introduction, Get Started, Tutorial and Changelog in order
      And the disclosure arrow points down
      And Documentation alone is selected
      And the breadcrumb reads Breadcrumb, Home, Documentation
      And the dashboard heading reads Documentation

  Rule: The breadcrumb reads Breadcrumb, Home, Documentation without Tutorial

    Scenario: Clear the selected child
      Given the breadcrumb reads Breadcrumb, Home, Documentation, Tutorial
      When I choose Documentation in the breadcrumb
      Then the breadcrumb reads Breadcrumb, Home, Documentation without Tutorial

  Rule: The dashboard heading reads Playground and the breadcrumb reads Breadcrumb, Home, Playground

    Scenario: Return to Playground
      Given the breadcrumb ends at Documentation without a child
      When I choose Home
      Then the dashboard heading reads Playground and the breadcrumb reads Breadcrumb, Home, Playground

  Rule: Documentation stays open with Introduction, Get Started, Tutorial and Changelog in order

    Scenario: Keep Documentation open on the second activation
      Given Click to Open is enabled and Documentation is selected after its first activation
      And Introduction, Get Started, Tutorial and Changelog are visible in order under Documentation
      And the breadcrumb reads Breadcrumb, Home, Documentation
      When I activate the Documentation row again
      Then Documentation stays open with Introduction, Get Started, Tutorial and Changelog in order
      And the disclosure arrow still points down
      And Documentation alone stays selected
      And the breadcrumb still reads Breadcrumb, Home, Documentation
      And the dashboard heading still reads Documentation

  Rule: Exactly one tooltip reads "New Project"

    Scenario: Name the Projects action
      Given Playground is selected and the Projects header has no tooltip
      When I hover over Plus beside Projects
      Then exactly one tooltip reads "New Project"
      And Playground remains selected without a project name prompt

  Rule: The tooltip disappears

    Scenario: Dismiss the Projects tooltip
      Given the New Project tooltip is visible beside Plus and Playground is selected
      When I move the pointer to the Active projects value
      Then the tooltip disappears
      And Playground stays selected without a project name prompt

  Rule: No project name prompt or new project row appears

    Scenario: Activate Plus
      Given Design Engineering is selected and Projects shows Plus
      When I click Plus
      Then no project name prompt or new project row appears
      And Design Engineering stays selected

  Rule: The context menu reads "This is a label"

    Scenario: Open the History context menu
      Given Playground is selected and History has focus
      When I press Shift and F10 together
      Then the context menu reads "This is a label"
      And Playground stays selected

  Rule: Reject Quantum. Explorer stays selected and the breadcrumb reads Breadcrumb, Home, Models, Explorer

    Scenario: Reject Quantum
      Given Explorer is selected under Models and Quantum is disabled
      When I click Quantum
      Then Explorer stays selected and the breadcrumb reads Breadcrumb, Home, Models, Explorer

  Rule: Reject Travel. Explorer stays selected and the breadcrumb reads Breadcrumb, Home, Models, Explorer

    Scenario: Reject Travel
      Given Explorer is selected under Models and Travel is disabled
      When I click Travel
      Then Explorer stays selected and the breadcrumb reads Breadcrumb, Home, Models, Explorer

  Rule: The History, Genesis, Introduction and General switches are on

    Scenario: Share the first child switch
      Given Tutorial is selected and Playground, Models, Documentation and Settings are open
      And the History, Genesis, Introduction and General switches are off
      When I turn on the History switch
      Then the History, Genesis, Introduction and General switches are on
      And Tutorial stays selected under Documentation

  Rule: The Sales and Marketing icon alone is selected

    Scenario: Choose Sales and Marketing from the rail
      Given the left icon rail shows Playground selected
      When I activate the Sales and Marketing icon
      Then the Sales and Marketing icon alone is selected
      And the breadcrumb reads Breadcrumb, Home, Sales and Marketing

  Rule: The left sidebar measures 220 pixels and shows Sales and Marketing selected

    Scenario: Reopen the left icon rail
      Given the left icon rail shows Sales and Marketing selected
      When I press the sidebar toggle
      Then the left sidebar measures 220 pixels and shows Sales and Marketing selected

  Rule: The sidebar measures 220 pixels and shows Tutorial selected under Documentation

    Scenario: Reopen Offcanvas
      Given the navigation is hidden in Offcanvas mode and the breadcrumb reads Breadcrumb, Home, Documentation, Tutorial
      When I press the sidebar toggle
      Then the sidebar measures 220 pixels and shows Tutorial selected under Documentation
      And the breadcrumb still reads Breadcrumb, Home, Documentation, Tutorial

  Rule: The right rail measures 48 pixels and hides Tutorial

    Scenario: Collapse on the right
      Given Tutorial is selected under Documentation in the expanded right sidebar in Icon mode
      When I press the sidebar toggle
      Then the right rail measures 48 pixels and hides Tutorial
      And the breadcrumb still reads Breadcrumb, Home, Documentation, Tutorial

  Rule: The right sidebar measures 220 pixels and shows Tutorial selected under Documentation

    Scenario: Reopen on the right
      Given the right icon rail is collapsed and the breadcrumb reads Breadcrumb, Home, Documentation, Tutorial
      When I press the sidebar toggle
      Then the right sidebar measures 220 pixels and shows Tutorial selected under Documentation
      And the breadcrumb still reads Breadcrumb, Home, Documentation, Tutorial

  Rule: Sales and Marketing stays selected and Child A stays unselected

    Scenario: Activate Child A
      Given Sales and Marketing is selected and Design Engineering shows Child A and Child B
      When I activate Child A
      Then Sales and Marketing stays selected and Child A stays unselected

  Rule: Sales and Marketing stays selected and Child B stays unselected

    Scenario: Activate Child B
      Given Sales and Marketing is selected and Design Engineering shows Child A and Child B
      When I activate Child B
      Then Sales and Marketing stays selected and Child B stays unselected

  Rule: Both generated rows disappear and Sales and Marketing stays selected

    Scenario: Remove the generated children
      Given Sales and Marketing is selected and Design Engineering shows Child A and Child B
      When I disable Dynamic Children
      Then both generated rows disappear and Sales and Marketing stays selected

  Rule: Design Engineering opens with Child A and Child B in order

    Scenario: Enable Dynamic Children
      Given Sales and Marketing is selected and Dynamic Children is off
      When I enable Dynamic Children
      Then Design Engineering opens with Child A and Child B in order
      And Sales and Marketing stays selected

  Rule: Tutorial receives no focus and the breadcrumb still reads Breadcrumb, Home, Documentation, Tutorial

    Scenario: Reject focus inside the hidden sidebar
      Given Offcanvas hides the navigation and the breadcrumb reads Breadcrumb, Home, Documentation, Tutorial
      When I try to focus Tutorial
      Then Tutorial receives no focus and the breadcrumb still reads Breadcrumb, Home, Documentation, Tutorial
```

<!-- gallery-cases-end -->

```gherkin
Rule: The breadcrumb shows the chosen parent and child

  Scenario: The breadcrumb shows the chosen parent and child
    Given The Offcanvas sidebar is open and a nested item is visible
    When I choose a nested item
    Then The breadcrumb shows the chosen parent and child
```

```gherkin
Rule: The same primary destination is selected after reopening

  Scenario: The same primary destination is selected after reopening
    Given The sidebar is collapsed with Icon selected
    When I open it with the toggle
    Then The same primary destination is selected after reopening
```

<a id="scenario-reference-1"></a>

### Kit reference – Sidebar position changes preserve dashboard content

```gherkin
Rule: Sidebar position changes preserve dashboard content
Scenario: Move navigation without changing the dashboard
  Given the sidebar is visible on the left
  When I enable Right Side
  Then navigation appears at the right edge
  And the three cards still read 12, 28 and 84%
```

<a id="scenario-reference-2"></a>

### Kit reference – The exact Sidebar title opens the dashboard navigation examples

```gherkin
Rule: The exact Sidebar title opens the dashboard navigation examples
Scenario: Choose Sidebar among matching titles
  Given the sidebar search contains "bar"
  When I choose the row named "Sidebar"
  Then the highlighted row, heading and status name all read "Sidebar"
  And the sidebar search still contains "bar"
  And the body shows the Sidebar example
```

<a id="scenario-reference-3"></a>

### Kit reference – Sidebar company choices remain visible in the menu

```gherkin
Rule: Sidebar company choices remain visible in the menu
Scenario: Read the company choices
  Given the sidebar shows the company control with paired up and down chevrons
  When I open that control
  Then the entries read Twitter Inc., Meta Platforms and Google Inc. in order
  And the six sidebar configuration choices stay outside this menu
```

## Gallery acceptance checks

Use the [section measurements and manual checks](../checks/04-acceptance/visuals.md).
Run all 36 gallery scenarios in local and in-process server modes.


- **Sidebar options**. Compare the three collapse modes and the placement, opening and children options below. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L108)
- **Navigation content**. Check the named route and project actions below. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L440-L455)
- **Icon mode**. Collapse to an icon rail. Its destination stays reachable. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L108)
- **Offcanvas mode**. Collapse off screen. The toggle restores the same destination. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L108)
- **Fixed mode**. Check that fixed mode keeps the sidebar visible. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L108)
- **Right side**. Place the sidebar on the right and check that the selected destination stays the same. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L108)
- **Click to open**. Activate a parent and check that its children open when the option is enabled. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L108)
- **Dynamic children**. Check Child A then Child B under Design Engineering. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L620-L634)
- **Primary items**. Choose a primary item and check the breadcrumb updates. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L550)
- **Nested items**. Choose a nested item and check the breadcrumb shows its parent and child. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L550)
- **Generated child selection**. Activate each generated child. Neither changes the breadcrumb. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L620-L634)
- **Nested switch**. Toggle History. Genesis shares its value. Neither switch selects a route. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L569-L598)
- **New project**. Hover over Plus for New Project. Activation leaves the route unchanged and opens no prompt. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sidebar_story.rs#L605-L614)

## Kit sections and images

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Company and footer | GalleryVerticalEnd sits on a green tile beside Company Name. CircleUser leads Jason Lee. Both expanded rows end in ChevronsUpDown. Icon mode removes the company tile background. |
| Platform | SquareTerminal leads Playground, Bot leads Models, BookOpen leads Documentation and Settings2 leads Settings. Disclosure chevrons indicate expansion. The icons remain in Icon mode. |
| Projects | Frame leads Design Engineering with a Bell and a red dot. ChartPie leads Sales and Marketing with a trailing Settings2. Map leads Travel. The group action uses Plus with New Project. |
| Recent activity | CircleCheck leads Design review completed. File leads Project brief updated. CircleUser leads Maya joined the workspace. |
| Sidebar toggle and Options | The toggle beside the breadcrumb uses PanelLeftClose when expanded and PanelLeftOpen when collapsed. Right Side uses PanelRightClose and PanelRightOpen. Check identifies the active mode and enabled options. |

### Light · Company Name, Platform, Projects, Jason Lee, breadcrumb, Playground, summary cards and Recent activity

[![Light · Company Name, Platform, Projects, Jason Lee, breadcrumb, Playground, summary cards and Recent activity](../../../design/explorer-review/reference/light/66-sidebar.jpg)](../../../design/explorer-review/reference/light/66-sidebar.jpg)

<!-- end Kit sections -->

## Verification

Use the [proposed plan](../plans/03-story.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)
