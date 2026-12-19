# Command gallery example

<!-- kit-reference-start -->
## Kit reference for Command

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/command_story.rs`.

Page title — **Command**

Page description — “A searchable list of commands and quick actions.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Inline | A palette rendered in place, with groups, icons and shortcuts. |
| Dialog | A dialog palette with its search field focused, a live match count and key hints. |
| Quick actions | A no-search palette focused on arrow-key navigation. |
| Scrollable | More commands than fit, capped at 220px. |
| Variable-height rows | Each custom row keeps its own intrinsic height while the list remains virtualized. |
| Search panel | A palette used as a search panel whose custom filter checks symbols before company names — try "a", "hk" or "tesla". |
| Last confirmed | The value reported by the last on_confirm callback. |

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[Calendar](../../../design/kit-icons/calendar.svg) · [Search](../../../design/kit-icons/search.svg) · [Frame](../../../design/kit-icons/frame.svg) · [User](../../../design/kit-icons/user.svg) · [CircleUser](../../../design/kit-icons/circle-user.svg) · [Settings](../../../design/kit-icons/settings.svg) · [LayoutDashboard](../../../design/kit-icons/layout-dashboard.svg) · [Inbox](../../../design/kit-icons/inbox.svg) · [File](../../../design/kit-icons/file.svg) · [Folder](../../../design/kit-icons/folder.svg) · [Plus](../../../design/kit-icons/plus.svg) · [Copy](../../../design/kit-icons/copy.svg) · [Delete](../../../design/kit-icons/delete.svg) · [Bell](../../../design/kit-icons/bell.svg) · [Info](../../../design/kit-icons/info.svg) · [Palette](../../../design/kit-icons/palette.svg) · [SquareTerminal](../../../design/kit-icons/square-terminal.svg) · [Globe](../../../design/kit-icons/globe.svg)

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/calendar.svg" width="24" height="24" alt="Calendar"> | Calendar | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/search.svg" width="24" height="24" alt="Search"> | Search | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/frame.svg" width="24" height="24" alt="Frame"> | Frame | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/user.svg" width="24" height="24" alt="User"> | User | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/circle-user.svg" width="24" height="24" alt="CircleUser"> | CircleUser | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/settings.svg" width="24" height="24" alt="Settings"> | Settings | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/layout-dashboard.svg" width="24" height="24" alt="LayoutDashboard"> | LayoutDashboard | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/inbox.svg" width="24" height="24" alt="Inbox"> | Inbox | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/file.svg" width="24" height="24" alt="File"> | File | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/folder.svg" width="24" height="24" alt="Folder"> | Folder | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/plus.svg" width="24" height="24" alt="Plus"> | Plus | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/copy.svg" width="24" height="24" alt="Copy"> | Copy | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/delete.svg" width="24" height="24" alt="Delete"> | Delete | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/bell.svg" width="24" height="24" alt="Bell"> | Bell | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/info.svg" width="24" height="24" alt="Info"> | Info | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/palette.svg" width="24" height="24" alt="Palette"> | Palette | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/square-terminal.svg" width="24" height="24" alt="SquareTerminal"> | SquareTerminal | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/globe.svg" width="24" height="24" alt="Globe"> | Globe | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/check.svg" width="24" height="24" alt="Check"> | Check | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/19-command.jpg](../../../design/explorer-review/reference/light/19-command.jpg) | 1141 × 1399 | 203, 560, 660, 725, 825, 973, 1073, 1361 |
| [light/19-command-page2.jpg](../../../design/explorer-review/reference/light/19-command-page2.jpg) | 1141 × 1399 | 154, 219, 319, 467, 567, 855, 955, 1164, 1264, 1329 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 19-command](../../../design/explorer-review/reference/light/19-command.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Command | 272 | 61 | 111 | 18 |
| A searchable list of commands and quick actions. | 268 | 96 | 360 | 24 |
| Inline | 272 | 156 | 37 | 12 |
| Suggestions | 522 | 269 | 68 | 11 |
| Settings | 522 | 414 | 45 | 11 |
| Dialog | 272 | 613 | 44 | 15 |
| A dialog palette with its search field focused, a live match count and key hints. | 271 | 636 | 438 | 11 |
| Open Menu | 661 | 688 | 73 | 13 |
| Quick actions | 272 | 778 | 97 | 13 |
| Scrollable | 272 | 1026 | 70 | 12 |
| More commands than fit, capped at 220px. | 272 | 1049 | 238 | 11 |
| Navigation | 522 | 1139 | 58 | 11 |
| Actions | 521 | 1319 | 42 | 9 |

[Light · 19-command-page2](../../../design/explorer-review/reference/light/19-command-page2.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Command | 272 | 61 | 111 | 18 |
| A searchable list of commands and quick actions. | 272 | 99 | 356 | 16 |
| Open Menu | 661 | 182 | 73 | 13 |
| Quick actions | 272 | 271 | 97 | 14 |
| Scrollable | 272 | 520 | 70 | 12 |
| More commands than fit, capped at 220px. | 272 | 543 | 238 | 11 |
| Navigation | 522 | 633 | 58 | 11 |
| Actions | 521 | 813 | 42 | 9 |
| Variable-height rows | 271 | 907 | 149 | 16 |
| Compact custom row | 522 | 1027 | 137 | 13 |
| Expanded custom row | 522 | 1081 | 142 | 14 |
| Its extra detail gives this row a different height. | 522 | 1107 | 260 | 11 |
| Search panel | 272 | 1217 | 92 | 15 |
| Search Stocks | 652 | 1291 | 91 | 11 |

</details>

### Keyboard commands by focus context

A command applies while its control has focus and the action is available.
Kit can assign different actions to the same key in different contexts.
Read each source location from the Kit `crates` directory.

| Key combination | Kit action | Desktop | Source location |
| --- | --- | --- | --- |
| `backspace` | Delete Item | Shared | `story/src/stories/command_story.rs#L323` |
| `escape` | Cancel | Shared | `component/src/command/state.rs#L70` |
| `enter` | Confirm | Shared | `component/src/command/state.rs#L71` |
| `up` | Select Up | Shared | `component/src/command/state.rs#L72` |
| `down` | Select Down | Shared | `component/src/command/state.rs#L73` |

