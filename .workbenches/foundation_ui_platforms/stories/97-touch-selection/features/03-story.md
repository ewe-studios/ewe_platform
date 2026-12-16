# TouchSelection — Gallery acceptance

<!-- shared-kit-start -->
## Kit reference for this shared example

Touch selection requires a touch surface. No desktop gallery capture establishes handle movement.

[Related Kit page](../../28-input/features/03-story.md) · [Page measurements](../../28-input/checks/04-acceptance/visuals.md)

[Kit source and scope](../research/01-source.md)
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

## Verification

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/03-story.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[Kit visual references](../research/01-source.md#reference-images)
