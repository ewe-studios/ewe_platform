# Command gallery example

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
