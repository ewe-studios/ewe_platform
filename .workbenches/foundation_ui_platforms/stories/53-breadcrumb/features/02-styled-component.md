# Breadcrumb — Styled component

## Context

Check the rendered layout and state.

<!-- story-kit-preview-start -->
[![Default and Interactive in Kit](../../../design/explorer-review/reference/light/08-breadcrumb.jpg)](../../../design/explorer-review/reference/light/08-breadcrumb.jpg)

Default and Interactive in Kit. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Verbs (actions)

- Render the breadcrumb at its normal width.

## Scope

Render the stated variant and compare the named visual result in both themes.

## Laws

- Separators appear between segments and Projects appears last.

## Invariants

- The last breadcrumb remains the current location when an earlier callback runs.

## Scenarios

```gherkin
Rule: Separators appear between segments and Projects appears last

  Scenario: Separators appear between segments and Projects appears last
    Given Projects is the current segment after Documents
    When I render the breadcrumb at its normal width
    Then Separators appear between segments and Projects appears last
```

## Verification

Use the [proposed plan](../plans/02-styled-component.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)

[Measured Kit layout and rejection checks](../checks/04-acceptance/visuals.md)
