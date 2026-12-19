# Sheet — Gallery acceptance

<!-- kit-reference-start -->
## Kit reference for Sheet

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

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

```gherkin
Rule: Sheet search stays within the open sheet
Scenario: Search inside the open sheet
  Given I open the sheet with the searchable list
  When I type part of a visible item with different capitalization
  Then that item remains among the results
  And every remaining item contains the same text regardless of case
```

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

## Scenarios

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

## Kit sections and images

[Measured sections and source dimensions](../checks/04-acceptance/visuals.md) · Executable examples (`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/sheet/spec.rs`)

Start with no panel or report. Keep the four physical placements independent of reading direction.
Use the default right panel for the 150 lines. Keep the form and its footer out of that panel.

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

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
