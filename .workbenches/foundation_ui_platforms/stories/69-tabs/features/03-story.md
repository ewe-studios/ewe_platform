# Tabs — Story

## Context

Follow a visible example from the component explorer.

The gallery registers [TabsStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L142). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L154).

## Verbs (actions)

- Activate Documents. Compare the same position in all seven linked rows.
- Change size and maximum width. Toggle More menu through Options.
- Add, remove, drag and close dynamic tabs. Inspect folder and strip icons separately.

## Scope

Use the controls and examples named below in the component explorer or the linked shared example.

## Laws

- The selected indicator moves to Documents.

## Invariants

- A rejected action preserves the shared position. An enabled Profile can set position one even in rows with disabled Profile.
- A shorter row has no active item when the shared position exceeds its last index.
- Dynamic Tabs keeps one or more tabs. Drag preserves identity. Close keeps the old position or the last remaining position.
- Only Add Tab allocates the next number. It selects and reveals the new tab.

<!-- kit-reference-start -->
## Kit reference for Tabs

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/tabs_story.rs`.

Page title — **Tabs**

Page description — “A set of layered sections of content—known as tab panels—that are displayed one at a time.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Tabs | — |
| Underline Tabs | — |
| Pill Tabs | — |
| Outline Tabs | — |
| Segmented Tabs | — |
| Folder Tabs | — |
| Dynamic Tabs | Tabs can be added, removed, and composed with prefix and suffix content. Right-click a tab to close it, the others, or those to its right. Drag a tab onto another to move it before or after that tab. |
| Filling Space | Segmented tabs can share the available width equally. |

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[ArrowLeft](../../../design/kit-icons/arrow-left.svg) · [ArrowRight](../../../design/kit-icons/arrow-right.svg) · [Inbox](../../../design/kit-icons/inbox.svg) · [Ellipsis](../../../design/kit-icons/ellipsis.svg) · [Bot](../../../design/kit-icons/bot.svg) · [Calendar](../../../design/kit-icons/calendar.svg) · [Map](../../../design/kit-icons/map.svg) · [Close](../../../design/kit-icons/close.svg) · [Plus](../../../design/kit-icons/plus.svg) · [BookOpen](../../../design/kit-icons/book-open.svg)

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/arrow-left.svg" width="24" height="24" alt="ArrowLeft"> | ArrowLeft | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/arrow-right.svg" width="24" height="24" alt="ArrowRight"> | ArrowRight | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/inbox.svg" width="24" height="24" alt="Inbox"> | Inbox | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/ellipsis.svg" width="24" height="24" alt="Ellipsis"> | Ellipsis | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/bot.svg" width="24" height="24" alt="Bot"> | Bot | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/calendar.svg" width="24" height="24" alt="Calendar"> | Calendar | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/map.svg" width="24" height="24" alt="Map"> | Map | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/close.svg" width="24" height="24" alt="Close"> | Close | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/plus.svg" width="24" height="24" alt="Plus"> | Plus | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/book-open.svg" width="24" height="24" alt="BookOpen"> | BookOpen | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/75-tabs.jpg](../../../design/explorer-review/reference/light/75-tabs.jpg) | 1141 × 1399 | 220, 286, 355, 424, 493, 558, 627, 692, 761, 826, 895, 1029, 1046, 1149, 1262, 1350 |
| [light/75-tabs-page2.jpg](../../../design/explorer-review/reference/light/75-tabs-page2.jpg) | 1141 × 1399 | 200, 269, 338, 407, 472, 541, 606, 675, 740, 809, 943, 960, 1063, 1176, 1264, 1329 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 75-tabs](../../../design/explorer-review/reference/light/75-tabs.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Tabs | 271 | 61 | 51 | 18 |
| Tabs | 272 | 192 | 33 | 12 |
| Profile | 430 | 248 | 40 | 11 |
| Account | 349 | 249 | 53 | 10 |
| Documents | 498 | 249 | 72 | 10 |
| Underline Tabs | 272 | 327 | 107 | 12 |
| Account | 288 | 384 | 53 | 10 |
| Pill Tabs | 272 | 465 | 58 | 12 |
| Outline Tabs | 272 | 599 | 89 | 12 |
| Profile | 394 | 654 | 40 | 11 |
| Documents &amp; Files | 474 | 654 | 119 | 11 |
| Settings | 814 | 654 | 52 | 14 |
| Mail | 633 | 655 | 25 | 10 |
| Appearance | 697 | 655 | 77 | 13 |
| About | 905 | 655 | 38 | 10 |
| License | 983 | 655 | 48 | 10 |
| Segmented Tabs | 272 | 733 | 120 | 15 |
| Settings | 505 | 788 | 52 | 14 |
| About | 584 | 789 | 38 | 10 |
| License | 650 | 789 | 48 | 10 |
| Folder Tabs | 272 | 867 | 83 | 12 |
| Dynamic Tabs | 272 | 1087 | 100 | 15 |
| onto another to move it before or after that tab. | 272 | 1125 | 263 | 9 |
| Filling Space | 272 | 1303 | 90 | 15 |

[Light · 75-tabs-page2](../../../design/explorer-review/reference/light/75-tabs-page2.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Tabs | 271 | 61 | 51 | 18 |
| Profile | 430 | 162 | 40 | 11 |
| Settings | 755 | 162 | 52 | 14 |
| About | 834 | 162 | 38 | 11 |
| Account | 349 | 163 | 53 | 10 |
| Underline Tabs | 272 | 240 | 107 | 13 |
| Pill Tabs | 272 | 378 | 58 | 13 |
| Outline Tabs | 272 | 512 | 89 | 13 |
| Profile | 394 | 568 | 40 | 11 |
| Documents &amp; Files | 474 | 568 | 119 | 11 |
| Mail | 633 | 568 | 25 | 11 |
| Settings | 814 | 568 | 52 | 14 |
| Appearance | 697 | 569 | 77 | 13 |
| About | 905 | 569 | 38 | 10 |
| License | 983 | 569 | 48 | 10 |
| Segmented Tabs | 272 | 647 | 120 | 15 |
| Settings | 505 | 702 | 52 | 14 |
| License | 650 | 702 | 48 | 11 |
| About | 584 | 703 | 38 | 10 |
| Folder Tabs | 272 | 781 | 83 | 12 |
| Dynamic Tabs | 272 | 1000 | 100 | 16 |
| onto another to move it before or after that tab. | 272 | 1039 | 266 | 9 |
| Filling Space | 272 | 1216 | 90 | 16 |
| Segmented tabs can share the available width equally. | 272 | 1240 | 302 | 11 |
| About | 475 | 1291 | 38 | 11 |
| Profile | 881 | 1291 | 40 | 11 |

</details>

### Skip a disabled profile tab

In the strip containing Documents & Files, keep Profile disabled. Mail, Appearance, Settings, About and License follow Documents & Files.

[See the scenarios for Keyboard navigation skips the disabled profile tab](#scenario-reference-1).

### Pointer and keyboard behavior

Use Left and Right on horizontal strips. Reverse direction in a right-to-left layout. Vertical strips use Up and Down.
Home and End reach the first and last enabled tabs. Skip disabled tabs when moving between neighbors.

### Open Tabs from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/75-tabs.jpg)

The desktop sidebar places **Tabs** at position 75, counting Introduction as the first page.
The filter `tab` returns DataTable, Reveal Tab Focus, Table, Tabs in that order. Initially it opens DataTable.

[See the scenarios for The exact Tabs title opens tab strip examples](#scenario-reference-2).

### Track the selected tab

For an animated indicator, follow both its leading edge and width when selecting a wider label.
The indicator settles under the newly selected label. The enabled foreground color transition takes 200 milliseconds and eases at both ends.
The default spring response is 280 milliseconds. The final fraction of the movement can continue past that time.

Kit sources under `crates` — `component/src/tab/tab_bar.rs`, `component/src/tab/tab.rs`, `component/src/theme/motion.rs`, `base/src/motion.rs`.

### Live Kit observation on Mac

The controls read Size: Medium, Max width: Unlimited and Options.
The first two strips show Account, Profile, Documents, Mail, Appearance, Settings, About and License.
Account starts selected in both. Profile is disabled in the first strip and available in the second.


### Shared positions across tab strips

The Mac shows eight separate strips. A choice updates the position across seven strips.
Dynamic Tabs keeps its own position. The same position can have a different name in another strip.

| Strip | After Mail in Tabs | After Profile in Underline Tabs |
| --- | --- | --- |
| Tabs | Mail | Profile, still disabled |
| Underline Tabs | Mail | Profile |
| Pill Tabs | Mail | Profile, still disabled |
| Outline Tabs | Mail | Profile, still disabled |
| Segmented Tabs | Appearance | Calendar symbol |
| Folder Tabs | Mail | Profile |
| Dynamic Tabs | Tab 0 | Tab 0 |
| Filling Space | Neither tab | Profile |

[See the scenarios for Tab selection follows the enabled position in each strip](#scenario-reference-3).


### Close dynamic tabs relative to the chosen tab

Open the secondary menu on a tab in Dynamic Tabs. Kit `tabs_story.rs` uses the clicked position after any reorder.

[See the scenarios for Tab closing commands use the order after a move](#scenario-reference-4).

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: Tabs in the component gallery

  Rule: Tabs, Underline, Pill, Outline and Folder start on Account

    Scenario: Open Tabs
      Given I have the component gallery open
      When I open Tabs
      Then Tabs, Underline, Pill, Outline and Folder start on Account
      And Profile is disabled only in Tabs, Pill and Outline
      And Segmented Tabs starts on Bot and Dynamic Tabs starts on Tab 0
      And the eight strips contain 8, 8, 8, 8, 7, 8, 3 and 2 tabs respectively
      And the toolbar reads "Size: Medium", "Max width: Unlimited" and "Options" in order
      And Underline Tabs, Pill Tabs, Outline Tabs, Segmented Tabs, Folder Tabs, Dynamic Tabs and Filling Space appear in order
      And the dynamic strip starts with Tab 0, Tab 1 and Tab 2 in order
      And Filling Space shows About selected before Profile

  Rule: Mail becomes active in Tabs, Underline, Pill, Outline and Folder

    Scenario: Choose Mail
      Given Account is current in Underline Tabs
      When I choose Mail
      Then Mail becomes active in Tabs, Underline, Pill, Outline and Folder
      And Appearance becomes current in Segmented Tabs and neither Filling Space item is active
      And the dynamic tab stays unchanged

  Rule: Mail remains active and Profile stays unavailable

    Scenario: Choose Profile
      Given Mail is current in a strip with Profile disabled
      When I choose Profile
      Then Mail remains active and Profile stays unavailable

  Rule: Unlimited, 60px, 90px, 120px and 160px appear in order with one check

    Scenario: Read the choices
      Given the maximum width menu is open
      When I read the choices
      Then Unlimited, 60px, 90px, 120px and 160px appear in order with one check

  Rule: Documents & Files ends in an ellipsis inside Pill and Outline with no close action

    Scenario: Choose 60px
      Given long captions are visible
      When I choose 60px
      Then Documents & Files ends in an ellipsis inside Pill and Outline with no close action
      And the current selection stays unchanged

  Rule: Both Documents & Files captions grow beyond 60px and retain the full label

    Scenario: Choose Unlimited
      Given width is limited to 60px
      When I choose Unlimited
      Then both Documents & Files captions grow beyond 60px and retain the full label

  Rule: Tab 3 appears after Tab 2, becomes active and scrolls into view

    Scenario: Choose Add Tab
      Given there are three dynamic tabs
      When I choose Add Tab
      Then Tab 3 appears after Tab 2, becomes active and scrolls into view

  Rule: Tab 3 disappears and Tab 2 becomes current

    Scenario: Choose Remove Last
      Given Tab 3 is active
      When I choose Remove Last
      Then Tab 3 disappears and Tab 2 becomes current

  Rule: Tab 4 becomes current without reusing Tab 3

    Scenario: Add another tab
      Given Tab 3 has been removed
      When I add another tab
      Then Tab 4 becomes current without reusing Tab 3

  Rule: Tab 1 precedes Tab 2 and Tab 2 stays current

    Scenario: Close Tab 0
      Given Tab 2 is current
      When I choose Close from the context menu of Tab 0
      Then Tab 1 precedes Tab 2 and Tab 2 stays current

  Rule: Only Tab 1 remains and it is active

    Scenario: Choose Close Others on Tab 1
      Given the strip contains Tab 0, Tab 1 and Tab 2
      When I choose Close Others on Tab 1
      Then only Tab 1 remains and it is active

  Rule: Only Tab 0 and Tab 1 remain in order and Tab 1 is active

    Scenario: Choose Close to the Right on Tab 1
      Given Tab 2 is active after Tab 0 and Tab 1
      When I choose Close to the Right on Tab 1
      Then only Tab 0 and Tab 1 remain in order and Tab 1 is active

  Rule: The new order is Tab 1, Tab 0, Tab 2 and the selected identity stays Tab 1

    Scenario: Drag Tab 1 before Tab 0
      Given Tab 1 is active
      When I drag Tab 1 before Tab 0
      Then the new order is Tab 1, Tab 0, Tab 2 and the selected identity stays Tab 1

  Rule: The selected tab becomes visible and the previous tab loses its active mark

    Scenario: Choose an overflowed tab from More
      Given the window is narrow and More menu is on
      When I choose an overflowed tab from More
      Then the selected tab becomes visible and the previous tab loses its active mark

  Rule: The segments grow equally and their labels stay centered

    Scenario: Widen the window
      Given the filling example has spare space
      When I widen the window
      Then the segments grow equally and their labels stay centered

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Page | A set of layered sections of content—known as tab panels—that are displayed one at a time. |
        | Dynamic Tabs | Tabs can be added, removed, and composed with prefix and suffix content. Right-click a tab to close it, the others, or those to its right. Drag a tab onto another to move it before or after that tab. |
        | Filling Space | Segmented tabs can share the available width equally. |

  Rule: Profile is unavailable in Tabs, Pill and Outline and available in Underline, Folder and Filling Space

    Scenario: Compare all Profile actions
      Given the shared selection starts at Account
      When I compare all Profile actions
      Then Profile is unavailable in Tabs, Pill and Outline and available in Underline, Folder and Filling Space
      And Bot is active before Calendar, Map, Appearance, Settings, About and License in Segmented Tabs

  Rule: Folder and Filling Space select Profile and Segmented Tabs selects Calendar

    Scenario: Choose Profile in Underline Tabs
      Given Account is active
      When I choose Profile in Underline Tabs
      Then Folder and Filling Space select Profile and Segmented Tabs selects Calendar

  Rule: Profile stays in the strip and the tab count stays unchanged

    Scenario: Press the close cross on the Profile folder
      Given Profile is active in Folder Tabs
      When I press the close cross on the Profile folder
      Then Profile stays in the strip and the tab count stays unchanged

  Rule: No new folder appears and Dynamic Tabs retains its three tabs

    Scenario: Click the plus next to Folder Tabs
      Given the original eight folders are visible
      When I click the plus next to Folder Tabs
      Then no new folder appears and Dynamic Tabs retains its three tabs

  Rule: More menu is unchecked and the first strip still ends with Inbox and Ellipsis

    Scenario: Check the original overflow option
      Given Tabs has just opened
      When I open Options
      Then More menu is unchecked and the first strip still ends with Inbox and Ellipsis

  Rule: Each of the first six strips has a More menu

    Scenario: Enable the overflow menu
      Given Options shows More menu unchecked and the first strip overflows
      When I choose More menu
      Then each of the first six strips has a More menu
      And the caret precedes Inbox and Ellipsis in Tabs
      And Dynamic Tabs and Filling Space have no More menu

  Rule: The overflow menu disappears and Inbox and Ellipsis remain

    Scenario: Disable the overflow menu
      Given Options shows More menu checked and the first strip overflows
      When I choose More menu
      Then the overflow menu disappears and Inbox and Ellipsis remain

  Rule: About becomes active there and Account becomes active in Tabs

    Scenario: Use the first position in Filling Space
      Given Filling Space shows About before Profile with Profile selected
      When I choose About in Filling Space
      Then About becomes active there and Account becomes active in Tabs
      And Bot becomes active and Tab 0 remains active
```

