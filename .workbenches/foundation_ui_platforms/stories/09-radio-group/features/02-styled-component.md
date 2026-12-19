# Styled Radio Group

## Context

The themed control shows the Radio Group state with the active theme.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

<!-- story-kit-preview-start -->
[![radio group in the Kit gallery, 55-radio with light theme](../../../design/explorer-review/reference/light/55-radio.jpg)](../../../design/explorer-review/reference/light/55-radio.jpg)

radio group in the Kit gallery, 55-radio with light theme. See the [shared Kit page and its notes](03-story.md#kit-reference-for-this-shared-example).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Styled Radio Group

  Rule: The options follow their declared orientations and each selected option shows a dot

    Scenario: Compare the two groups
      Given delivery uses a vertical group and billing uses a horizontal group
      When I compare the two groups
      Then the options follow their declared orientations and each selected option shows a dot
```

## Verbs (actions)

I compare the two groups.

## Scope

Use the base behavior to show selected, focused or disabled states where applicable. The gallery owns its example data.

## Laws

When I compare the two groups, the options follow their declared orientations and each selected option shows a dot.

## Invariants

Orientation changes the order of placement and preserves selection.

## Verification

Inspect the themed view in light and dark themes at wide and narrow widths.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/02-styled-component.md).
