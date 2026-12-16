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
