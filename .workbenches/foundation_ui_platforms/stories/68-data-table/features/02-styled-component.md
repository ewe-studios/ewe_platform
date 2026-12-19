# DataTable — Styled component

## Context

Check the [measured Kit layout](../checks/04-acceptance/visuals.md) in both themes.
Keep ID, Market, Name and Symbol on the left. Keep Price on the right.
Start without stripes. Enable Striped Rows and compare three consecutive backgrounds.

<!-- story-kit-preview-start -->
[![Light theme. Stock table, column headers, rows and totals footer](../../../design/explorer-review/reference/light/20-datatable.jpg)](../../../design/explorer-review/reference/light/20-datatable.jpg)

Light theme. Stock table, column headers, rows and totals footer. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Verbs (actions)

- Scroll the center columns horizontally.

## Scope

Render the stated variant and compare the named visual result in both themes.

## Laws

- The pinned columns stay visible and each stripe still follows its row.

## Invariants

- Scrolling moves Volume. It leaves the fixed edges, row heights, values and column order unchanged.

## Scenarios

```gherkin
Rule: The pinned columns stay visible and each stripe still follows its row

  Scenario: The pinned columns stay visible and each stripe still follows its row
    Given A table has pinned columns and striped body rows
    When I scroll the center columns horizontally
    Then The pinned columns stay visible and each stripe still follows its row
```

## Verification

Use the [proposed plan](../plans/02-styled-component.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)
