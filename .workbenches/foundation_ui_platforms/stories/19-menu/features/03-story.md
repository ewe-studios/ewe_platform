# Menu gallery example

## Context

The Kit gallery registers [MenuStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L109) as the dedicated panel.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

<!-- kit-reference-start -->
## Kit reference for Menu

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/menu_story.rs`.

Page title — **Menu**

Page description — “Popup menu and context menu”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Popup Menu | Supports actions, links, checks, icons, destructive items, custom rows, and nested menus. |
| Context Menu | Different regions can provide their own right-click actions. |
| Scrollable | Long menus constrain their height while short menus stay compact. |

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[Search](../../../design/kit-icons/search.svg) · [Info](../../../design/kit-icons/info.svg) · [Github](../../../design/kit-icons/github.svg) · [Copy](../../../design/kit-icons/copy.svg) · [Close](../../../design/kit-icons/close.svg) · [Delete](../../../design/kit-icons/delete.svg)

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/search.svg" width="24" height="24" alt="Search"> | Search | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/info.svg" width="24" height="24" alt="Info"> | Info | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/github.svg" width="24" height="24" alt="Github"> | Github | 24 × 24 | See drawing |
| <img src="../../../design/kit-icons/copy.svg" width="24" height="24" alt="Copy"> | Copy | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/close.svg" width="24" height="24" alt="Close"> | Close | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/delete.svg" width="24" height="24" alt="Delete"> | Delete | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/check.svg" width="24" height="24" alt="Check"> | Check | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/external-link.svg" width="24" height="24" alt="ExternalLink"> | ExternalLink | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/chevron-right.svg" width="24" height="24" alt="ChevronRight"> | ChevronRight | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/chevron-left.svg" width="24" height="24" alt="ChevronLeft"> | ChevronLeft | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/43-menu.jpg](../../../design/explorer-review/reference/light/43-menu.jpg) | 1141 × 1399 | 203, 268, 368, 678, 778, 843 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 43-menu](../../../design/explorer-review/reference/light/43-menu.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Menu | 272 | 62 | 59 | 17 |
| Popup menu and context menu | 272 | 100 | 224 | 15 |
| Popup Menu | 272 | 156 | 90 | 15 |
| Supports actions, links, checks, icons, destructive items, custom rows, and nested menus. | 272 | 179 | 505 | 11 |
| Edit | 596 | 230 | 24 | 11 |
| Destructive Actions | 659 | 230 | 125 | 11 |
| Context Menu | 272 | 321 | 100 | 12 |
| Different regions can provide their own right-click actions. | 272 | 344 | 324 | 11 |
| Right click to open ContextMenu | 581 | 409 | 234 | 16 |
| You can right click anywhere in this area to open the context menu. | 483 | 435 | 426 | 14 |
| Here is another area with context menu. | 554 | 519 | 286 | 13 |
| ContextMenu area 1 | 626 | 616 | 142 | 12 |
| Scrollable | 272 | 731 | 70 | 12 |
| Long menus constrain their height while short menus stay compact. | 272 | 754 | 378 | 11 |
| Scrollable Menu (100 items) | 506 | 805 | 178 | 14 |
| Scrollable Menu (5 items) | 725 | 805 | 163 | 14 |

</details>

### Keyboard commands by focus context

A command applies while its control has focus and the action is available.
Kit can assign different actions to the same key in different contexts.
Read each source location from the Kit `crates` directory.

| Key combination | Kit action | Desktop | Source location |
| --- | --- | --- | --- |
| `cmd-c` | Copy | macOS | `story/src/stories/menu_story.rs#L23` |
| `ctrl-c` | Copy | Other desktops | `story/src/stories/menu_story.rs#L25` |
| `cmd-v` | Paste | macOS | `story/src/stories/menu_story.rs#L27` |
| `ctrl-v` | Paste | Other desktops | `story/src/stories/menu_story.rs#L29` |
| `cmd-x` | Cut | macOS | `story/src/stories/menu_story.rs#L31` |
| `ctrl-x` | Cut | Other desktops | `story/src/stories/menu_story.rs#L33` |
| `cmd-shift-f` | Search All | macOS | `story/src/stories/menu_story.rs#L35` |
| `ctrl-shift-f` | Search All | Other desktops | `story/src/stories/menu_story.rs#L37` |
| `ctrl-shift-alt-t` | Toggle Check | Shared | `story/src/stories/menu_story.rs#L38` |
| `escape` | Cancel | Shared | `component/src/menu/app_menu_bar.rs#L21` |
| `left` | Select Left | Shared | `component/src/menu/app_menu_bar.rs#L22` |
| `right` | Select Right | Shared | `component/src/menu/app_menu_bar.rs#L23` |
| `shift-f10` | Show Context Menu | Shared | `component/src/menu/context_menu.rs#L28` |
| `enter` | Confirm | Shared | `component/src/menu/popup_menu.rs#L36` |
| `escape` | Cancel | Shared | `component/src/menu/popup_menu.rs#L37` |
| `up` | Select Up | Shared | `component/src/menu/popup_menu.rs#L38` |
| `down` | Select Down | Shared | `component/src/menu/popup_menu.rs#L39` |
| `left` | Select Left | Shared | `component/src/menu/popup_menu.rs#L40` |
| `right` | Select Right | Shared | `component/src/menu/popup_menu.rs#L41` |

