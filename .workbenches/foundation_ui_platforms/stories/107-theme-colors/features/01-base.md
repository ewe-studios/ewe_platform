# Feature: ThemeColors — Base

## Context

This example tracks the preview and active theme. Observe the result without a window or theme.

<!-- story-kit-preview-start -->
[![Light theme. Theme selector, Set Theme, Options, category search, Global, Primary, Secondary, Accent, Base (partial)](../../../design/explorer-review/reference/light/78-theme-colors-visual-only.jpg)](../../../design/explorer-review/reference/light/78-theme-colors-visual-only.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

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

## Kit comparison

Keep the active theme independent of the preview. Confirming another preview clears the value filter and keeps Search.
Filter by rounded eight-bit red, green, blue and alpha channels before text search.
This comparison includes inherited matches even when Inherited Colors is clear.
Otherwise hide inherited entries unless requested. Drop empty categories.
Trim Search and ignore case. Match category or entry substrings, or a hexadecimal prefix with one optional leading hash.
Display lowercase channel bytes by truncation. Include alpha only below full opacity.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).
