# Toggle Group behavior

## Context

The base control specifies the Toggle Group result for a consumer that has no renderer.

[Source evidence](../research/01-source.md)

## Scenarios

```gherkin
Feature: Toggle Group behavior

  Rule: Day alone is pressed

    Scenario: Activate Day
      Given Week is pressed in the period group
      When I activate Day
      Then Day alone is pressed
```

## Verbs (actions)

I activate Day.

## Scope

Use values and input events. Theme, layout and gallery navigation belong to later features.

## Laws

When I activate Day, Day alone is pressed.

## Invariants

The period group contains at most one pressed choice.

## Verification

Observe the control through its public behavior contract without a renderer.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/01-base.md).
