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
| Search panel | A palette used as a search panel whose custom filter checks symbols                          before company names — try \ |
| Last confirmed | The value reported by the last on_confirm callback. |

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[Calendar](../../../design/kit-icons/calendar.svg) · [Search](../../../design/kit-icons/search.svg) · [Frame](../../../design/kit-icons/frame.svg) · [User](../../../design/kit-icons/user.svg) · [CircleUser](../../../design/kit-icons/circle-user.svg) · [Settings](../../../design/kit-icons/settings.svg) · [LayoutDashboard](../../../design/kit-icons/layout-dashboard.svg) · [Inbox](../../../design/kit-icons/inbox.svg) · [File](../../../design/kit-icons/file.svg) · [Folder](../../../design/kit-icons/folder.svg) · [Plus](../../../design/kit-icons/plus.svg) · [Copy](../../../design/kit-icons/copy.svg) · [Delete](../../../design/kit-icons/delete.svg) · [Bell](../../../design/kit-icons/bell.svg) · [Info](../../../design/kit-icons/info.svg) · [Palette](../../../design/kit-icons/palette.svg) · [SquareTerminal](../../../design/kit-icons/square-terminal.svg) · [Globe](../../../design/kit-icons/globe.svg)

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/19-command.jpg](../../../design/explorer-review/reference/light/19-command.jpg) | 1141 × 1399 | 203, 560, 660, 725, 825, 973, 1073, 1361 |
| [light/19-command-page2.jpg](../../../design/explorer-review/reference/light/19-command-page2.jpg) | 1141 × 1399 | 154, 219, 319, 467, 567, 855, 955, 1164, 1264, 1329 |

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
