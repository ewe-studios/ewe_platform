# Toolbar behavior

## Context

The base control specifies the Toolbar result for a consumer that has no renderer.

[Source evidence](../research/01-source.md)

<!-- story-kit-preview-start -->
[![Light theme. Default, Mixed controls](../../../design/explorer-review/reference/light/81-toolbar.jpg)](../../../design/explorer-review/reference/light/81-toolbar.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Toolbar behavior

  Rule: Bold becomes pressed and the font stays selected

    Scenario: Activate Bold
      Given Bold is clear and a font picker has a selected value
      When I activate Bold
      Then Bold becomes pressed and the font stays selected
```

## Verbs (actions)

I activate Bold.

## Scope

Use values and input events. Theme, layout and gallery navigation belong to later features.

## Laws

When I activate Bold, Bold becomes pressed and the font stays selected.

## Invariants

The formatting state and picker value are independent.
The gallery starts with Bold pressed. Clear it before this example.

## Verification

Observe the control through its public behavior contract without a renderer.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/01-base.md).
