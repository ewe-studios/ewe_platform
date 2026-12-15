# Checkbox behavior

## Context

The base control specifies the Checkbox result for a consumer that has no renderer.

[Source evidence](../research/01-source.md)

## Scenarios

```gherkin
Feature: Checkbox behavior

  Rule: Both files become checked and All files becomes checked

    Scenario: Activate All files once
      Given one of two files is checked
      When I activate All files once
      Then both files become checked and All files becomes checked
```

## Verbs (actions)

I activate All files once.

## Scope

Use values and input events. Theme, layout and gallery navigation belong to later features.

## Laws

When I activate All files once, both files become checked and All files becomes checked.

## Invariants

A partly checked file set has mixed aggregate state.

## Verification

Observe the control through its public behavior contract without a renderer.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/01-base.md).
