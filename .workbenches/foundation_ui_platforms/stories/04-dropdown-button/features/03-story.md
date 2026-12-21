# Dropdown Button gallery example

## Context

The Kit gallery registers [DropdownButtonStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L92) as the dedicated panel.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

<!-- kit-reference-start -->
## Kit reference for DropdownButton

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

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

[See the scenarios for The export menu offers alternatives to the primary action](#scenario-reference-1).

### Open DropdownButton from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/26-dropdownbutton.jpg)

The desktop sidebar places **DropdownButton** at position 26, counting Introduction as the first page.
The filter `button` returns Button, DropdownButton in that order. Initially it opens Button.

[See the scenarios for The exact DropdownButton title opens the split action examples](#scenario-reference-2).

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

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: DropdownButton in the component gallery

  Background:
    Given I use a fresh English gallery in Local or signed Server mode

  Rule: Size reads Medium and Options follows it

    Scenario: Open DropdownButton
      Given I have the component gallery open
      When I open DropdownButton
      Then Size reads Medium and Options follows it
      And Last action reads Nothing yet
      And Basic split shows Export, Inner button options shows Save and Inherited styling shows Open latest

  Rule: Last action reads Exported current view and no menu opens

    Scenario: Choose the main Export button
      Given the Export menu is closed
      When I choose the main Export button
      Then Last action reads Exported current view and no menu opens

  Rule: Last action reads Exported as CSV and the menu closes

    Scenario: Choose Export all rows (.csv)
      Given the Export menu is open
      When I choose Export all rows (.csv)
      Then Last action reads Exported as CSV and the menu closes

  Rule: Last action reads Exported as PDF and all split menus are closed

    Scenario: Choose Download report (.pdf)
      Given the Export menu is open
      When I choose Download report (.pdf)
      Then Last action reads Exported as PDF and all split menus are closed

  Rule: Last action reads Saved document and all split menus are closed

    Scenario: Choose Save
      Given the Save menu is closed
      When I choose Save
      Then Last action reads Saved document and all split menus are closed

  Rule: Last action reads Saved as a new file and all split menus are closed

    Scenario: Choose Save as new file…
      Given the Save menu is open
      When I choose Save as new file…
      Then Last action reads Saved as a new file and all split menus are closed

  Rule: Last action reads Saved as a template and all split menus are closed

    Scenario: Choose Save as template…
      Given the Save menu is open
      When I choose Save as template…
      Then Last action reads Saved as a template and all split menus are closed

  Rule: Last action reads Opened latest file and all split menus are closed

    Scenario: Choose Open latest
      Given the recent menu is closed
      When I choose Open latest
      Then Last action reads Opened latest file and all split menus are closed

  Rule: Last action reads Opened Quarterly Report.gpui and all split menus are closed

    Scenario: Choose Quarterly Report.gpui
      Given the recent menu is open
      When I choose Quarterly Report.gpui
      Then Last action reads Opened Quarterly Report.gpui and all split menus are closed

  Rule: Last action reads Opened Watchlist Layout.gpui and all split menus are closed

    Scenario: Choose Watchlist Layout.gpui
      Given the recent menu is open
      When I choose Watchlist Layout.gpui
      Then Last action reads Opened Watchlist Layout.gpui and all split menus are closed

  Rule: No menu opens and the last action stays unchanged

    Scenario: Try the Export arrow
      Given Disabled is enabled
      When I try the Export arrow
      Then no menu opens and the last action stays unchanged

  Rule: Only the main Save action shows activity and its arrow remains available

    Scenario: Turn Loading on
      Given a file action is visible
      When I turn Loading on
      Then only the main Save action shows activity and its arrow remains available
      And Export and Open latest remain usable

  Rule: Disabled, Loading, Selected and Compact are clear in that order

    Scenario: Open Options
      Given the style controls are visible
      When I open Options
      Then Disabled, Loading, Selected and Compact are clear in that order
      And Shadow follows them and is checked in the default light theme

  Rule: Last action still reads Saved document and the three split buttons keep their labels

    Scenario: Turn off the theme shadow
      Given Shadow is checked and Last action reads Saved document
      When I choose Shadow in Options
      Then Last action still reads Saved document and the three split buttons keep their labels

  Rule: Shadow is clear and Last action reads Saved document

    Scenario: Inspect Shadow after turning it off
      Given I saved the document and turned off Shadow
      When I reopen Options
      Then Shadow is clear and Last action reads Saved document

  Rule: Shadow is checked and Last action reads Saved document

    Scenario: Inspect Shadow after restoring it
      Given I saved the document and turned Shadow off and back on
      When I reopen Options
      Then Shadow is checked and Last action reads Saved document
      And all three split faces and arrows keep their positions through both changes
      And the Export menu keeps its shadow and top right alignment through both changes

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Page | A button with an attached dropdown menu for additional options. |

  Rule: Basic split shows Export with the primary treatment

    Scenario: Read the three split buttons
      Given DropdownButton is open
      When I read the examples from top to bottom
      Then Basic split shows Export with the primary treatment
      And Inner button options shows Save with an outline
      And Inherited styling shows a small ghost button labeled Open latest
      And each frame centers a joined pair with one square ChevronDown trigger
      And the three heights are 32, 32 and 24 pixels in order

  Rule: Save as new file… and Save as template… appear in order

    Scenario: Open the Save arrow
      Given Loading is on
      When I open the Save arrow
      Then Save as new file… and Save as template… appear in order

  Rule: The tooltip reads Save the current document

    Scenario: Hover over Save
      Given the main Save action is ready
      When I hover over Save
      Then the tooltip reads Save the current document

  Rule: Export all rows (.csv) precedes Download report (.pdf) and the report stays unchanged

    Scenario: Open the Export arrow
      Given the initial report reads Nothing yet
      When I open the Export arrow
      Then Export all rows (.csv) precedes Download report (.pdf) and the report stays unchanged

  Rule: The menu closes and Last action stays unchanged

    Scenario: Press Escape in Open latest
      Given the recent files menu is open
      When I press Escape in Open latest
      Then the menu closes and Last action stays unchanged

  Rule: Export and Save grow wider and stay 32 pixels high

    Scenario: Choose Large from Size
      Given the three split buttons are visible
      When I choose Large from Size
      Then Export and Save grow wider and stay 32 pixels high
      And Open latest stays Small with a ghost treatment

  Rule: Export and Open latest gain selection styling and Save stays unselected

    Scenario: Enable Selected
      Given the three split buttons are visible
      When I enable Selected
      Then Export and Open latest gain selection styling and Save stays unselected

  Rule: Export and Save use less space and Open latest keeps its spacing

    Scenario: Enable Compact
      Given the three split buttons are visible
      When I enable Compact
      Then Export and Save use less space and Open latest keeps its spacing

  Rule: Both halves stay unavailable and no menu appears

    Scenario: Try to open the Save arrow
      Given Disabled is checked
      When I try to open the Save arrow
      Then both halves stay unavailable and no menu appears
      And neither half of Open latest changes the result or opens a menu
```

<!-- gallery-cases-end -->

```gherkin
Feature: Dropdown Button gallery example

  Rule: The alternatives close and the last action display stays unchanged

    Scenario: Dismiss the Export alternatives
      Given the Export alternatives are open
      When I press Escape
      Then the alternatives close and the last action display stays unchanged
```

<a id="scenario-reference-1"></a>

### Kit reference – The export menu offers alternatives to the primary action

```gherkin
Rule: The export menu offers alternatives to the primary action
Scenario: Choose an alternate export
  Given I open the arrow beside Export
  When I choose "Download report (.pdf)"
  Then Last action reads "Exported as PDF"
  And the main Export label remains unchanged
```

<a id="scenario-reference-2"></a>

### Kit reference – The exact DropdownButton title opens the split action examples

```gherkin
Rule: The exact DropdownButton title opens the split action examples
Scenario: Choose DropdownButton among matching titles
  Given the sidebar search contains "button"
  When I choose the row named "DropdownButton"
  Then the highlighted row, heading and status name all read "DropdownButton"
  And the sidebar search still contains "button"
  And the body shows the DropdownButton example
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

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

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
Run all 26 [gallery scenarios](#scenarios) with fresh Local and signed Server fixtures.
Verify the title, description, toolbar and Last action before the three examples.
Reject the old Search submenu, More commands and Reset example.
