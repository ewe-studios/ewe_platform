# Feature: Inspector — Styled component

## Context

This example tracks the selected element and style. Compare light and dark themes with the same content.

<!-- story-kit-preview-start -->
The inventory has no Kit capture for this example. See the [Kit source and scope](../research/01-source.md#reference-images).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Edit only the selected element

  Rule: A rejected edit shows an error without a style change

    Scenario: B3 — I inspect an invalid style entry
      Given the selected element has a valid size
      When I inspect an invalid style entry
      Then a diagnostic appears beside the edit and the selected element keeps its size
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B3 | I inspect an invalid style entry | a diagnostic appears beside the edit and the selected element keeps its size |

## Scope

The themed component owns visible layout and color. The base behavior owns the result.

## Laws

L1. A rejected edit shows an error without a style change.

## Invariants

I1. Only a valid edit can change the selected element.
I2. Repeating an observation leaves the selected element and style unchanged.

## Verification

Run each scenario with independent data. Compare visible content, geometry and accessible names at both widths.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

## Code layout

See the [proposed plan](../plans/02-styled-component.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).

[Kit visual references](../research/01-source.md#reference-images)
