# Toggle behavior

## Context

The base control specifies the Toggle result for a consumer that has no renderer.

[Source evidence](../research/01-source.md)

## Scenarios

```gherkin
Feature: Toggle behavior

  Rule: Favorite becomes pressed and Preview stays pressed

    Scenario: Activate Favorite
      Given Preview is pressed and Favorite is off
      When I activate Favorite
      Then Favorite becomes pressed and Preview stays pressed
```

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
See [the selection examples](../checks/04-acceptance/gallery.feature).
