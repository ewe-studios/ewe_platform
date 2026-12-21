# Feature: Icon — Styled component

## Context

This example tracks the action name and glyph. Compare light and dark themes with the same content.

<!-- story-kit-preview-start -->
[![Six Kit Icon sections](../../../design/explorer-review/reference/light/34-icon.jpg)](../../../design/explorer-review/reference/light/34-icon.jpg)

Six Kit Icon sections. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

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

Use the [light Kit image](../../../design/explorer-review/reference/light/34-icon.jpg) and [measurements](../checks/04-acceptance/visuals.md).
Compare the 14 and 24 pixel lenses at the default size. Keep the same lens and handle proportions.
Check the primary color role separately. Use distinct foreground and primary values for the styled fixture.
The light gallery resolves both group foreground and primary to #171717. It cannot prove the contrasting color case.
The dark theme has no matching capture.
