# Dropdown Button gallery example

<!-- kit-reference-start -->
## Kit reference for DropdownButton

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/dropdown_button_story.rs`.

Page title — **DropdownButton**

Page description — “A button with an attached dropdown menu for additional options.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Basic split | — |
| Inner button options | — |
| Inherited styling | — |

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/26-dropdownbutton.jpg](../../../design/explorer-review/reference/light/26-dropdownbutton.jpg) | 1141 × 1399 | 279, 344, 425, 490, 571, 628 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 26-dropdownbutton](../../../design/explorer-review/reference/light/26-dropdownbutton.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| DropdownButton | 272 | 61 | 184 | 22 |
| A button with an attached dropdown menu for additional options. | 272 | 100 | 468 | 15 |
| Basic split | 272 | 251 | 72 | 15 |
| Inner button options | 272 | 397 | 145 | 15 |
| Inherited styling | 272 | 543 | 114 | 15 |

</details>

### Keyboard commands by focus context

A command applies while its control has focus and the action is available.
Kit can assign different actions to the same key in different contexts.
Read each source location from the Kit `crates` directory.

| Key combination | Kit action | Desktop | Source location |
| --- | --- | --- | --- |
| `enter` | Confirm | Shared | `component/src/menu/popup_menu.rs#L36` |
| `escape` | Cancel | Shared | `component/src/menu/popup_menu.rs#L37` |
| `up` | Select Up | Shared | `component/src/menu/popup_menu.rs#L38` |
| `down` | Select Down | Shared | `component/src/menu/popup_menu.rs#L39` |
| `left` | Select Left | Shared | `component/src/menu/popup_menu.rs#L40` |
| `right` | Select Right | Shared | `component/src/menu/popup_menu.rs#L41` |

### Choose an alternate export

The first status reads “Nothing yet”. Export by itself reports “Exported current view”. The menu offers “Export all rows (.csv)” then “Download report (.pdf)”.

```gherkin
Rule: The export menu offers alternatives to the primary action
Scenario: Choose an alternate export
  Given I open the arrow beside Export
  When I choose "Download report (.pdf)"
  Then Last action reads "Exported as PDF"
  And the main Export label remains unchanged
```

### Open DropdownButton from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/26-dropdownbutton.jpg)

The desktop sidebar places **DropdownButton** at position 26, counting Introduction as the first page.
The filter `button` returns Button, DropdownButton in that order. Initially it opens Button.

```gherkin
Rule: The exact DropdownButton title opens the split action examples
Scenario: Choose DropdownButton among matching titles
  Given the sidebar search contains "button"
  When I choose the row named "DropdownButton"
  Then the highlighted row, heading and status name all read "DropdownButton"
  And the sidebar search still contains "button"
  And the body shows the DropdownButton example
```

### Live Kit observation on Mac

Each of Export, Save and Open latest has its own More options button. Save has the help text “Save the current document”.

### Text by example and state

| Example or state | Exact Kit text |
| --- | --- |
| Toolbar menu | Options |
| Result prefix | Last action: |

The result starts at “Last action: Nothing yet”. Options lists Disabled, Loading, Selected, Compact and Shadow in that order.
The three main actions report “Exported current view”, “Saved document” and “Opened latest file”.
The menu choices report their own results. Opening Options alone preserves the current result.


### Results from the split menus

The export formats are comma-separated values (CSV) and Portable Document Format (PDF).
Each choice replaces the text after “Last action:”. Opening a menu by itself keeps the previous result.

| Main control | Menu choice | New result |
| --- | --- | --- |
| Export | Export all rows (.csv) | Exported as CSV |
| Export | Download report (.pdf) | Exported as PDF |
| Save | Save as new file… | Saved as a new file |
| Save | Save as template… | Saved as a template |
| Open latest | Quarterly Report.gpui | Opened Quarterly Report.gpui |
| Open latest | Watchlist Layout.gpui | Opened Watchlist Layout.gpui |

Pointing at Save shows “Save the current document”. The main Save action reports “Saved document”.

<!-- kit-reference-end -->

## Context

The Kit gallery registers [DropdownButtonStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L92) as the dedicated panel.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

## Scenarios

```gherkin
Feature: Dropdown Button gallery example

  Rule: The alternatives close and the last action display stays unchanged

    Scenario: Dismiss the Export alternatives
      Given the Export alternatives are open
      When I press Escape
      Then the alternatives close and the last action display stays unchanged
```

## Verbs (actions)

I press Escape.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I press Escape, the alternatives close and the last action display stays unchanged.

## Invariants

Dismissal preserves the last action.

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Split triggers | The separate trailing trigger contains only Caret (ChevronDown). It inherits the button foreground at reduced opacity. It opens the menu independently of the main action. |

### Light · Last action, Basic split, Inner button options, Inherited styling

[![Light · Last action, Basic split, Inner button options, Inherited styling](../../../design/explorer-review/reference/light/26-dropdownbutton.jpg)](../../../design/explorer-review/reference/light/26-dropdownbutton.jpg)

<!-- end Kit sections -->

## Verification

Exercise the example in Local and signed Server modes.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).

## Gallery acceptance checks

- **Basic split.** Confirm Export reports Exported current view. Check “Export all rows (.csv)” before “Download report (.pdf)”. [dropdown_button_story.rs:137](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dropdown_button_story.rs#L137-L161)
- **Inner button options.** Check “Save as new file…” before “Save as template…” while Save loads. [dropdown_button_story.rs:164](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dropdown_button_story.rs#L164-L189)
- **Inherited styling.** Confirm the trigger inherits Small and ghost from Open latest. [dropdown_button_story.rs:192](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dropdown_button_story.rs#L192-L220)

## Full comparison

Use the [measured layout and state checks](../checks/04-acceptance/visuals.md).
Run all 26 [gallery scenarios](../checks/04-acceptance/gallery.feature) with fresh Local and signed Server fixtures.
Verify the title, description, toolbar and Last action before the three examples.
Reject the old Search submenu, More commands and Reset example.