### Clear a pending stock lookup

A nonempty stock query shows loading for a simulated 400 milliseconds. Match either the symbol or the company name without regard to case.
For 600519.sh expect Kweichow Moutai Co., Ltd. at 1482.00 with a negative change. For 000858.SZ expect Wuliangye Yibin Co., Ltd. at 142.77 with a positive change.

```gherkin
Rule: Clearing a stock query cancels its pending result
Scenario: Clear a pending stock lookup
  Given the stock search is loading results for Moutai
  When I clear the query before results arrive
  Then the popular entries return immediately
  And loading stops
  And the earlier search cannot replace the popular entries
```

### Open Command from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/19-command.jpg)

The desktop sidebar places **Command** at position 19, counting Introduction as the first page.
Searching for `command` leaves only **Command**. Keep the heading and status name equal to the selected row.

### Live Kit observation on Mac

The first field says “Type a command or search...”. Calendar starts selected. Search Emoji follows it. Calculator has no selection action. Profile and Billing follow.

### Match the stock symbol or company

The first five rows form Popular when the search field is empty.
Each result pairs the symbol above the company name on the left. Align price above signed change on the right.
These are the fixed Kit sample values.

| Symbol | Company | Price | Change |
| --- | --- | ---: | ---: |
| AAPL.US | Apple Inc. | 228.52 | +1.24% |
| NVDA.US | NVIDIA Corporation | 134.81 | -0.62% |
| TSLA.US | Tesla, Inc. | 251.44 | +3.18% |
| MSFT.US | Microsoft Corporation | 428.02 | +0.41% |
| AMZN.US | Amazon.com, Inc. | 186.33 | -1.07% |
| 700.HK | Tencent Holdings Ltd. | 412.60 | +0.87% |
| 9988.HK | Alibaba Group Holding Ltd. | 82.15 | -2.31% |
| 3690.HK | Meituan | 128.90 | +1.66% |
| 600519.SH | Kweichow Moutai Co., Ltd. | 1482.00 | -0.34% |
| 000858.SZ | Wuliangye Yibin Co., Ltd. | 142.77 | +0.19% |

```gherkin
Rule: The Hong Kong search returns all matching stock quotes
Scenario: Find all three Hong Kong quotes
  Given the stock search shows Popular
  When I enter ".hk"
  Then the results show 700.HK, 9988.HK and 3690.HK in order
  And each row shows its own company, price and signed percentage
  And the Popular heading disappears
```

For the command shortcuts, use Command on macOS and Control on other desktops.
P opens Profile, B opens Billing and S opens Settings.
H goes home, I opens Inbox, D opens Documents and F opens Folders.
N creates a file and C copies the item. Backspace invokes Delete Item without a modifier.
These shortcuts apply in the command context. Kit defines them in `crates/story/src/stories/command_story.rs` lines 277–323.

### Symbols by state

Keep [Search](../../../design/kit-icons/search.svg) before the query. A checked command has [Check](../../../design/kit-icons/check.svg) at the far end of its row.

Kit source under `crates/component/src` — `command/state.rs`.

### Text by example and state

| Example or state | Exact Kit text |
| --- | --- |
| Scrollable, command | Notifications |
| Scrollable, command | Help & Support |
| Scrollable, group | Tools |
| Variable-height rows, short | Compact custom row |
| Variable-height rows, tall | Expanded custom row |
| Stock search, empty field | Search stocks... |
| Dialog | Commands |

The taller custom row adds “Its extra detail gives this row a different height.” below its heading.
Use smaller muted text for that line. The short row has no second line.


### Search panel examples in the Mac gallery

