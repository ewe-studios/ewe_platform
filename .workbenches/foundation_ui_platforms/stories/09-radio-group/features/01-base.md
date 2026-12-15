# Radio Group behavior

## Context

The base control specifies the Radio Group result for a consumer that has no renderer.

[Source evidence](../research/01-source.md)

## Scenarios

```gherkin
Feature: Radio Group behavior

  Rule: Express becomes the sole selected delivery option

    Scenario: Select Express
      Given Standard is selected and Express is enabled
      When I select Express
      Then Express becomes the sole selected delivery option
```

## Verbs (actions)

I select Express.

## Scope

Use values and input events. Theme, layout and gallery navigation belong to later features.

## Laws

When I select Express, Express becomes the sole selected delivery option.

## Invariants

Each group has at most one selected option.

## Verification

Observe the control through its public behavior contract without a renderer.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/01-base.md).
