# Styled Toggle Group

## Context

The themed control shows the Toggle Group state with the active theme.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

<!-- story-kit-preview-start -->
[![toggle group in the Kit gallery, 80-toggle with light theme](../../../design/explorer-review/reference/light/80-toggle.jpg)](../../../design/explorer-review/reference/light/80-toggle.jpg)

toggle group in the Kit gallery, 80-toggle with light theme. See the [shared Kit page and its notes](03-story.md#kit-reference-for-this-shared-example).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Styled Toggle Group

  Rule: Italic keeps its pressed treatment and the joined edges stay aligned

    Scenario: Clear Bold
      Given Bold and Italic are pressed in the joined format group
      When I clear Bold
      Then Italic keeps its pressed treatment and the joined edges stay aligned
```

## Verbs (actions)

I clear Bold.

## Scope

Use the base behavior to show selected, focused or disabled states where applicable. The gallery owns its example data.

## Laws

When I clear Bold, Italic keeps its pressed treatment and the joined edges stay aligned.

## Invariants

Formatting members retain distinct pressed states within the joined outline.

## Verification

Inspect the themed view in light and dark themes at wide and narrow widths.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/02-styled-component.md).
