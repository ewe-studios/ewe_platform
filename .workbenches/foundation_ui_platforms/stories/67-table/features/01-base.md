# Table — Base

## Context

Check the state or output without rendering a window.



<!-- story-kit-preview-start -->
[![Light theme. Default, Bordered](../../../design/explorer-review/reference/light/74-table.jpg)](../../../design/explorer-review/reference/light/74-table.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Verbs (actions)

- Lay out the header and body.

## Scope

Exercise the stated operation and compare state or geometry in a headless fixture.

## Laws

- INV001 keeps Paid and Credit Card in the two cells under Status.

## Invariants

- Each invoice value remains in its original column.

## Scenarios

```gherkin
Rule: INV001 keeps Paid and Credit Card in the two cells under Status

  Scenario: INV001 keeps Paid and Credit Card in the two cells under Status
    Given In Default, the Status header spans status and payment method
    When I lay out the header and body
    Then INV001 keeps Paid and Credit Card in the two cells under Status
```



<a id="scenario-reference-1"></a>

### Verification – Resolve the two grids independently

```gherkin
Rule: Resolve the two grids independently

  Scenario: Resolve the two grids independently
    Given Default contains five cells per invoice and Bordered contains four
    When I map each heading to its cells
    Then Default uses spans 1, 2, 1, 1 and footer spans 3, 2
    And Bordered uses four single headings and no footer
    And Bordered excludes INV007 and all status cells
```

## Verification

Use the [proposed plan](../plans/01-base.md) and the [source evidence](../research/01-source.md).

[See the scenarios for Resolve the two grids independently](#scenario-reference-1).
