# Button Group behavior

## Context

The base control specifies the Button Group result for a consumer that has no renderer.

[Source evidence](../research/01-source.md)

## Scenarios

```gherkin
Feature: Button Group behavior

  Rule: Right becomes selected and Left clears

    Scenario: Activate Right
      Given a single-choice group has Left selected and Right enabled
      When I activate Right
      Then Right becomes selected and Left clears
```

## Verbs (actions)

I activate Right.

## Scope

Use values and input events. Theme, layout and gallery navigation belong to later features.

## Laws

When I activate Right, Right becomes selected and Left clears.

## Invariants

A single-selection group has at most one selected child.

## Verification

Observe the control through its public behavior contract without a renderer.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/01-base.md).
