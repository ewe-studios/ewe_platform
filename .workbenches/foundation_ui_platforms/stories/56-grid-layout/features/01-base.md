# GridLayout — Base

## Context

Check the state or output without rendering a window.



<!-- story-kit-preview-start -->
[![Light theme. Dashboard, Drag Handle](../../../design/explorer-review/reference/light/31-gridlayout.jpg)](../../../design/explorer-review/reference/light/31-gridlayout.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Verbs (actions)

- Drag Orders three columns right onto Visitors.

## Scope

Exercise the stated operation and compare state or geometry in a headless fixture.

## Laws

- Orders stays at column 6 and Visitors stays at column 9.

## Invariants

- Cards occupy distinct cells when collision prevention is enabled.

## Scenarios

```gherkin
Rule: Orders stays at column 6 and Visitors stays at column 9

  Scenario: Orders stays at column 6 and Visitors stays at column 9
    Given Orders and Visitors start at columns 6 and 9 in Free mode with Prevent collision on
    When I drag Orders three columns right onto Visitors
    Then Orders stays at column 6 and Visitors stays at column 9
```



## Verification

Use the [proposed plan](../plans/01-base.md) and the [source evidence](../research/01-source.md).
