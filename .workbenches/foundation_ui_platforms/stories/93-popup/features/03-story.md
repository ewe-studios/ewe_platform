# Popup — Gallery acceptance

## Context

This example shares `PopoverStory`. Kit has no dedicated `PopupStory` registration. Use Boundary as the visual reference. These scenarios describe proposed Foundation outcomes.

## Actions

The window has limited space on one side. I open the Boundary example beside the window edge. Check that the panel adjusts its position and its commands remain reachable.

## Scope

The gallery connects the example to user input. It leaves the application data under application control.

## Laws

- L1. I open the Boundary example beside the window edge. The panel adjusts its position and its commands remain reachable.
- L2. When I request placement at the clipped corner, the adjusted panel keeps its commands inside the window.

## Invariants

- I1. The adjusted position preserves access to the commands.

## Scenarios

```gherkin
Feature: Popup — Gallery acceptance
  Rule: The adjusted position preserves access to the commands
    Scenario: Keep a popup in bounds
      Given the window has limited space on one side
      When I open the Boundary example beside the window edge
      Then the panel adjusts its position and its commands remain reachable

    Scenario: The anchor touches the right edge
      Given the anchor touches the right edge
      When I request placement at the clipped corner
      Then the adjusted panel keeps its commands inside the window
```

## Verification

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/03-story.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[light 52-popover](../../../design/explorer-review/reference/light/52-popover.jpg)
