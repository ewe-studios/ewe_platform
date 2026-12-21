# Feature: Welcome — Base

## Context

This example tracks the introduction and selection. Observe the result without a window or theme.

<!-- story-kit-preview-start -->
[![Light theme. GPUI Kit, English and Chinese links, documentation, dependency tree, Features through Code Editor](../../../design/explorer-review/reference/light/01-introduction.jpg)](../../../design/explorer-review/reference/light/01-introduction.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Read the introduction

  Rule: One introduction serves repeated requests

    Scenario: B1 — I open Introduction again
      Given the introduction is open
      When I open Introduction again
      Then one introduction stays open

    Scenario: B2 — I return to the same panel
      Given one Introduction panel is already open
      When I return to the same panel
      Then no duplicate page appears
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B1 | I open Introduction again | one introduction stays open |
| B2 | I return to the same panel | no duplicate page appears |

## Scope

The headless behavior owns the result without drawing it. The caller owns the source values.

## Laws

L1. One introduction serves repeated requests.

## Invariants

I1. One introduction serves repeated requests.
I2. Repeating an observation leaves the introduction and selection unchanged.

## Verification

Run each scenario with independent data. Compare the returned values and the original input after each action.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

## Code layout

See the [proposed plan](../plans/01-base.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).

Repeat the same route request and return from the gallery. Count one article. Reject a second opening sentence.
