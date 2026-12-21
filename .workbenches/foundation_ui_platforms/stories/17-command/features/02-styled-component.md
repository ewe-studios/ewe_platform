# Styled Command

## Context

The themed control shows the Command state with the active theme.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

<!-- story-kit-preview-start -->
[![Light theme. Inline, Dialog, Quick actions, Scrollable](../../../design/explorer-review/reference/light/19-command.jpg)](../../../design/explorer-review/reference/light/19-command.jpg)

Light theme. Inline, Dialog, Quick actions, Scrollable. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Styled Command

  Rule: Calendar shows visible focus and Calculator shows the disabled treatment

    Scenario: Focus Calendar
      Given the command list shows Calendar and disabled Calculator
      When I focus Calendar
      Then Calendar shows visible focus and Calculator shows the disabled treatment
```

<a id="scenario-reference-1"></a>

### Layout examples – Compare the two light captures

```gherkin
Feature: Compare the two light captures
  Rule: Each palette keeps its own layout
    Scenario: Compare the embedded palettes
      Given the page has room for the full examples
      When I compare Inline, Quick actions, Scrollable and Variable-height rows
      Then each palette is 380 pixels wide
      And only Quick actions omits the search field
      And the Scrollable list has a height limit of 220 pixels

    Scenario: Narrow stock results
      Given Search Stocks shows five Popular quotes
      When I search for zzz
      Then the palette keeps its 320 pixel height
      And a Search icon appears above No stock found.
```

## Verbs (actions)

I focus Calendar.

## Scope

Use the base behavior to show selected, focused or disabled states where applicable. The gallery owns its example data.

## Laws

When I focus Calendar, Calendar shows visible focus and Calculator shows the disabled treatment.

## Invariants

Disabled, focused and ordinary results have distinct treatments.

## Verification

Inspect the themed view in light and dark themes at wide and narrow widths.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/02-styled-component.md).

## Layout examples

[See the scenarios for Compare the two light captures](#scenario-reference-1).

[First view](../../../design/explorer-review/reference/light/19-command.jpg) · [Lower sections](../../../design/explorer-review/reference/light/19-command-page2.jpg)
