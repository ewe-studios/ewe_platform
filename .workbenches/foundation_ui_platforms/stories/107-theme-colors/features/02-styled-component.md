# Feature: ThemeColors — Styled component

## Context

This example tracks the preview and active theme. Compare light and dark themes with the same content.

<!-- story-kit-preview-start -->
[![Light theme. Theme selector, Set Theme, Options, category search, Global, Primary, Secondary, Accent, Base (partial)](../../../design/explorer-review/reference/light/78-theme-colors-visual-only.jpg)](../../../design/explorer-review/reference/light/78-theme-colors-visual-only.jpg)

Light theme. Theme selector, Set Theme, Options, category search, Global, Primary, Secondary, Accent, Base (partial). See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Preview colors before applying a theme

  Rule: Preview colors stay within the sample until application

    Scenario: B3 — I compare the dark preview with the window
      Given the active window uses a light theme
      When I compare the dark preview with the window
      Then the samples use dark colors while the surrounding window stays light
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B3 | I compare the dark preview with the window | the samples use dark colors while the surrounding window stays light |

## Scope

The themed component owns visible layout and color. The base behavior owns the result.

## Laws

L1. Preview colors stay within the sample until application.

## Invariants

I1. Only an explicit application changes the active theme.
I2. Repeating an observation leaves the preview and active theme unchanged.

## Verification

Run each scenario with independent data. Compare visible content, geometry and accessible names at both widths.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

## Code layout

See the [proposed plan](../plans/02-styled-component.md) for the test and production boundaries.

## Kit comparison

Check the [measured layout and sample values](../checks/04-acceptance/visuals.md).
Preview Default Dark inside a light window. Global Background changes from `#ffffff` to `#0a0a0a`.
Keep window controls light until Set Theme. Use the preview mode for the checkerboard and label contrast.
Check both inherited dots, the active Check and the temporary copy Check separately.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).

[Kit visual references](../research/01-source.md#reference-images)