### Dispatch a menu command by keyboard

Use Command on macOS and Control elsewhere for C, X, V and Shift+F. These invoke Copy, Cut, Paste and Search All.
Control+Shift+Alt+T toggles the check. The story reports each action.

[See the scenarios for The keyboard shortcut runs Search All](#scenario-reference-1).

### Open Menu from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/43-menu.jpg)

The desktop sidebar places **Menu** at position 43, counting Introduction as the first page.
The filter `menu` returns Menu, NativeMenu in that order. Initially it opens Menu.

[See the scenarios for The exact Menu title opens the menu gallery](#scenario-reference-2).

### Symbols by state

Checked rows use [Check](../../../design/kit-icons/check.svg). External destinations can show [ExternalLink](../../../design/kit-icons/external-link.svg).
Use [ChevronRight](../../../design/kit-icons/chevron-right.svg) for submenus in left-to-right layouts and [ChevronLeft](../../../design/kit-icons/chevron-left.svg) in right-to-left layouts.

Kit source under `crates/component/src` — `menu/popup_menu.rs`.

### Open menu contents and results

The image shows the closed controls. Kit `menu_story.rs` defines the menu contents. The Mac observations below cover three open states.
In each sequence, a slash separates groups with a divider. A comma separates adjacent entries.

#### Edit

The minimum width is 250 pixels. Read down the menu in this order.

1. About / Handle Click / Copy, Cut, Paste / Check Side None
2. Search, Search (medium icon)
3. Three custom rows / Disabled Item / Links / Other Links

Start a new group at each numbered line. Both Search rows use the magnifier. The second sets the medium size.
The first custom row stacks “Custom Element” over “This is sub-title”.
The next row pairs “Custom Element” with smaller muted “checked” on one line.
The last row shows the Info icon, “Custom” and smaller muted “element”.

| Entry | Result |
| --- | --- |
| Handle Click | `You have clicked Handle Click` |
| Copy, Cut, Paste | `You have clicked copy`, `You have clicked cut`, `You have clicked paste`, respectively |
| Either Search | `You have clicked search all` |
| First custom row | `You have clicked on custom element` |
| Check Side or second custom row | Advance the shared check position once. |
| Last custom row | `You have clicked info: 0` |
| Disabled Item | Keep the previous result. |

About and Links → GPUI Component open `https://github.com/longbridge/gpui-kit`. GPUI Component has the Github icon.
After a divider, Links lists GPUI Kit and Zed. Their destinations are `https://gpui-kit.com` and `https://zed.dev`.
Other Links lists Crates, Rust Docs / Nested. Crates opens `https://crates.io`. Rust Docs opens `https://docs.rs`.
Nested contains Docs.rs / Deeper. Docs.rs opens the same documentation site. Deeper contains only GPUI Kit.

#### Destructive Actions

The minimum width is 220 pixels. Show Copy, Search, Rename / Close, Delete, Delete Permanently.
Copy and Search retain their icons and results. Rename has no icon.
Use the danger color for the last three items. Close uses Close. Both delete rows use Delete.
Rename, Close and Delete show `You have clicked` followed by one space and the exact item name.
Delete Permanently stays disabled.

#### Context Menu

Right-click the first region. Show About / Cut, Copy, Paste / This is a label, Check Side None / Settings / Search All.
The label has no action. Search All gives the same result as Search.
Right-click either lower region. Each offers only About / Item 1.

| Branch | Contents in order |
| --- | --- |
| Settings | Info 0 / Item 1, Item 2 / More |
| More | More Item 1, More Item 2 / Even More |
| Even More | Deep Item 1, Deep Item 2 / Deepest |
| Deepest | Leaf 1, Leaf 2 |

A numbered choice shows `You have clicked info: N`. Replace N with its final digit.

#### Scrollable

Both menus use the upper right anchor, a 100 pixel minimum width and a 300 pixel height limit.
Both display `Total 100 items`. Keep this caption even in the five-item example.
The short menu has Item 0 through Item 4. Keep it compact.
The long menu has positions 0 through 99. Put a divider before each multiple of five, including zero.
Replace positions 9, 19, 29, 39, 49, 59, 69, 79, 89 and 99 with More followed by the number.
Each branch contains `Item N copy` then `Item N duplicate`. Both report the same number as the parent.
All other rows read `Item N`. Each reports its own number.

[See the scenarios for Menu checks change position without detaching nested menus](#scenario-reference-3).


### Live Kit observation on Mac

The Mac window measures 1141 by 1399 pixels. The following edges include the visible border. Allow one pixel for the shadow.

| Action | Visible result |
| --- | --- |
| Open the five-item menu | The menu spans x=778–901 and y=830–1002. The right edge aligns with the button. |
| Read the short menu | The muted heading says “Total 100 items”. Item 0 through Item 4 start at x=791. Their centers run from y=873 to 985 at 28-pixel intervals. |
| Press Escape and open Edit | The menu spans x=583–834 and y=255–706. The label column starts at x=612. |
| Compare the magnifiers | The smaller magnifier sits at y=453. The larger one sits at y=478 and shifts the second label right. |
| Choose Check Side None | The Edit button moves from x=584 to x=436. Destructive Actions moves from x=647 to x=499. The result starts at x=664. |
| Right-click at (505,430) in the first region | The menu spans x=504–749 and y=429–690. A left check appears beside Check Side Some(Left). |

The result reads “You have used check at side: Some(Left)”. Keep the two buttons and this result centered as one row.
Edit shows an external link symbol after About. Align shortcuts, then the Links and Other Links chevrons, near the right edge.
The context menu shows Cut before Copy. Edit shows Copy before Cut.

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: Menu in the component gallery

  Rule: Popup Menu, Context Menu and Scrollable appear in order

    Scenario: Open Menu
      Given I have the component gallery open
      When I open Menu
      Then Popup Menu, Context Menu and Scrollable appear in order
      And the report starts with empty text
      And Edit and Destructive Actions are separate triggers above three right-click regions

  Rule: Handle Click, Copy, Cut and Paste have no leading icons

    Scenario: Open Edit
      Given Edit is closed
      When I open Edit
      Then Handle Click, Copy, Cut and Paste have no leading icons
      And Edit offers Links, Other Links, two Search rows and three custom rows
      And the second Search icon is larger and Info precedes Custom element
      And Disabled Item is unavailable and Destructive Actions stays outside Edit

  Rule: The menu closes and feedback reads You have clicked copy

    Scenario: Choose Copy
      Given Edit is open
      When I choose Copy
      Then the menu closes and feedback reads You have clicked copy

  Rule: Feedback reads You have clicked cut

    Scenario: Choose Cut
      Given Edit is open
      When I choose Cut
      Then feedback reads You have clicked cut

  Rule: Feedback reads You have clicked paste

    Scenario: Choose Paste
      Given Edit is open
      When I choose Paste
      Then feedback reads You have clicked paste

  Rule: Feedback reads You have clicked Handle Click

    Scenario: Choose Handle Click
      Given Edit is open
      When I choose Handle Click
      Then feedback reads You have clicked Handle Click

  Rule: Feedback reads You have clicked on custom element

    Scenario: Activate Custom Element above This is sub-title
      Given Edit is open
      When I activate Custom Element above This is sub-title
      Then feedback reads You have clicked on custom element

  Rule: The action does not run and the previous report stays unchanged

    Scenario: Choose Disabled Item
      Given I have chosen Rename and opened Edit
      When I choose Disabled Item
      Then the action does not run and the previous report stays unchanged

  Rule: GPUI Component, GPUI Kit and Zed identify different destinations

    Scenario: Read the destinations
      Given Links is open
      When I read the destinations
      Then GPUI Component, GPUI Kit and Zed identify different destinations
      And Other Links offers Crates and Rust Docs with deeper nested choices

  Rule: Rename and Close precede Delete and Delete Permanently

    Scenario: Inspect the action order
      Given the destructive group is open
      When I inspect the action order
      Then Rename and Close precede Delete and Delete Permanently
      And Close and Delete use the danger color below a separator and Delete Permanently appears muted
      And Copy, Search, Close and both Delete rows have matching icons

  Rule: About, Cut, Copy, Paste, This is a label and Check Side None appear in order

    Scenario: Right-click the first region
      Given “Right click to open ContextMenu” is visible with no menu open
      When I right-click the first region
      Then About, Cut, Copy, Paste, This is a label and Check Side None appear in order
      And Settings precedes Search All at the root

  Rule: Settings shows Info 0, a separator, Item 1, Item 2, a separator and More

    Scenario: Open Settings
      Given the first region’s context menu shows Settings above Search All
      When I open Settings
      Then Settings shows Info 0, a separator, Item 1, Item 2, a separator and More
      And Search All stays at the root

  Rule: More shows More Item 1, More Item 2, a separator and Even More in order

    Scenario: Open More
      Given Settings is open in the first region’s context menu
      And More follows the separator below Item 2
      When I open More
      Then More shows More Item 1, More Item 2, a separator and Even More in order

  Rule: Even More shows Deep Item 1, Deep Item 2, a separator and Deepest in order

    Scenario: Open Even More
      Given More is open under Settings in the first region’s context menu
      And Even More follows the separator below More Item 2
      When I open Even More
      Then Even More shows Deep Item 1, Deep Item 2, a separator and Deepest in order
      And Deepest has a submenu arrow

  Rule: The final submenu shows only Leaf 1 above Leaf 2

    Scenario: Open Deepest
      Given Even More is open under Settings and More in the first region’s context menu
      And Deepest follows the separator below Deep Item 2
      When I open Deepest
      Then the final submenu shows only Leaf 1 above Leaf 2
      And both leaves fit beside Deepest without clipping

  Rule: The final submenu and root menu close

    Scenario: Choose Leaf 2
      Given Deepest is open under Even More in the first region’s context menu
      And Leaf 2 appears below Leaf 1
      When I choose Leaf 2
      Then the final submenu and root menu close
      And the report reads “You have clicked info: 2”

  Rule: About precedes a separator and Item 1 with an external link symbol beside About

    Scenario: Right-click the other region
      Given no menu is open
      When I right-click “Here is another area with context menu.”
      Then About precedes a separator and Item 1 with an external link symbol beside About

  Rule: The label reads “Total 100 items” and the menu height is at most 300 pixels

    Scenario: Open the 100-item menu
      Given Scrollable is visible
      When I open the 100-item menu
      Then the label reads “Total 100 items” and the menu height is at most 300 pixels
      And later items require scrolling inside the menu

  Rule: All five items fit together without the long menu height

    Scenario: Open the five-item menu
      Given the short trigger is visible
      When I open the five-item menu
      Then all five items fit together without the long menu height

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Page | Popup menu and context menu |
        | Popup Menu | Supports actions, links, checks, icons, destructive items, custom rows, and nested menus. |
        | Context Menu | Different regions can provide their own right-click actions. |
        | Scrollable | Long menus constrain their height while short menus stay compact. |

  Rule: About has the external link symbol and a separator precedes Item 1

    Scenario: Right-click the third region
      Given the lower two context regions are visible
      When I right-click the third region
      Then About has the external link symbol and a separator precedes Item 1

  Rule: About has no external link symbol

    Scenario: Inspect About in the first context menu
      Given the first context region is visible
      When I inspect About in the first context menu
      Then About has no external link symbol

  Rule: The next menu shows both checks at the left and reports “You have used check at side: Some(Left)”

    Scenario: Choose Check Side once
      Given the menu has no check position
      When I choose Check Side once
      Then the next menu shows both checks at the left and reports “You have used check at side: Some(Left)”

  Rule: The next menu shows both checks at the right and reports “You have used check at side: Some(Right)”

    Scenario: Choose Check Side a second time
      Given the check appears on the left
      When I choose Check Side a second time
      Then the next menu shows both checks at the right and reports “You have used check at side: Some(Right)”

  Rule: The next menu has neither check and reports “You have used check at side: None”

    Scenario: Choose Check Side a third time
      Given the check appears on the right
      When I choose Check Side a third time
      Then the next menu has neither check and reports “You have used check at side: None”

  Rule: The disabled row rejects activation and preserves the previous report

    Scenario: Try Delete Permanently
      Given I have chosen Rename and reopened Destructive Actions
      When I try Delete Permanently
      Then the disabled row rejects activation and preserves the previous report

  Rule: Every tenth row reads More 9, More 19 and so on through More 99

    Scenario: Scroll from Item 0 to More 99
      Given the long menu is open
      When I scroll from Item 0 to More 99
      Then every tenth row reads More 9, More 19 and so on through More 99
      And the other rows retain their item numbers
      And More 99 opens Item 99 copy and Item 99 duplicate
      And the full last row, arrow and submenu stay inside the window

  Rule: The label reads “Total 100 items”

    Scenario: Read all five rows
      Given the short menu is open
      When I read all five rows
      Then the label reads “Total 100 items”
      And only Item 0 through Item 4 appear in order without any More row

  Rule: The menu closes and the report reads You have clicked Rename

    Scenario: Choose Rename
      Given Destructive Actions is open
      When I choose Rename
      Then the menu closes and the report reads You have clicked Rename
```

<!-- gallery-cases-end -->

Run all [29 scenarios](#scenarios). This example shows the final case.


```gherkin
Feature: Menu gallery example

  Rule: The report reads “You have clicked Rename” and the menu closes

    Scenario: Choose Rename
      Given Destructive Actions is open
      When I choose Rename
      Then the report reads “You have clicked Rename” and the menu closes
```

<a id="scenario-reference-1"></a>

### Kit reference – The keyboard shortcut runs Search All

```gherkin
Rule: The keyboard shortcut runs Search All
Scenario: Dispatch a menu command by keyboard
  Given the Menu example has focus on macOS
  When I press Command+Shift+F
  Then the feedback reads "You have clicked search all"
```

<a id="scenario-reference-2"></a>

### Kit reference – The exact Menu title opens the menu gallery

```gherkin
Rule: The exact Menu title opens the menu gallery
Scenario: Choose Menu among matching titles
  Given the sidebar search contains "menu"
  When I choose the row named "Menu"
  Then the highlighted row, heading and status name all read "Menu"
  And the sidebar search still contains "menu"
  And the body shows the Menu example
```

<a id="scenario-reference-3"></a>

### Kit reference – Menu checks change position without detaching nested menus

```gherkin
Rule: Menu checks change position without detaching nested menus
Scenario: Keep the same check position across menus
  Given the Menu page starts with no check
  When I select Check Side None in Edit
  Then the result reads "You have used check at side: Some(Left)"
  And the first context menu shows "Check Side Some(Left)" with a left check

Scenario: Move the check to the other side
  Given the left check is active
  When I select the custom row labelled "Custom Element checked"
  Then the result reads "You have used check at side: Some(Right)"
  And the next Edit menu shows both checks on the right

Scenario: Clear both checks
  Given the right check is active
  When I press Control Shift Alt T in the Menu page
  Then the result reads "You have used check at side: None"
  And both checks disappear

Scenario: Keep the last submenu attached after scrolling
  Given I scroll the long menu to More 99
  When I choose Item 99 duplicate from More 99
  Then the result reads "You have clicked info: 99"
```

## Verbs (actions)

I open a menu, inspect rows, choose commands, follow links, change the check side and scroll.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I choose Rename, the report reads “You have clicked Rename” and the menu closes.

## Invariants

The report identifies the chosen row. Disabled choices preserve it.
Check Side cycles through None, Some(Left), Some(Right) and None.
Both scroll menus display “Total 100 items”. Only the long menu has submenus.

## Kit sections and images

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Popup Menu · Edit | Edit has a text trigger. About has a muted ExternalLink after its label. Copy, Cut and Paste have no explicit icons. |
| Edit · Check Side | Check starts absent. Reopen after each toggle to check the chosen side on Check Side and the checked custom row. |
| Edit · Search | Search has a small leading Search. Search (medium icon) has a larger Search. Info precedes Custom element. |
| Edit · Links and Other Links | Submenus show ChevronRight or ChevronLeft for the layout direction. Github precedes GPUI Component. Link rows end with muted ExternalLink. |
| Popup Menu · Destructive Actions | The second text trigger opens Copy with Copy, Search with Search and plain Rename. Close uses Close. Both Delete rows use Delete. Close and Delete use the danger color. Delete Permanently stays muted and disabled. |
| Context Menu | Right-click the first area for Check Side and the Settings submenu. Follow More, Even More and Deepest to Leaf 1 and Leaf 2. Both lower areas show ExternalLink after About. |
| Scrollable | The 100-item and five-item triggers use text. Scroll the long menu and check the submenu arrows on every tenth row. |

### Light · Popup Menu, Context Menu, Scrollable

[![Light · Popup Menu, Context Menu, Scrollable](../../../design/explorer-review/reference/light/43-menu.jpg)](../../../design/explorer-review/reference/light/43-menu.jpg)

<!-- end Kit sections -->

## Verification

Exercise the example in Local and signed Server modes on the simulated desktop.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).

## Gallery acceptance checks

- **Popup Menu.** Confirm Rename is actionable and Delete Permanently is disabled. [menu_story.rs:131](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L131-L292)
- **Context Menu.** Right-click the top region for Settings. Only the third region reads “ContextMenu area 1”. [menu_story.rs:295](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L295-L438)
- **Scrollable.** Move focus below the initial viewport and confirm the focused item becomes visible. [menu_story.rs:441](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/menu_story.rs#L441-L515)

[Measured layout and open menu checks](../checks/04-acceptance/visuals.md)
