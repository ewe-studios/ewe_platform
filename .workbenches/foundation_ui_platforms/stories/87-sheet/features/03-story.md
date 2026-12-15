# Sheet — Gallery acceptance

## Context

Kit registers `SheetStory` for this component. Use Placement and Focus back test as the visual reference. These scenarios describe proposed Foundation outcomes.

## Actions

The end sheet is open in the current reading direction. I choose Cancel. Check that the opener regains focus after each close.

## Scope

The gallery connects the example to user input. It leaves the application data under application control.

## Laws

- L1. I choose Cancel. The opener regains focus after each close.
- L2. When I press the backdrop with overlay dismissal disabled, the sheet remains open.

## Invariants

- I1. The sheet keeps the same opener across direction changes.

## Scenarios

```gherkin
Feature: Sheet — Gallery acceptance
  Rule: The sheet keeps the same opener across direction changes
    Scenario: Close a side panel
      Given the end sheet is open in the current reading direction
      When I choose Cancel
      Then the opener regains focus after each close

    Scenario: A sheet blocks backdrop dismissal
      Given a sheet blocks backdrop dismissal
      When I press the backdrop with overlay dismissal disabled
      Then the sheet remains open
```

## Verification

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/03-story.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[light 64-sheet](../../../design/explorer-review/reference/light/64-sheet.jpg)

## Named acceptance checks

Open each section in both delivery modes. Exercise its named controls and record the actual result beside the expected observation.
Keep a capture for each layout. The source links identify examples only.

| Section | Expected observation | Source |
| --- | --- | --- |
| Placement | Each physical placement opens on the selected edge. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sheet_story.rs#L414-L447) |
| Scrollable Sheet | The last row scrolls into view inside the sheet. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sheet_story.rs#L450-L464) |
| Focus back test | Closing restores focus to the opening command. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sheet_story.rs#L467-L483) |
| Panel-level audit | Check the initial state after resetting the panel. I selected two words in the input by touch. I choose Copy. The clipboard receives the final two words once. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/sheet_story.rs) |
