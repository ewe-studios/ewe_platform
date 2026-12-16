# Button behavior

## Context

The base control specifies the Button result for a consumer that has no renderer.

[Source evidence](../research/01-source.md)

## Scenarios

```gherkin
Feature: Button behavior

  Rule: The action count is one and the second activation is rejected

    Scenario: Try Save while it is busy
      Given Save already accepted one activation and is still busy
      When I attempt to activate Save again
      Then the action count is one and the second activation is rejected
```

## Verbs (actions)

I attempt to activate Save again.

## Scope

Use values and input events. Theme, layout and gallery navigation belong to later features.

## Laws

When I attempt to activate Save again, the action count is one and the second activation is rejected.

## Invariants

A pending Save accepts at most one activation. The application owns Save. The Kit gallery uses Press me.

## Verification

Observe the control through its public behavior contract without a renderer.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/01-base.md).
