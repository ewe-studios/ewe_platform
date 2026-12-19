# Feature: Shell — Styled component

## Context

This example tracks the feed and board snapshots. Compare light and dark themes with the same content.

<!-- story-kit-preview-start -->
[![Light theme. Rust, JavaScript · gpui-shell, Render frequency, Native motion · gpui-shell, Where the boundary is (partial)](../../../design/explorer-review/reference/light/63-shell-visual-only.jpg)](../../../design/explorer-review/reference/light/63-shell-visual-only.jpg)

Light theme. Rust, JavaScript · gpui-shell, Render frequency, Native motion · gpui-shell, Where the boundary is (partial). See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Compare live and paused prices

  Rule: Both boards use the same column meanings

    Scenario: B3 — I compare the two boards
      Given the two quote boards are visible
      When I compare the two boards
      Then both align prices under Last and changes under Change
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B3 | I compare the two boards | both align prices under Last and changes under Change |

## Scope

The themed component owns visible layout and color. The base behavior owns the result.

## Laws

L1. Both boards use the same column meanings.

## Invariants

I1. A feed choice replaces the previous choice.
I2. Reading a paused board preserves its frozen prices until the board resumes.

## Verification

Run each scenario with independent data. Compare visible content, geometry and accessible names at both widths.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

## Code layout

See the [proposed plan](../plans/02-styled-component.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).

[Kit visual references](../research/01-source.md#reference-images)

## Board comparison

Use [Kit measurements](../checks/04-acceptance/visuals.md) for both boards. Change shows only a signed percentage.
Compare the color against the unrounded difference from opening price. At tick one Meta shows +0.00% in green.
