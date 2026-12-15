# Kbd behavior

## Context

The base control specifies the Kbd result for a consumer that has no renderer.

[Source evidence](../research/01-source.md)

## Scenarios

```gherkin
Feature: Kbd behavior

  Rule: Each hint names its own key and retains its modifier where supplied

    Scenario: Obtain their display text
      Given the available hints describe plus, minus and Escape
      When I obtain their display text
      Then each hint names its own key and retains its modifier where supplied
```

## Verbs (actions)

I obtain their display text.

## Scope

Use values and input events. Theme, layout and gallery navigation belong to later features.

## Laws

When I obtain their display text, each hint names its own key and retains its modifier where supplied.

## Invariants

Formatting preserves each supplied modifier and key.

## Verification

Observe the control through its public behavior contract without a renderer.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/01-base.md).
