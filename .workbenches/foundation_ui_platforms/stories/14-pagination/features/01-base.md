# Pagination behavior

## Context

The base control specifies the Pagination result for a consumer that has no renderer.

[Source evidence](../research/01-source.md)

<!-- story-kit-preview-start -->
[![Light theme. Default, Visible Pages, Compact Style, Disabled](../../../design/explorer-review/reference/light/51-pagination.jpg)](../../../design/explorer-review/reference/light/51-pagination.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Pagination behavior

  Rule: Page five remains current and no page change fires

    Scenario: Activate Next
      Given there are five pages and page five is current
      When I activate Next
      Then page five remains current and no page change fires
```

## Verbs (actions)

I activate Next.

## Scope

Use values and input events. Theme, layout and gallery navigation belong to later features.

## Laws

When I activate Next, page five remains current and no page change fires.

## Invariants

The current page stays between one and the total page count.

## Verification

Observe the control through its public behavior contract without a renderer.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/01-base.md).
