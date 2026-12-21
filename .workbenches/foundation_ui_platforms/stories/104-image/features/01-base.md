# Feature: Image — Base

## Application data

The application exercises selection and failure with three images. The Kit gallery shows only one remote illustration.

## Context

This example tracks the image position and description. Observe the result without a window or theme.

<!-- story-kit-preview-start -->
[![Light theme. Remote SVG](../../../design/explorer-review/reference/light/35-image.jpg)](../../../design/explorer-review/reference/light/35-image.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Recover from a missing image

  Rule: Each position has its own description even on failure

    Scenario: B1 — I select the third image
      Given three images have distinct descriptions
      When I select the third image
      Then the third description becomes current

    Scenario: B2 — I select the unavailable second image
      Given image two has a description but cannot load
      When I select the unavailable second image
      Then its own description replaces the missing image
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B1 | I select the third image | the third description becomes current |
| B2 | I select the unavailable second image | its own description replaces the missing image |

## Scope

The headless behavior owns the result without drawing it. The caller owns the source values.

## Laws

L1. Each position has its own description even on failure.

## Invariants

I1. Each position has its own description even on failure.
I2. Repeating an observation leaves the image position and description unchanged.

## Verification

Run each scenario with independent data. Compare the returned values and the original input after each action.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

## Code layout

See the [proposed plan](../plans/01-base.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).