<!-- gallery-cases-end -->

```gherkin
Rule: The selected indicator moves to Documents

  Scenario: The selected indicator moves to Documents
    Given Account is selected in the Tabs example
    When I activate Documents
    Then The selected indicator moves to Documents
```

```gherkin
Rule: One tab appears after the existing tabs

  Scenario: One tab appears after the existing tabs
    Given The Dynamic Tabs section has several tabs
    When I choose Add Tab
    Then One tab appears after the existing tabs
```

<a id="scenario-reference-1"></a>

### Kit reference – Keyboard navigation skips the disabled profile tab

```gherkin
Rule: Keyboard navigation skips the disabled profile tab
Scenario: Skip a disabled profile tab
  Given Documents & Files is selected
  When I click the disabled Profile tab
  Then Documents & Files remains selected
  And Profile stays visibly disabled
```

<a id="scenario-reference-2"></a>

### Kit reference – The exact Tabs title opens tab strip examples

```gherkin
Rule: The exact Tabs title opens tab strip examples
Scenario: Choose Tabs among matching titles
  Given the sidebar search contains "tab"
  When I choose the row named "Tabs"
  Then the highlighted row, heading and status name all read "Tabs"
  And the sidebar search still contains "tab"
  And the body shows the Tabs example
```

<a id="scenario-reference-3"></a>

