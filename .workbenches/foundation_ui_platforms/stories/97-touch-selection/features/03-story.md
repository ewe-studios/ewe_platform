# TouchSelection — Gallery acceptance

<!-- shared-kit-start -->
## Kit reference for this shared example

Touch selection requires a touch surface. No desktop gallery capture establishes handle movement.

[Related Kit page](../../28-input/features/03-story.md) · [Page measurements](../../28-input/checks/04-acceptance/visuals.md)

[Kit source and scope](../research/01-source.md)

### Touch targets and edit menu

The Kit source defines these touch measurements. Desktop pointer images do not demonstrate a touch gesture.
Each visible end uses a two-pixel vertical bar as tall as the text line.
A ten-pixel round knob sits immediately above the start or below the end.
The touch target spans 44 pixels across the bar. It extends 12 pixels beyond the line toward the knob.
The invisible target must remain wider than the painted knob.

The edit menu prefers the space above the selection. Allow eight pixels beyond the reserved handle space.
Its single row stands 32 pixels high. Give each command 12 pixels of horizontal padding on each side.
Full-height vertical lines separate neighbors. Only the outer ends have rounded corners.
If no command applies, omit the menu. A hidden offscreen knob does not remove selected text.

[See the scenarios for Touch selection survives when one endpoint scrolls out of view](#scenario-reference-1).

<!-- shared-kit-end -->

## Context

This example shares `InputStory`. Kit has no dedicated `TouchSelectionStory` registration. Use the default input as the visual reference. These scenarios describe proposed Foundation outcomes.

## Actions

I selected two words in the input by touch. I choose Copy. Check that the clipboard receives the final two words once.

## Scope

The gallery connects the example to user input. It leaves the application data under application control.

## Laws

- L1. I choose Copy. The clipboard receives the final two words once.
- L2. When I scroll one handle out of view without dragging it, the range does not shrink.

## Invariants

- I1. Scrolling never changes the selected text.

## Scenarios

```gherkin
Feature: TouchSelection — Gallery acceptance
  Rule: Scrolling never changes the selected text
    Scenario: Adjust text selection by touch
      Given I selected two words in the input by touch
      When I choose Copy
      Then the clipboard receives the final two words once

    Scenario: I select two words by touch
      Given I select two words by touch
      When I scroll one handle out of view without dragging it
      Then the range does not shrink
```

<a id="scenario-reference-1"></a>

### Kit reference – Touch selection survives when one endpoint scrolls out of view

```gherkin
Rule: Touch selection survives when one endpoint scrolls out of view
Scenario: Keep the selection while one end leaves the screen
  Given I select two words with both handles visible
  When I scroll until the start handle leaves the visible area
  Then only the end handle remains visible
  And copying the selection still gives both words
```

## Verification

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/03-story.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[Kit visual references](../research/01-source.md#reference-images)
