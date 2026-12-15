# Feature: Image — Styled component

## Context

This example tracks the image position and description. Compare light and dark themes with the same content.

## Scenarios

```gherkin
Feature: Recover from a missing image

  Rule: The frame keeps the illustration centered

    Scenario: B3 — I inspect the loaded remote illustration
      Given the remote illustration loads
      When I inspect the loaded remote illustration
      Then the illustration sits centered inside a rounded frame with a border
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B3 | I inspect the loaded remote illustration | the illustration sits centered inside a rounded frame with a border |

## Scope

The themed component owns visible layout and color. The base behavior owns the result.

## Laws

L1. The frame keeps the illustration centered.

## Invariants

I1. Each position has its own description even on failure.
I2. Repeating an observation leaves the image position and description unchanged.

## Verification

Run each scenario with independent data. Compare visible content, geometry and accessible names at both widths.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

## Code layout

See the [proposed plan](../plans/02-styled-component.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).

[Kit visual references](../research/01-source.md#reference-images)
