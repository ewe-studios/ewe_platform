# Sheet — Gallery acceptance

## Context

Kit registers `SheetStory` for this component. Use Options, Placement, Scrollable Sheet and Focus back test as the visual reference. These scenarios describe proposed Foundation outcomes.

## Actions

I open Right Sheet... from Placement. I choose Cancel. Check that Right Sheet... regains focus.

## Scope

The gallery connects the example to user input. It leaves the application data under application control.

## Laws

- L1. I choose Cancel. Right Sheet... regains focus.
- L2. When I press the backdrop with overlay dismissal disabled, the sheet remains open.

## Invariants

- I1. The sheet keeps the same opener across direction changes.

<!-- kit-reference-start -->
## Kit reference for Sheet

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/sheet_story.rs`.

Page title — **Sheet**

Page description — “Sheet for open a popup in the edge of the window”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Placement | Open a sheet from any edge of the window. |
| Scrollable Sheet | — |
| Focus back test | — |

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[Check](../../../design/kit-icons/check.svg) · [Heart](../../../design/kit-icons/heart.svg) · [Inbox](../../../design/kit-icons/inbox.svg)

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/check.svg" width="24" height="24" alt="Check"> | Check | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/heart.svg" width="24" height="24" alt="Heart"> | Heart | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/inbox.svg" width="24" height="24" alt="Inbox"> | Inbox | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/close.svg" width="24" height="24" alt="Close"> | Close | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/64-sheet.jpg](../../../design/explorer-review/reference/light/64-sheet.jpg) | 1141 × 1399 | 251, 316, 397, 462, 543, 656 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 64-sheet](../../../design/explorer-review/reference/light/64-sheet.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Sheet | 272 | 61 | 62 | 18 |
| Sheet for open a popup in the edge of the window | 272 | 100 | 360 | 15 |
| Options | 1066 | 158 | 49 | 14 |
| Placement | 272 | 204 | 75 | 12 |
| Open a sheet from any edge of the window. | 272 | 227 | 241 | 11 |
| Top Sheet... | 585 | 278 | 76 | 14 |
| Right Sheet... | 702 | 278 | 85 | 14 |
| Scrollable Sheet | 272 | 369 | 116 | 12 |
| Scrollable Sheet... | 640 | 424 | 115 | 11 |
| Focus back test | 272 | 515 | 113 | 12 |
| For test focus back on dialog close. | 454 | 570 | 227 | 14 |
| Test Action | 661 | 618 | 71 | 11 |

</details>

### Keyboard commands by focus context

A command applies while its control has focus and the action is available.
Kit can assign different actions to the same key in different contexts.
Read each source location from the Kit `crates` directory.

| Key combination | Kit action | Desktop | Source location |
| --- | --- | --- | --- |
| `escape` | Cancel | Shared | `base/src/sheet.rs#L24` |

### Search inside the open sheet

The list waits between 50 and 100 milliseconds for each simulated lookup. Match any part of the item text without regard to case.