In the 953 × 1038 window the dialog spans approximately x 253–700 and y 105–425.
The gallery dims behind it. The search row has a magnifying glass and no close button.
The dialog keeps its 320-pixel height while results change.
The following queries use the stock field inside Search Stocks. They do not change the sidebar.

| Query | Results in order |
| --- | --- |
| Empty | Popular contains AAPL.US, NVDA.US, TSLA.US, MSFT.US and AMZN.US. |
| a | AAPL.US, NVDA.US, TSLA.US, MSFT.US, AMZN.US, 9988.HK, 3690.HK, 600519.SH and 000858.SZ |
| hk | 700.HK, 9988.HK and 3690.HK |
| tesla | TSLA.US |

For “a”, scroll down to see Kweichow Moutai and Wuliangye Yibin.
The result order follows the original list even when a company name supplies the match.
For “tesla”, the selected row spans x 258–695 and y 142–197.
The symbol and price occupy the first line. The muted company name and green change occupy the second.
The rest of the panel stays empty.

```gherkin
Rule: A company name can identify one stock to confirm
Scenario: Find a stock by company name
  Given I open Search Stocks with the Popular group
  When I enter "tesla"
  Then one selected row shows TSLA.US on the left and 251.44 on the right
  And the second line shows Tesla, Inc. on the left and +3.18% on the right

Scenario: Confirm the sole result
  Given the selected result is Tesla, Inc.
  When I press Enter
  Then the panel closes
  And the last command identifies TSLA.US
```

### Kit window at 1600 × 1200

![Calendar confirms section 0, row 0 below Search panel.](../../../design/explorer-review/reference/states/kit-command.png)

<!-- kit-reference-end -->

## Context

The Kit gallery registers [CommandStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L85) as the dedicated panel.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

## Scenarios

```gherkin
Feature: Command gallery example

  Rule: The gallery shows section 0, row 0 under Last confirmed

    Scenario: Confirm Calendar
      Given the inline command example shows Calendar as a result
      When I confirm Calendar
      Then the gallery shows section 0, row 0 under Last confirmed
```

## Verbs (actions)

I confirm Calendar.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I confirm Calendar, the gallery shows section 0, row 0 under Last confirmed.

## Invariants

The reported result comes from the confirmed command.

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Inline and Dialog | Search leads the filter. Calendar, Search and Frame mark Calendar, Search Emoji and Calculator. User, CircleUser and Settings mark Profile, Billing and Settings. |
| Scrollable | LayoutDashboard, Inbox, File and Folder precede Home, Inbox, Documents and Folders. Plus, Copy and Delete mark actions. Account uses User, Bell and Info. Preserve Palette, SquareTerminal and Globe. |
| Quick actions and Search panel | Plus, Copy and Delete identify New File, Duplicate and Move to Trash. The large Search symbol appears above No stock found. |

### Light · Inline, Dialog, Quick actions, Scrollable

[![Light · Inline, Dialog, Quick actions, Scrollable](../../../design/explorer-review/reference/light/19-command.jpg)](../../../design/explorer-review/reference/light/19-command.jpg)

### Light · Dialog trigger, Quick actions, Scrollable, Variable-height rows, Search panel

[![Light · Dialog trigger, Quick actions, Scrollable, Variable-height rows, Search panel](../../../design/explorer-review/reference/light/19-command-page2.jpg)](../../../design/explorer-review/reference/light/19-command-page2.jpg)

<!-- end Kit sections -->

## Verification

Exercise the example in Local and signed Server modes on the simulated desktop.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).

## Gallery acceptance checks

- **Inline.** Confirm Calendar reports `section 0, row 0` and Calculator cannot be confirmed. [command_story.rs:614](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/command_story.rs#L614-L625)
- **Dialog.** Open the palette and confirm the selected item is reported in Last confirmed. [command_story.rs:628](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/command_story.rs#L628-L709)
- **Quick actions.** Confirm New File and check for `section 0, row 0`. [command_story.rs:712](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/command_story.rs#L712-L724)
- **Scrollable.** Move through results beyond the viewport and confirm the focused row scrolls into view. [command_story.rs:727](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/command_story.rs#L727-L739)
- **Variable-height rows.** Move focus between rows of different heights and confirm each complete row stays reachable. [command_story.rs:742](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/command_story.rs#L742-L755)
- **Search panel.** Filter the search panel and check that only matching stocks remain. [command_story.rs:758](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/command_story.rs#L758-L770)
- **Last confirmed.** Confirm Calendar and check that the result displays `section 0, row 0`. [command_story.rs:774](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/command_story.rs#L774-L776)

[Section measurements and visual checks](../checks/04-acceptance/visuals.md)

## Search by symbol and company

Search for 600519.SH and 000858.SZ separately. Repeat with each full company name.
Each query returns exactly one matching quote. The shared suffix “co., ltd.” returns both in source order.
See the [quote examples](../checks/04-acceptance/gallery.feature) and [stock table](../checks/04-acceptance/visuals.md#6-search-panel).
