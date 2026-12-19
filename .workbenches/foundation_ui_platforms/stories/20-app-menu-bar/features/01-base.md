# App Menu Bar behavior

## Context

The base control specifies the App Menu Bar result for a consumer that has no renderer.

[Source evidence](../research/01-source.md)

<!-- story-kit-preview-start -->
The inventory has no Kit capture for this example. See the [Kit source and scope](../research/01-source.md#reference-images).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: App Menu Bar behavior

  Rule: Edit opens and File closes

    Scenario: Move right once
      Given File and Edit menus exist and File is open
      When I move right once
      Then Edit opens and File closes
```

## Verbs (actions)

I move right once.

## Scope

Use values and input events. Theme, layout and gallery navigation belong to later features.

## Laws

When I move right once, Edit opens and File closes.

## Invariants

At most one top-level menu is open.

## Verification

Observe the control through its public behavior contract without a renderer.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/01-base.md).
