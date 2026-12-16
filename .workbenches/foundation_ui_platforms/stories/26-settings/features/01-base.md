# Settings behavior

## Context

The base control specifies the Settings result for a consumer that has no renderer.

[Source evidence](../research/01-source.md)

## Scenarios

```gherkin
Feature: Settings behavior

  Rule: Software Update opens Updates and highlights Auto Update without moving keyboard focus

    Scenario: Request Reveal Auto Update
      Given the settings fixture exposes Auto Update in Updates
      When I request Reveal Auto Update
      Then Software Update opens Updates and highlights Auto Update without moving keyboard focus
```

## Verbs (actions)

I request Reveal Auto Update.

## Scope

Use values and input events. Theme, layout and gallery navigation belong to later features.

## Laws

When I request Reveal Auto Update, Software Update opens Updates and highlights Auto Update without moving keyboard focus.

## Invariants

Revealing a setting selects the page that owns its key.

## Verification

Observe the control through its public behavior contract without a renderer.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/01-base.md).
