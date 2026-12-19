# Feature: Inspector — Base

## Context

This example tracks the selected element and style. Observe the result without a window or theme.

<!-- story-kit-preview-start -->
The inventory has no Kit capture for this example. See the [Kit source and scope](../research/01-source.md#reference-images).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Edit only the selected element

  Rule: Only a valid edit can change the selected element

    Scenario: B1 — I select the second and change its width
      Given two named elements have different styles
      When I select the second and change its width
      Then only the second width changes

    Scenario: B2 — I submit an invalid width
      Given the selected element has a valid width
      When I submit an invalid width
      Then the previous width stays in effect
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B1 | I select the second and change its width | only the second width changes |
| B2 | I submit an invalid width | the previous width stays in effect |

## Scope

The headless behavior owns the result without drawing it. The caller owns the source values.

## Laws

L1. Only a valid edit can change the selected element.

## Invariants

I1. Only a valid edit can change the selected element.
I2. Repeating an observation leaves the selected element and style unchanged.

## Verification

Run each scenario with independent data. Compare the returned values and the original input after each action.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

## Code layout

See the [proposed plan](../plans/01-base.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).
