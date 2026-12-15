# Popup Menu behavior

## Context

The base control specifies the Popup Menu result for a consumer that has no renderer.

[Source evidence](../research/01-source.md)

## Scenarios

```gherkin
Feature: Popup Menu behavior

  Rule: The popup emits no action

    Scenario: Attempt to activate Delete Permanently
      Given the popup contains Rename and disabled Delete Permanently
      When I attempt to activate Delete Permanently
      Then the popup emits no action
```

## Verbs (actions)

I attempt to activate Delete Permanently.

## Scope

Use values and input events. Theme, layout and gallery navigation belong to later features.

## Laws

When I attempt to activate Delete Permanently, the popup emits no action.

## Invariants

Disabled rows emit no action.

## Verification

Observe the control through its public behavior contract without a renderer.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/01-base.md).
