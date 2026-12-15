# Feature: Icon — Styled component

## Context

This example tracks the action name and glyph. Compare light and dark themes with the same content.

## Scenarios

```gherkin
Feature: Identify a command by its symbol

  Rule: Color changes preserve the search shape

    Scenario: B3 — I compare the search symbol with its colored copy
      Given the search shape appears in two colors
      When I compare the search symbol with its colored copy
      Then the same shape appears in two colors
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B3 | I compare the search symbol with its colored copy | the same shape appears in two colors |

## Scope

The themed component owns visible layout and color. The base behavior owns the result.

## Laws

L1. Color changes preserve the search shape.

## Invariants

I1. A symbol change preserves the command name.
I2. Repeating an observation leaves the action name and glyph unchanged.

## Verification

Run each scenario with independent data. Compare visible content, geometry and accessible names at both widths.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

## Code layout

See the [proposed plan](../plans/02-styled-component.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).

[Kit visual references](../research/01-source.md#reference-images)
