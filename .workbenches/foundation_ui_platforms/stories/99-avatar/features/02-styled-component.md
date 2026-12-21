# Feature: Avatar — Styled component

## Context

This example tracks the portrait and fallback. Compare light and dark themes with the same content.

<!-- story-kit-preview-start -->
[![Light theme. Image, Fallback, Group, Custom shape, Custom style](../../../design/explorer-review/reference/light/06-avatar.jpg)](../../../design/explorer-review/reference/light/06-avatar.jpg)

Light theme. Image, Fallback, Group, Custom shape, Custom style. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Recognize a person without a portrait

  Rule: Explicit portrait sizes override the shared size

    Scenario: B3 — I compare the custom shape and custom style
      Given the custom portraits use explicit sizes
      When I compare the custom shape and custom style
      Then both portraits measure 100 pixels and only the custom style has a three-pixel border
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B3 | I compare the custom shape and custom style | both portraits measure 100 pixels and only the custom style has a three-pixel border |

## Scope

The themed component owns visible layout and color. The base behavior owns the result.

## Laws

L1. Explicit portrait sizes override the shared size.

## Invariants

I1. An available portrait takes priority over initials.
I2. Repeating an observation leaves the portrait and fallback unchanged.

## Verification

Run each scenario with independent data. Compare visible content, geometry and accessible names at both widths.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

## Code layout

See the [proposed plan](../plans/02-styled-component.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).

[Kit visual references](../research/01-source.md#reference-images)

## Fixed examples

[Custom shape](../checks/04-acceptance/visuals.md#custom-shape) keeps portrait 5518 and four 20-pixel corners.
[Custom style](../checks/04-acceptance/visuals.md#custom-style) keeps circular portrait 20092316, a foreground border and a small shadow.
