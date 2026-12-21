# Popup — Gallery acceptance

<!-- shared-kit-start -->
## Kit reference for this shared example

Use the Popover trigger and anchored content. The closed state cannot establish the final popup position.

[Related Kit page](../../85-popover/features/03-story.md) · [Page measurements](../../85-popover/checks/04-acceptance/visuals.md)

[Kit source and scope](../research/01-source.md)

![popup in the Kit gallery, 52-popover with light theme](../../../design/explorer-review/reference/light/52-popover.jpg)

### Boundary and anchor examples

Boundary has two equal panes with a 16-pixel gap. Each pane measures 160 pixels high with 12 pixels of inner space.
The left pane reads Without. The right reads With boundary. Each has a small outlined Open button.
Both request a 256-pixel panel that opens leftward. The right example also accounts for its pane edges.
Read “Opens leftward from the trigger, wider than the room.” in each panel.

Anchor uses at least 224 pixels of height. Arrow starts off.
Read TopLeft, TopCenter and TopRight across the top. The middle has LeftCenter and RightCenter at opposite ends.
Read BottomLeft, BottomCenter and BottomRight across the bottom.
Each small outlined button opens “Popover content”. Arrow controls the pointer shape for all eight placements.

[See the scenarios for The popup arrow follows its placement](#scenario-reference-1).

<!-- shared-kit-end -->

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

<a id="scenario-reference-1"></a>

### Kit reference – The popup arrow follows its placement

```gherkin
Rule: The popup arrow follows its placement
Scenario: Show an arrow on another placement
  Given I enable Arrow
  And I open and dismiss TopCenter
  When I activate BottomCenter
  Then the new panel shows "Popover content" with an arrow
  And the previous panel stays closed
```

## Verification

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/03-story.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[Kit visual references](../research/01-source.md#reference-images)
