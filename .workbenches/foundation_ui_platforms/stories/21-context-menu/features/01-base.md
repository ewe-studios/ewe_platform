# Context Menu behavior

## Context

The base control specifies the Context Menu result for a consumer that has no renderer.

[Source evidence](../research/01-source.md)

<!-- story-kit-preview-start -->
[![context menu in the Kit gallery, 43-menu with light theme](../../../design/explorer-review/reference/light/43-menu.jpg)](../../../design/explorer-review/reference/light/43-menu.jpg)

Shared Kit page. The image shows the surrounding gallery context. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Context Menu behavior

  Rule: Only the second target menu opens

    Scenario: Request a context menu on the second target
      Given two named targets offer different context actions
      When I request a context menu on the second target
      Then only the second target menu opens
```

## Verbs (actions)

I request a context menu on the second target.

## Scope

Use values and input events. Theme, layout and gallery navigation belong to later features.

## Laws

When I request a context menu on the second target, only the second target menu opens.

## Invariants

The invoked menu belongs to the target that receives the request.

## Verification

Observe the control through its public behavior contract without a renderer.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/01-base.md).
