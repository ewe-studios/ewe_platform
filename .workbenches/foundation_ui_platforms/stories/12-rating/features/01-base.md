# Rating behavior

## Context

The base control specifies the Rating result for a consumer that has no renderer.

[Source evidence](../research/01-source.md)

<!-- story-kit-preview-start -->
[![Light theme. Default, Disabled, Color](../../../design/explorer-review/reference/light/56-rating.jpg)](../../../design/explorer-review/reference/light/56-rating.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Rating behavior

  Rule: The rating changes to four

    Scenario: Select its fourth star
      Given an editable five-star rating is at two
      When I select its fourth star
      Then the rating changes to four
```

## Verbs (actions)

I select its fourth star.

## Scope

Use values and input events. Theme, layout and gallery navigation belong to later features.

## Laws

When I select its fourth star, the rating changes to four.

## Invariants

A star rating stays between zero and its configured star count.
Selecting an empty position sets its value. Selecting a filled position sets one less than its position.
Disabled input leaves the value unchanged and sends no change.

## Verification

Observe the control through its public behavior contract without a renderer.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/01-base.md).
