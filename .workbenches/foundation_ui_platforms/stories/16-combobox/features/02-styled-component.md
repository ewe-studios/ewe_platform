# Styled Combobox

## Context

The themed control shows the Combobox state with the active theme.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

<!-- story-kit-preview-start -->
[![Light theme. Default, Multiple, Groups, Disabled items, Icons, Check icon, Footer, Custom trigger](../../../design/explorer-review/reference/light/18-combobox.jpg)](../../../design/explorer-review/reference/light/18-combobox.jpg)

Light theme. Default, Multiple, Groups, Disabled items, Icons, Check icon, Footer, Custom trigger. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Styled Combobox

  Rule: The chip remains readable and the result has a visible focus treatment

    Scenario: Move focus to a visible result
      Given the framework chooser contains a selected chip and an open list
      When I move focus to a visible result
      Then the chip remains readable and the result has a visible focus treatment
```

<a id="scenario-reference-1"></a>

### Gallery verification – Selection marks

```gherkin
Feature: Selection marks
  Rule: Only the selected framework has the custom mark

    Scenario: Distinguish the custom mark
      Given I select Remix in Check icon
      When I reopen the list
      Then only Remix shows CircleCheck
```

## Verbs (actions)

I move focus to a visible result.

## Scope

Use the base behavior to show selected, focused or disabled states where applicable. The gallery owns its example data.

## Laws

When I move focus to a visible result, the chip remains readable and the result has a visible focus treatment.

## Invariants

A selected chip stays distinct from a focused result.

## Verification

Inspect the themed view in light and dark themes at wide and narrow widths.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/02-styled-component.md).

## Gallery verification


[See the scenarios for Selection marks](#scenario-reference-1).

[Cases](03-story.md#scenarios) · [Kit images and dimensions](../checks/04-acceptance/visuals.md)
