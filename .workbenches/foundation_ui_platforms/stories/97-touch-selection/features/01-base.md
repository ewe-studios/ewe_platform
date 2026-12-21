# TouchSelection — Base behavior

## Context

The headless example tracks the selected range and its visible handles without a visual theme. These scenarios describe proposed Foundation outcomes.

<!-- story-kit-preview-start -->
The inventory has no Kit capture for this example. See the [Kit source and scope](../research/01-source.md#reference-images).
<!-- story-kit-preview-end -->

## Actions

I select a word with a long press. I drag the trailing handle to include the next word. Check that the selected range includes both words.

## Scope

The base defines state and action results without drawing the control.

## Laws

- L1. I drag the trailing handle to include the next word. The selected range includes both words.
- L2. When I scroll one handle out of view without dragging it, the range does not shrink.

## Invariants

- I1. Scrolling never changes the selected text.

## Scenarios

```gherkin
Feature: TouchSelection — Base behavior
  Rule: Scrolling never changes the selected text
    Scenario: Adjust text selection by touch
      Given I select a word with a long press
      When I drag the trailing handle to include the next word
      Then the selected range includes both words

    Scenario: I select two words by touch
      Given I select two words by touch
      When I scroll one handle out of view without dragging it
      Then the range does not shrink
```

## Verification

Read the public state and action count after each step. Use no theme.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/01-base.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)
