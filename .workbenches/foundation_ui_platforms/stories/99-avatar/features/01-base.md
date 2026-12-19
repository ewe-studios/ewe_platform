# Feature: Avatar — Base

## Context

This example tracks the portrait and fallback. Observe the result without a window or theme.

<!-- story-kit-preview-start -->
[![Light theme. Image, Fallback, Group, Custom shape, Custom style](../../../design/explorer-review/reference/light/06-avatar.jpg)](../../../design/explorer-review/reference/light/06-avatar.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Recognize a person without a portrait

  Rule: An available portrait takes priority over initials

    Scenario: B1 — I request his identity
      Given Jason Lee has a portrait and initials
      When I request his identity
      Then the portrait takes priority

    Scenario: B2 — I remove his portrait
      Given Jason Lee has a named portrait
      When I remove his portrait
      Then the initials JL replace the missing portrait
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B1 | I request his identity | the portrait takes priority |
| B2 | I remove his portrait | the initials JL replace the missing portrait |

## Scope

The headless behavior owns the result without drawing it. The caller owns the source values.

## Laws

L1. An available portrait takes priority over initials.

## Invariants

I1. An available portrait takes priority over initials.
I2. Repeating an observation leaves the portrait and fallback unchanged.

## Verification

Run each scenario with independent data. Compare the returned values and the original input after each action.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

## Code layout

See the [proposed plan](../plans/01-base.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).

## Separate input states

Removal clears the source. A failed load retains the supplied source. Both show JL in the Explorer preview.
The [Kit detail page](../checks/04-acceptance/visuals.md#image) shows the loaded and missing examples together.
