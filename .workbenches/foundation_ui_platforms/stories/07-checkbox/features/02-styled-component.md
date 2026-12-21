# Styled Checkbox

## Context

The themed control shows the Checkbox state with the active theme.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

<!-- story-kit-preview-start -->
[![Light theme. Default, Without label, Indeterminate, Disabled, Labels](../../../design/explorer-review/reference/light/14-checkbox.jpg)](../../../design/explorer-review/reference/light/14-checkbox.jpg)

Light theme. Default, Without label, Indeterminate, Disabled, Labels. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Styled Checkbox

  Rule: It shows a mixed mark distinct from the check mark

    Scenario: Inspect the All files indicator
      Given only one file is selected
      When I inspect the All files indicator
      Then it shows a mixed mark distinct from the check mark
      And All files shows Minus and README.md shows Check
      And Cargo.toml and main.rs have empty squares

    Scenario: Keep disabled values visible
      Given Checked and Unchecked share a row
      When I try each disabled option
      Then Checked keeps its muted Check and Unchecked keeps its empty square
```

## Verbs (actions)

I inspect the All files indicator.

## Scope

Use the base behavior to show selected, focused or disabled states where applicable. The gallery owns its example data.

## Laws

When I inspect the All files indicator, it shows a mixed mark distinct from the check mark.

## Invariants

The mixed mark differs from the checked mark.

## Verification

Inspect the themed view in light and dark themes at wide and narrow widths.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/02-styled-component.md).

[Section measurements and image comparisons](../checks/04-acceptance/visuals.md)
