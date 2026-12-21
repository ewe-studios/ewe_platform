# Stepper behavior

## Context

The base control specifies the Stepper result for a consumer that has no renderer.

[Source evidence](../research/01-source.md)

<!-- story-kit-preview-start -->
[![Light theme. Horizontal Stepper, Icon Stepper, Vertical Stepper, Text Center](../../../design/explorer-review/reference/light/72-stepper.jpg)](../../../design/explorer-review/reference/light/72-stepper.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Stepper behavior

  Rule: Step three becomes active and reports zero-based index 2

    Scenario: Activate step three
      Given step two is active and step three permits selection
      When I activate step three
      Then step three becomes active and reports zero-based index 2

  Rule: Disabled input leaves the selection unchanged

    Scenario: Reject disabled input
      Given Step 2 is current and the group is disabled
      When I activate Step 3
      Then Step 2 remains current and the control reports no index
```

## Verbs (actions)

I activate step three.

## Scope

Use values and input events. Theme, layout and gallery navigation belong to later features.

## Laws

When I activate step three, step three becomes active and reports zero-based index 2.

## Invariants

Only one step is current.

## Verification

Observe the control through its public behavior contract without a renderer.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/01-base.md).
