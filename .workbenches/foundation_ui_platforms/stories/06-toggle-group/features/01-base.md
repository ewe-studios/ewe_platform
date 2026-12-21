# Toggle Group behavior

## Context

The base control specifies the Toggle Group result for a consumer that has no renderer.

[Source evidence](../research/01-source.md)

<!-- story-kit-preview-start -->
[![toggle group in the Kit gallery, 80-toggle with light theme](../../../design/explorer-review/reference/light/80-toggle.jpg)](../../../design/explorer-review/reference/light/80-toggle.jpg)

Shared Kit page. The image shows the surrounding gallery context. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Toggle Group behavior

  Rule: Day alone is pressed

    Scenario: Activate Day
      Given Week is pressed in the period group
      When I activate Day
      Then Day alone is pressed
```

## Verbs (actions)

I activate Day.

## Scope

Use values and input events. Theme, layout and gallery navigation belong to later features.

## Laws

When I activate Day, Day alone is pressed.

## Invariants

The period group contains at most one pressed choice.

## Verification

Observe the control through its public behavior contract without a renderer.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/01-base.md).
