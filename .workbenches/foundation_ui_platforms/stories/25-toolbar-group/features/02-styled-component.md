# Styled Toolbar Group

## Context

The themed control shows the Toolbar Group state with the active theme.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

<!-- story-kit-preview-start -->
[![toolbar group in the Kit gallery, 81-toolbar with light theme](../../../design/explorer-review/reference/light/81-toolbar.jpg)](../../../design/explorer-review/reference/light/81-toolbar.jpg)

toolbar group in the Kit gallery, 81-toolbar with light theme. See the [shared Kit page and its notes](03-story.md#kit-reference-for-this-shared-example).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Styled Toolbar Group

  Rule: Document contains New and Save and a visible gap precedes History

    Scenario: Inspect their boundaries
      Given the toolbar shows Document beside History
      When I inspect their boundaries
      Then Document contains New and Save and a visible gap precedes History
```

## Verbs (actions)

I inspect their boundaries.

## Scope

Use the base behavior to show selected, focused or disabled states where applicable. The gallery owns its example data.

## Laws

When I inspect their boundaries, Document contains New and Save and a visible gap precedes History.

## Invariants

Controls stay within their declared group boundaries.

## Verification

Inspect the themed view in light and dark themes at wide and narrow widths.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/02-styled-component.md).
