# EditorDiff · Themed component

## Context

The themed EditorDiff presents the state the base feature supplies. The [source record](../research/01-source.md) lists the visual references.

<!-- story-kit-preview-start -->
[![Light theme. Options, Original and Modified editor_preview.rs with center-facing gutters](../../../design/explorer-review/reference/light/27-editor-diff.jpg)](../../../design/explorer-review/reference/light/27-editor-diff.jpg)

Light theme. Options, Original and Modified editor_preview.rs with center-facing gutters. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: EditorDiff Themed component

  Rule: The user can preserve source when changing gutters

    Scenario: Preserve source when changing gutters
      Given both panes show line 10 with Facing center active
      And both panes are unfolded with Find closed
      When I choose Both on left
      Then Original moves its numbers, minus signs and fold controls to the left
      And its vertical scrollbar moves to the right
      And Modified keeps its gutter on the left and its vertical scrollbar on the right
      And line 10 stays level with 72 in Original and 84 in Modified

  Rule: Order gutter columns from the text outward

    Scenario: Reverse the symbol order
      Given Facing center is checked and Icons before line numbers is clear
      When I enable Icons before line numbers
      Then Original shows text, minus and number on line 10
      And Modified shows number, plus and text on line 10

    Scenario: Restore the outer symbols
      Given both gutters are on the left and Icons before line numbers is checked
      When I clear Icons before line numbers
      Then each changed row shows its symbol, number and text from left to right
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Preserve source when changing gutters | Original moves its gutter and vertical scrollbar to opposite sides. Modified keeps its layout. Both documents keep their text. |

## Scope

Own the appearance and accessibility needed to preserve source when changing gutters. The base contract owns value changes and effects.

## Laws

L1. Gutter layout changes leave both source values intact.

## Invariants

I1. The two source buffers remain distinct.

## Verification

Render the case with the configured theme. Compare the output and inspect the accessibility tree where the case specifies it. See the [proposed plan](../plans/02-styled-component.md).

[Kit visual references](../research/01-source.md#reference-images)
