# Sidebar — Base

## Context

Check the state or output without rendering a window.



<!-- story-kit-preview-start -->
[![Light theme. Company Name, Platform, Projects, Jason Lee, breadcrumb, Playground, summary cards and Recent activity](../../../design/explorer-review/reference/light/66-sidebar.jpg)](../../../design/explorer-review/reference/light/66-sidebar.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Verbs (actions)

- Open the sidebar.

## Scope

Exercise the stated operation and compare state or geometry in a headless fixture.

## Laws

- The same route is selected.

## Invariants

- The selected route retains its identity after a sidebar placement change.

## Scenarios

```gherkin
Rule: The same route is selected

  Scenario: The same route is selected
    Given A nested route is selected while the sidebar is closed
    When I open the sidebar
    Then The same route is selected
```



Keep Documentation and Tutorial across placement, mode and disclosure changes. Reject Travel and Quantum.

## Verification

[Visual criteria](../checks/04-acceptance/visuals.md)

Use the [proposed plan](../plans/01-base.md) and the [source evidence](../research/01-source.md).
