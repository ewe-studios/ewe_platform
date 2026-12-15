# Feature: ThemeColors — Base

## Context

This example tracks the preview and active theme. Observe the result without a window or theme.

## Scenarios

```gherkin
Feature: Preview colors before applying a theme

  Rule: Only an explicit application changes the active theme

    Scenario: B1 — I select a different dark theme for preview
      Given the window uses a light theme
      When I select a different dark theme for preview
      Then the preview names the dark theme

    Scenario: B2 — I leave the preview unapplied
      Given a dark preview is open in a light window
      When I leave the preview unapplied
      Then the active theme remains light
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B1 | I select a different dark theme for preview | the preview names the dark theme |
| B2 | I leave the preview unapplied | the active theme remains light |

## Scope

The headless behavior owns the result without drawing it. The caller owns the source values.

## Laws

L1. Only an explicit application changes the active theme.

## Invariants

I1. Only an explicit application changes the active theme.
I2. Repeating an observation leaves the preview and active theme unchanged.

## Verification

Run each scenario with independent data. Compare the returned values and the original input after each action.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

## Code layout

See the [proposed plan](../plans/01-base.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).
