# Radio behavior

## Context

The base control specifies the Radio result for a consumer that has no renderer.

[Source evidence](../research/01-source.md)

## Scenarios

```gherkin
Feature: Radio behavior

  Rule: Standard becomes checked once

    Scenario: Select Standard through its label
      Given Standard is clear and enabled
      When I select Standard through its label
      Then Standard becomes checked once
```

## Verbs (actions)

I select Standard through its label.

## Scope

Use values and input events. Theme, layout and gallery navigation belong to later features.

## Laws

When I select Standard through its label, Standard becomes checked once.

## Invariants

A disabled radio emits no selection action.

## Verification

Observe the control through its public behavior contract without a renderer.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/01-base.md).
