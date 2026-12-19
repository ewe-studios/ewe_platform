# DataTable — Base

## Context

Test the identifier (ID) sort in the delegate without a window.
Keep this test separate from the gallery. The gallery exposes sorting on Symbol, Chg, Chg% and Price.



<!-- story-kit-preview-start -->
[![Light theme. Stock table, column headers, rows and totals footer](../../../design/explorer-review/reference/light/20-datatable.jpg)](../../../design/explorer-review/reference/light/20-datatable.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Verbs (actions)

- Sort that column in descending order.

## Scope

Exercise the stated operation and compare state or geometry in a headless fixture.

## Laws

- ID 9 appears before ID 4.

## Invariants

- Each record keeps its symbol and price. Sorting twice in the same direction preserves the order.

## Scenarios

```gherkin
Rule: ID 9 appears before ID 4

  Scenario: ID 9 appears before ID 4
    Given The ID column has rows with IDs 4 and 9
    When I sort that column in descending order
    Then ID 9 appears before ID 4
```



<!-- supplemental-cases-start -->
```gherkin
Feature: Gallery checks for retained outcomes

  Rule: Horizontal scrolling preserves the complete Data Table column order

    Scenario: Scroll across the full table and return
      Given the Data Table shows horizontal overflow and I record its configured column order
      When I scroll to the right edge
      Then the complete logical column order still matches the recorded order
      And ID, Market, Name and Symbol remain fixed at the left in that order
      When I scroll back to the left edge
      Then the complete logical column order still matches the recorded order
```
<!-- supplemental-cases-end -->

## Verification

Use the [proposed plan](../plans/01-base.md) and the [source evidence](../research/01-source.md).