[See the scenarios for Sheet search stays within the open sheet](#scenario-reference-1).

### Open Sheet from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/64-sheet.jpg)

The desktop sidebar places **Sheet** at position 64, counting Introduction as the first page.
Searching for `sheet` leaves only **Sheet**. Keep the heading and status name equal to the selected row.

### Enter from the selected edge

The opening surface starts 100 pixels beyond its final position on the chosen edge. It moves inward over 150 milliseconds.
Top travels down, Bottom travels up, Left travels right and Right travels left. Keep the opposite side of the window visible for partial sheets.

Kit sources under `crates` — `component/src/sheet.rs`.

### Symbols by state

The optional dismiss button uses [Close](../../../design/kit-icons/close.svg). Keep its two diagonals distinct from a circled error symbol.

Kit source under `crates/component/src` — `sheet.rs`.

### Live Kit observation on Mac

Options precedes Left Sheet..., Top Sheet..., Right Sheet..., Bottom Sheet... and Scrollable Sheet... in that order.
The next field reads “For test focus back on dialog close.” Test Action follows the field.


### Text by example and state

| Example or state | Exact Kit text |
| --- | --- |
| Sheet heading | Sheet Title |
| Notification content | Test Notification |
| Confirmation body | Confirm dialog opened from sheet. |
| Scrollable Sheet, repeated line | This is a scrollable sheet. |
| Focus back test, selection prefix | You have selected: |


### Sheet actions and notifications

Test Notification shows “Hello this is message from Sheet.”
Open Confirm Dialog shows “Confirm dialog opened from sheet.”
Confirmation closes the dialog and shows “You have pressed ok.”
Cancellation closes the dialog and shows “You have pressed cancel.”
Each occurrence of “This is a scrollable sheet.” ends with a line break.


### Action after the sheet closes

In Focus back test, activate Test Action after dismissal.
The notification reads “You have clicked the TestAction.” This result identifies the action outside the sheet.

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: Sheet in the component gallery

  Rule: Options precedes Placement with Left Sheet..., Top Sheet..., Right Sheet... and Bottom Sheet... in order

    Scenario: Open Sheet
      Given I have the component gallery open
      When I open Sheet
      Then Options precedes Placement with Left Sheet..., Top Sheet..., Right Sheet... and Bottom Sheet... in order
      And Scrollable Sheet and Focus back test follow

  Rule: Sheet Title enters from the left and shows Your Name and Date of Birth

    Scenario: Choose Left Sheet
      Given the window has no sheet
      When I choose Left Sheet...
      Then Sheet Title enters from the left and shows Your Name and Date of Birth
      And the sheet is 400 pixels wide when the window has enough space

  Rule: The sheet attaches to the upper edge

    Scenario: Choose Top Sheet
      Given the window has no sheet
      When I choose Top Sheet...
      Then the sheet attaches to the upper edge
      And the sheet is 540 pixels high when the window has enough space

  Rule: The sheet attaches to the right edge

    Scenario: Choose Right Sheet
      Given the window has no sheet
      When I choose Right Sheet...
      Then the sheet attaches to the right edge
      And the sheet is 400 pixels wide when the window has enough space

  Rule: The sheet attaches to the bottom edge

    Scenario: Choose Bottom Sheet
      Given the window has no sheet
      When I choose Bottom Sheet...
      Then the sheet attaches to the bottom edge
      And the sheet is 540 pixels high when the window has enough space

  Rule: Only Sushi (Japan) remains among matching foods

    Scenario: Search for Sushi
      Given a sheet is open
      When I search for Sushi
      Then only Sushi (Japan) remains among matching foods
      And mixed case gives the same result

  Rule: A centred 50-pixel Inbox above No matches found replaces all food rows

    Scenario: Read the list
      Given a food search has no match
      When I read the list
      Then a centred 50-pixel Inbox above No matches found replaces all food rows

  Rule: Check marks the confirmed row

    Scenario: Choose the food
      Given Sushi (Japan) is visible
      When I choose the food
      Then Check marks the confirmed row
      And the selection report reads “You have selected: Sushi (Japan)”

  Rule: The notification reads Hello this is message from Sheet.

    Scenario: Choose Test Notification
      Given the form is open
      When I choose Test Notification
      Then the notification reads Hello this is message from Sheet.

  Rule: The alert reads “Confirm dialog opened from sheet.” with only OK

    Scenario: Choose Open Confirm Dialog
      Given the sheet has a draft
      When I choose Open Confirm Dialog
      Then the alert reads “Confirm dialog opened from sheet.” with only OK

  Rule: The sheet closes without an alert notification and Right Sheet... regains focus

    Scenario: Choose Cancel
      Given I opened Right Sheet... and see the sheet footer without a dialog
      When I choose Cancel
      Then the sheet closes without an alert notification and Right Sheet... regains focus

  Rule: The sheet closes without the alert notification

    Scenario: Choose Confirm
      Given the sheet footer has focus without a dialog
      When I choose Confirm
      Then the sheet closes without the alert notification

  Rule: Later lines appear without changing the page behind it

    Scenario: Scroll inside the sheet
      Given Scrollable Sheet... opens a 350-pixel right panel with 150 lines of “This is a scrollable sheet.”
      When I scroll inside the sheet
      Then later lines appear without changing the page behind it

  Rule: The sheet remains open

    Scenario: Click the overlay
      Given Close on overlay click is off
      When I click the overlay
      Then the sheet remains open

  Rule: Focus returns to the original field with the draft intact

    Scenario: Close the sheet
      Given the focus test field contained Draft and had focus immediately before the sheet opened
      When I close the sheet
      Then focus returns to the original field with the draft intact

  Rule: The notification reads “You have clicked the TestAction.” once

    Scenario: Choose Test Action
      Given the sheet is closed
      When I choose Test Action
      Then the notification reads “You have clicked the TestAction.” once

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Page | Sheet for open a popup in the edge of the window |
        | Placement | Open a sheet from any edge of the window. |

  Rule: Overlay and Close on overlay click are both checked

    Scenario: Read Sheet Options
      Given the gallery has just opened
      When I read Sheet Options
      Then Overlay and Close on overlay click are both checked

  Rule: The sheet closes and focus returns to Right Sheet...

    Scenario: Click outside the right sheet
      Given Right Sheet... had focus when I opened its sheet with default settings
      When I click outside the right sheet
      Then the sheet closes and focus returns to Right Sheet...

  Rule: Line 150 is fully visible and line 1 leaves the viewport

    Scenario: Scroll to its last paragraph
      Given the scrollable sheet opens
      When I scroll to its last paragraph
      Then line 150 is fully visible and line 1 leaves the viewport
      And the gallery remains fixed

  Rule: The alert closes with “You have pressed ok.”

    Scenario: Accept the alert above the sheet
      Given the confirmation alert is open above a completed name field
      When I choose OK
      Then the alert closes with “You have pressed ok.”
      And the sheet stays open with the same name

  Rule: The sheet stays open without a confirmation check beside Sushi (Japan)

    Scenario: Press Heart without choosing a food
      Given Sushi (Japan) is visible and no food has been confirmed
      When I press the Heart beside Sushi (Japan)
      Then the sheet stays open without a confirmation check beside Sushi (Japan)
      And no “You have selected:” report appears

  Rule: The alert closes with “You have pressed cancel.”

    Scenario: Cancel the alert above the sheet
      Given I open Right Sheet... and type Ada into Your Name
      And I choose Open Confirm Dialog and see only OK
      When I press Escape once
      Then the alert closes with “You have pressed cancel.”
      And the right sheet stays open with Ada in Your Name
      And no success notice appears
```

<!-- gallery-cases-end -->

```gherkin
Feature: Sheet — Gallery acceptance
  Rule: The sheet keeps the same opener across direction changes
    Scenario: Close a side panel
      Given I open Right Sheet... from Placement
      When I choose Cancel
      Then Right Sheet... regains focus

    Scenario: A sheet blocks backdrop dismissal
      Given a sheet blocks backdrop dismissal
      When I press the backdrop with overlay dismissal disabled
      Then the sheet remains open

  Rule: Escape cancels only the top alert
    Scenario: Keep the name after cancelling the nested alert
      Given I open Right Sheet... and type Ada into Your Name
      And I choose Open Confirm Dialog
      When I press Escape once
      Then I see “You have pressed cancel.” once
      And the alert closes and the right sheet still shows Ada
```

<a id="scenario-reference-1"></a>

### Kit reference – Sheet search stays within the open sheet

```gherkin
Rule: Sheet search stays within the open sheet
Scenario: Search inside the open sheet
  Given I open the sheet with the searchable list
  When I type part of a visible item with different capitalization
  Then that item remains among the results
  And every remaining item contains the same text regardless of case
```

## Kit sections and images

[Measured sections and source dimensions](../checks/04-acceptance/visuals.md) · Executable examples (`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/sheet/spec.rs`)

Start with no panel or report. Keep the four physical placements independent of reading direction.
Use the default right panel for the 150 lines. Keep the form and its footer out of that panel.

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Options and Placement | Check marks enabled Overlay and Close on overlay click. The four placement triggers use text. Close appears at the end of the open sheet title. Calendar marks Date of Birth. |
| Sheet list | A confirmed item uses Check. Each row has a trailing Heart action that does not select the row. An empty search shows a large muted Inbox above No matches found. |

### Light · Placement, Scrollable Sheet, Focus back test

[![Light · Placement, Scrollable Sheet, Focus back test](../../../design/explorer-review/reference/light/64-sheet.jpg)](../../../design/explorer-review/reference/light/64-sheet.jpg)

<!-- end Kit sections -->

## Verification

Run the same example in Local and in-process Server modes. Compare the complete visible result and action count.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/03-story.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[Kit visual references](../research/01-source.md#reference-images)

## Named acceptance checks

Open each section in both delivery modes. Exercise its named controls and record the actual result beside the expected observation.
Keep a capture for each layout. The source links identify examples only.

| Section | Expected observation | Source |
| --- | --- | --- |
| Placement | Each physical placement opens on the selected edge. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sheet_story.rs#L414-L447) |
| Scrollable Sheet | The last of 150 lines enters the body while the gallery stays fixed. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sheet_story.rs#L450-L464) |
| Focus back test | Closing restores the previously focused draft. Test Action sends one notification. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sheet_story.rs#L467-L483) |

Verify signed Server delivery separately. The simulated desktop does not verify signatures.