### Kit reference – Tab selection follows the enabled position in each strip

```gherkin
Rule: Tab selection follows the enabled position in each strip
Scenario: Select the fourth position across strips of different lengths
  Given Dynamic Tabs shows Tab 0
  When I select Mail in Tabs
  Then Segmented Tabs selects Appearance after Bot, Calendar and Map
  And Filling Space selects neither About nor Profile
  And Dynamic Tabs still selects Tab 0

Scenario: Select the second position through an enabled tab
  Given Mail is active in Tabs
  When I choose Profile in Underline Tabs
  Then the disabled Profile in Tabs also shows selection
  And the Calendar symbol shows selection in Segmented Tabs
  And Filling Space selects Profile
  And Dynamic Tabs still selects Tab 0
```

<a id="scenario-reference-4"></a>

### Kit reference – Tab closing commands use the order after a move

```gherkin
Rule: Tab closing commands use the order after a move
Scenario Outline: Apply a closing command to the middle tab
  Given the dynamic strip contains Tab 0, Tab 1 and Tab 2 in that order
  And the secondary menu belongs to Tab 1
  When I choose <command>
  Then the strip retains <tabs> in order

  Examples:
    | command            | tabs         |
    | Close              | Tab 0, Tab 2 |
    | Close Others       | Tab 1        |
    | Close to the Right | Tab 0, Tab 1 |

Scenario: Close only tabs to the right after a reorder
  Given I drag Tab 2 before Tab 0
  And I open the secondary menu on Tab 0
  When I choose Close to the Right
  Then Tab 2 remains before Tab 0
  And Tab 1 disappears
```

