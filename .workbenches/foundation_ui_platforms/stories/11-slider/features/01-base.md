# Slider behavior

## Context

The base control specifies the Slider result for a consumer that has no renderer.

[Source evidence](../research/01-source.md)

<!-- story-kit-preview-start -->
[![Light theme. Default, Range, Reverse, Duration, Color temperature, Color Picker (partial)](../../../design/explorer-review/reference/light/68-slider.jpg)](../../../design/explorer-review/reference/light/68-slider.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Slider behavior

  Rule: The value stops at 100 and emits one change

    Scenario: Request two increases
      Given a slider ranges from 0 to 100 in steps of 10 and is at 90
      When I request two increases
      Then the value stops at 100 and emits one change
```

## Verbs (actions)

I request two increases.

## Scope

Use values and input events. Theme, layout and gallery navigation belong to later features.

## Laws

When I request two increases, the value stops at 100 and emits one change.

## Invariants

A value stays within its configured bounds.

## Verification

Observe the control through its public behavior contract without a renderer.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/01-base.md).

The example uses independent bounds. At 100, another increase emits no change. At zero, a decrease emits no change.
