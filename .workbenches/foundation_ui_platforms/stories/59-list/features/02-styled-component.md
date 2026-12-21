# List — Styled component

## Context

Check the rendered layout and state.

<!-- story-kit-preview-start -->
[![Light theme. GoTo and Options, Search, industry section headers, company rows and totals](../../../design/explorer-review/reference/light/41-list.jpg)](../../../design/explorer-review/reference/light/41-list.jpg)

Light theme. GoTo and Options, Search, industry section headers, company rows and totals. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Verbs (actions)

- Display the section.

## Scope

Render the stated variant and compare the named visual result in both themes.

## Laws

- The row shows selection and the title stays above the row.

## Invariants

- Selection identifies a record independently of the viewport offset.

## Scenarios

```gherkin
Rule: The row shows selection and the title stays above the row

  Scenario: The row shows selection and the title stays above the row
    Given A list section has a title and a selected row
    When I display the section
    Then The row shows selection and the title stays above the row
```

<a id="scenario-reference-1"></a>

### Verification – Preserve row identity and layout

```gherkin
Rule: Preserve row identity and layout

Scenario: Separate the price and change
  Given the two Staffing and Recruiting companies
  When I read their quotes
  Then 951.77 precedes red -11.12%
  And 66.80 precedes green 31.78%
  And both rows use the same two 65-pixel column positions
```

## Verification

Use the [proposed plan](../plans/02-styled-component.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)

[See the scenarios for Preserve row identity and layout](#scenario-reference-1).

[Light reference and section measurements](../checks/04-acceptance/visuals.md)