## Gallery acceptance checks

[Measured section layout and manual checks](../checks/04-acceptance/visuals.md)

Run all 24 [gallery examples](#scenarios) locally and through the in-process server.
Compare all eight headings in order. Check 52 initial tabs across the eight strips.
Use XSmall, Small, Medium and Large in order. Medium starts checked.
The More menu lists the complete row in order. A check identifies its current item.
Dynamic Tabs and Filling Space never receive this menu.

- **Tabs**. Check the disabled Profile tab, the visible selection and More menu at a constrained width. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L208-L255)
- **Underline Tabs**. Select another tab and check that the underline follows it. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L258-L277)
- **Pill Tabs**. Compare the selected pill with the disabled Profile pill. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L280-L299)
- **Outline Tabs**. Compare outlines and the selected state. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L302-L321)
- **Segmented Tabs**. Activate a segment and verify its selection appearance. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L324-L339)
- **Folder Tabs**. Use a folder tab action separately from selecting its label. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L342-L390)
- **Dynamic Tabs**. Add and remove a tab. Check the resulting order and active tab after each action. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L393-L466)
- **Filling Space**. Compare the flexible About and Profile widths with the space available. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tabs_story.rs#L469-L484)

## Kit sections and images

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Tabs | ArrowLeft and ArrowRight precede Account. Inbox and Ellipsis follow License. Underline Tabs, Pill Tabs and Outline Tabs use text labels. |
| Segmented Tabs | Bot, Calendar and Map occupy the first three positions before Appearance, Settings, About and License. |
| Folder Tabs | Close follows each label. Plus follows the last folder tab. Scroll to inspect the end of the strip. |
| Dynamic Tabs | BookOpen precedes each tab name. Close follows each name. Check that both symbols stay with the name after reordering. Add Tab and Remove Last use text. |

### Light · Tabs, Underline Tabs, Pill Tabs, Outline Tabs, Segmented Tabs, Folder Tabs, Dynamic Tabs, Filling Space (heading)

[![Light · Tabs, Underline Tabs, Pill Tabs, Outline Tabs, Segmented Tabs, Folder Tabs, Dynamic Tabs, Filling Space (heading)](../../../design/explorer-review/reference/light/75-tabs.jpg)](../../../design/explorer-review/reference/light/75-tabs.jpg)

### Light · Tabs (continued), Underline Tabs, Pill Tabs, Outline Tabs, Segmented Tabs, Folder Tabs, Dynamic Tabs, Filling Space

[![Light · Tabs (continued), Underline Tabs, Pill Tabs, Outline Tabs, Segmented Tabs, Folder Tabs, Dynamic Tabs, Filling Space](../../../design/explorer-review/reference/light/75-tabs-page2.jpg)](../../../design/explorer-review/reference/light/75-tabs-page2.jpg)

<!-- end Kit sections -->

## Verification

Use the [proposed plan](../plans/03-story.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)
