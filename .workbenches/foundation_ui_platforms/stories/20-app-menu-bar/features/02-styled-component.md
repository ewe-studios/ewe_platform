# Styled App Menu Bar

## Context

The themed control shows the App Menu Bar state with the active theme.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

<!-- story-kit-preview-start -->
The inventory has no Kit capture for this example. See the [Kit source and scope](../research/01-source.md#reference-images).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Styled App Menu Bar

  Rule: Edit shows the active treatment and File shows the idle treatment

    Scenario: Inspect the top-level labels
      Given the application shows an open Edit menu
      When I inspect the top-level labels
      Then Edit shows the active treatment and File shows the idle treatment
```

## Verbs (actions)

I inspect the top-level labels.

## Scope

Use the base behavior to show selected, focused or disabled states where applicable. The gallery owns its example data.

## Laws

When I inspect the top-level labels, Edit shows the active treatment and File shows the idle treatment.

## Invariants

Only the open menu label has the active treatment.

## Verification

Inspect the themed view in light and dark themes at wide and narrow widths.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/02-styled-component.md).
