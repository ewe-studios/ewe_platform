# Stepper behavior

## Context

The base control specifies the Stepper result for a consumer that has no renderer.

[Source evidence](../research/01-source.md)

## Scenarios

```gherkin
Feature: Stepper behavior

  Rule: Step three becomes active and emits its step index

    Scenario: Activate step three
      Given step two is active and step three permits selection
      When I activate step three
      Then step three becomes active and emits its step index
```

## Verbs (actions)

I activate step three.

## Scope

Use values and input events. Theme, layout and gallery navigation belong to later features.

## Laws

When I activate step three, step three becomes active and emits its step index.

## Invariants

Only one step is current.

## Verification

Observe the control through its public behavior contract without a renderer.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/01-base.md).
