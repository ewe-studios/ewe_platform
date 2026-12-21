# AlertDialog — Styled component

## Context

The themed view presents the pending decision and its allowed actions. These scenarios describe proposed Foundation outcomes.

<!-- story-kit-preview-start -->
[![Light theme. Default, Imperative API, Icon, Destructive, Without title, Custom footer, Custom content, Keyboard heading and description](../../../design/explorer-review/reference/light/04-alertdialog.jpg)](../../../design/explorer-review/reference/light/04-alertdialog.jpg)

Light theme. Default, Imperative API, Icon, Destructive, Without title, Custom footer, Custom content, Keyboard heading and description. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Actions

The discard confirmation is open. I inspect the Discard Draft footer. Check that Discard uses the danger style and Cancel has an outline.

## Scope

The theme controls appearance, layout and accessible names. Base retains the action rules.

## Laws

- L1. I inspect the Discard Draft footer. Discard uses the danger style and Cancel has an outline.
- L2. When I open Continue without Title, the body remains readable without an empty heading.

## Invariants

- I1. A blocked choice never commits the destructive action.

## Scenarios

```gherkin
Feature: AlertDialog — Styled component
  Rule: A blocked choice never commits the destructive action
    Scenario: Keep control of a destructive choice
      Given the discard confirmation is open
      When I inspect the Discard Draft footer
      Then Discard uses the danger style and Cancel has an outline

    Scenario: The confirmation has no title
      Given the confirmation has no title
      When I open Continue without Title
      Then the body remains readable without an empty heading
```

## Verification

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/02-styled-component.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[Kit visual references](../research/01-source.md#reference-images)

## Reference comparison

[Section measurements and open states](../checks/04-acceptance/visuals.md) · [Local Kit image](../../../design/explorer-review/reference/light/04-alertdialog.jpg)

Check the red information symbol beside Delete File and the centered warning triangle above the permission title.
Compare the equal account and update columns, stacked permission actions and single full-width Sign in.
