# Feature: Welcome — Styled component

## Context

This example tracks the introduction and selection. Compare light and dark themes with the same content.

<!-- story-kit-preview-start -->
[![Light theme. GPUI Kit, English and Chinese links, documentation, dependency tree, Features through Code Editor](../../../design/explorer-review/reference/light/01-introduction.jpg)](../../../design/explorer-review/reference/light/01-introduction.jpg)

Light theme. GPUI Kit, English and Chinese links, documentation, dependency tree, Features through Code Editor. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Read the introduction

  Rule: Scrolling preserves selectable text

    Scenario: B3 — I select a paragraph and scroll
      Given the introduction fills more than one screen
      When I select a paragraph and scroll
      Then the text remains selectable in the formatted document
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B3 | I select a paragraph and scroll | the text remains selectable in the formatted document |

## Scope

The themed component owns visible layout and color. The base behavior owns the result.

## Laws

L1. Scrolling preserves selectable text.

## Invariants

I1. One introduction serves repeated requests.
I2. Repeating an observation leaves the introduction and selection unchanged.

## Verification

Run each scenario with independent data. Compare visible content, geometry and accessible names at both widths.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

## Code layout

See the [proposed plan](../plans/02-styled-component.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).

[Kit visual references](../research/01-source.md#reference-images)

[Measured layout](../checks/04-acceptance/visuals.md) defines the light reference.
Compare the exact copied passage in cases 3 and 8. Reject adjacent text and the previous selection.
