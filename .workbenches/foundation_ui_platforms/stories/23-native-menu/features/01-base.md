# Native Menu behavior

## Context

The base control specifies the Native Menu result for a consumer that has no renderer.

[Source evidence](../research/01-source.md)

## Scenarios

```gherkin
Feature: Native Menu behavior

  Rule: The application receives the matching item action once

    Scenario: Select that item
      Given a supported host receives a menu with one enabled item
      When I select that item
      Then the application receives the matching item action once
```

## Verbs (actions)

I select that item.

## Scope

Use values and input events. Theme, layout and gallery navigation belong to later features.

## Laws

When I select that item, the application receives the matching item action once.

## Invariants

An enabled item emits its own action once.

## Verification

Observe the control through its public behavior contract without a renderer.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/01-base.md).
