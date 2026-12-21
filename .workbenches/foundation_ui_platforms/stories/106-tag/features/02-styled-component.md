# Feature: Tag — Styled component

## Context

This example tracks the status meaning and label. Compare light and dark themes with the same content.
Both Danger tags have a one pixel danger border. The outline uses transparent fill and danger text.
The filled tag uses danger fill and the theme foreground for Danger.

[Tag measurements and visual checks](../checks/04-acceptance/visuals.md)

<!-- story-kit-preview-start -->
[![Light theme. Default, Outline, Rounded, Square, Colors](../../../design/explorer-review/reference/light/76-tag.jpg)](../../../design/explorer-review/reference/light/76-tag.jpg)

Light theme. Default, Outline, Rounded, Square, Colors. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Recognize a status across tag styles

  Rule: The outline changes the edge without replacing the label

    Scenario: B3 — I compare the filled and outlined Danger tags
      Given both Danger styles are present
      When I compare the filled and outlined Danger tags
      Then both show Danger and only the outlined example uses an outline style
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B3 | I compare the filled and outlined Danger tags | both show Danger and only the outlined example uses an outline style |

## Scope

The themed component owns visible layout and color. The base behavior owns the result.

## Laws

L1. The outline changes the edge without replacing the label.

## Invariants

I1. A style change preserves the status meaning.
I2. Repeating an observation leaves the status meaning and label unchanged.

## Verification

Run each scenario with independent data. Compare visible content, geometry and accessible names at both widths.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

## Code layout

See the [proposed plan](../plans/02-styled-component.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).

[Kit visual references](../research/01-source.md#reference-images)
