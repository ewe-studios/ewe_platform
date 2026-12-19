# Feature: Tag — Base

## Context

This example tracks the status meaning and label. Observe the result without a window or theme. The caller sets the shape and fill.
Compare the same Danger value with full and zero corner radii. Keep the input label unchanged.

<!-- story-kit-preview-start -->
[![Light theme. Default, Outline, Rounded, Square, Colors](../../../design/explorer-review/reference/light/76-tag.jpg)](../../../design/explorer-review/reference/light/76-tag.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Recognize a status across tag styles

  Rule: A style change preserves the status meaning

    Scenario: B1 — I change its shape
      Given a Danger tag identifies an alert
      When I change its shape
      Then the alert retains the Danger label

    Scenario: B2 — I remove the fill
      Given the filled Danger tag identifies an alert
      When I remove the fill
      Then the status still means Danger
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B1 | I change its shape | the alert retains the Danger label |
| B2 | I remove the fill | the status still means Danger |

## Scope

The headless behavior owns the result without drawing it. The caller owns the source values.

## Laws

L1. A style change preserves the status meaning.

## Invariants

I1. A style change preserves the status meaning.
I2. Repeating an observation leaves the status meaning and label unchanged.

## Verification

Run each scenario with independent data. Compare the returned values and the original input after each action.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

## Code layout

See the [proposed plan](../plans/01-base.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).
