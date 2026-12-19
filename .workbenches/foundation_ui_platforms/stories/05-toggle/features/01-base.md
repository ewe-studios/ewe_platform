# Toggle behavior

## Context

The base control specifies the Toggle result for a consumer that has no renderer.

[Source evidence](../research/01-source.md)

<!-- story-kit-preview-start -->
[![Light theme. Default, Variants, Group, Single selection](../../../design/explorer-review/reference/light/80-toggle.jpg)](../../../design/explorer-review/reference/light/80-toggle.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Toggle behavior

  Rule: Favorite becomes pressed and Preview stays pressed

    Scenario: Activate Favorite
      Given Preview is pressed and Favorite is off
      When I activate Favorite
      Then Favorite becomes pressed and Preview stays pressed
```

<!-- supplemental-cases-start -->
```gherkin
Feature: Foundation application contracts

  Rule: The Preview detail panel reads the updated application state

    Scenario: Clear Preview and open its detail panel
      Given Preview is pressed and its application detail panel is closed
      When I clear Preview and open the detail panel
      Then the detail panel shows Preview as clear
```
<!-- supplemental-cases-end -->

## Verbs (actions)

I activate Favorite.

## Scope

Use values and input events. Theme, layout and gallery navigation belong to later features.

## Laws

When I activate Favorite, Favorite becomes pressed and Preview stays pressed.

## Invariants

Each standalone toggle owns one pressed value.

## Verification

Observe the control through its public behavior contract without a renderer.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/01-base.md).

A second activation clears Favorite. Neither activation changes Preview.
The gallery composes independent values and two separate optional single selections.
See [the selection examples](03-story.md#scenarios).
