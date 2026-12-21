# Styled Context Menu

## Context

The themed control shows the Context Menu state with the active theme.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

<!-- story-kit-preview-start -->
[![context menu in the Kit gallery, 43-menu with light theme](../../../design/explorer-review/reference/light/43-menu.jpg)](../../../design/explorer-review/reference/light/43-menu.jpg)

context menu in the Kit gallery, 43-menu with light theme. See the [shared Kit page and its notes](03-story.md#kit-reference-for-this-shared-example).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Styled Context Menu

  Rule: The menu stays inside the viewport and identifies the target through its position

    Scenario: Inspect the menu and its target
      Given a context menu opens near the bottom-right edge
      When I inspect the menu and its target
      Then the menu stays inside the viewport and identifies the target through its position
```

## Verbs (actions)

I inspect the menu and its target.

## Scope

Use the base behavior to show selected, focused or disabled states where applicable. The gallery owns its example data.

## Laws

When I inspect the menu and its target, the menu stays inside the viewport and identifies the target through its position.

## Invariants

The open surface stays inside the available viewport.

## Verification

Inspect the themed view in light and dark themes at wide and narrow widths.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/02-styled-component.md).
