# Toolbar Group behavior

## Context

The base control specifies the Toolbar Group result for a consumer that has no renderer.

[Source evidence](../research/01-source.md)

## Scenarios

```gherkin
Feature: Toolbar Group behavior

  Rule: Italic becomes pressed and Bold stays clear

    Scenario: Activate Italic
      Given Formatting contains Bold and Italic and both are clear
      When I activate Italic
      Then Italic becomes pressed and Bold stays clear
```

## Verbs (actions)

I activate Italic.

## Scope

Use values and input events. Theme, layout and gallery navigation belong to later features.

## Laws

When I activate Italic, Italic becomes pressed and Bold stays clear.

## Invariants

Each formatting control retains its own state.

## Verification

Observe the control through its public behavior contract without a renderer.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/01-base.md).
