# Feature: Plot — Styled component

## Context

This example tracks the scale and selected point. Compare light and dark themes with the same content.

## Scenarios

```gherkin
Feature: Locate a value on a plot

  Rule: The guide identifies the point that supplies the value

    Scenario: B3 — I move from one point to another
      Given two points have different values
      When I move from one point to another
      Then the guide and floating value move to the second point together
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B3 | I move from one point to another | the guide and floating value move to the second point together |

## Scope

The themed component owns visible layout and color. The base behavior owns the result.

## Laws

L1. The guide identifies the point that supplies the value.

## Invariants

I1. A linear position requires distinct domain endpoints.
I2. Repeating an observation leaves the scale and selected point unchanged.

## Verification

Run each scenario with independent data. Compare visible content, geometry and accessible names at both widths.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

## Code layout

See the [proposed plan](../plans/02-styled-component.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).

[Kit visual references](../research/01-source.md#reference-images)
