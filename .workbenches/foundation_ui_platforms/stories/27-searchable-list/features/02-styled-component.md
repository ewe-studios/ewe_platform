# Styled Searchable List

## Context

The themed control shows the Searchable List state with the active theme.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

<!-- story-kit-preview-start -->
[![searchable list in the Kit gallery, 18-combobox with light theme](../../../design/explorer-review/reference/light/18-combobox.jpg)](../../../design/explorer-review/reference/light/18-combobox.jpg)

searchable list in the Kit gallery, 18-combobox with light theme. See the [shared Kit page and its notes](03-story.md#kit-reference-for-this-shared-example).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Styled Searchable List

  Rule: The group label and focused result remain readable

    Scenario: Inspect the filtered list
      Given a result group contains the focused Rust row
      When I inspect the filtered list
      Then the group label and focused result remain readable
```

## Verbs (actions)

I inspect the filtered list.

## Scope

Use the base behavior to show selected, focused or disabled states where applicable. The gallery owns its example data.

## Laws

When I inspect the filtered list, the group label and focused result remain readable.

## Invariants

A result stays associated with its displayed group.

## Verification

Inspect the themed view in light and dark themes at wide and narrow widths.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/02-styled-component.md).
