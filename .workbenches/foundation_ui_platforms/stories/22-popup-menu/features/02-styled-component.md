# Styled Popup Menu

## Context

The themed control shows the Popup Menu state with the active theme.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

<!-- story-kit-preview-start -->
[![popup menu in the Kit gallery, 43-menu with light theme](../../../design/explorer-review/reference/light/43-menu.jpg)](../../../design/explorer-review/reference/light/43-menu.jpg)

popup menu in the Kit gallery, 43-menu with light theme. See the [shared Kit page and its notes](03-story.md#kit-reference-for-this-shared-example).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Styled Popup Menu

  Rule: The row has a visible highlight and its text stays readable

    Scenario: Inspect the focused row
      Given Rename has the keyboard focus in the popup
      When I inspect the focused row
      Then the row has a visible highlight and its text stays readable
```

## Verbs (actions)

I inspect the focused row.

## Scope

Use the base behavior to show selected, focused or disabled states where applicable. The gallery owns its example data.

## Laws

When I inspect the focused row, the row has a visible highlight and its text stays readable.

## Invariants

The focused row remains legible against its highlight.

## Verification

Inspect the themed view in light and dark themes at wide and narrow widths.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/02-styled-component.md).
