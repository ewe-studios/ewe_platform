# Breadcrumb — Base

## Context

Check the state or output without rendering a window.



<!-- story-kit-preview-start -->
[![Default and Interactive in Kit](../../../design/explorer-review/reference/light/08-breadcrumb.jpg)](../../../design/explorer-review/reference/light/08-breadcrumb.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Verbs (actions)

- Activate Documents with its callback configured.

## Scope

Exercise the stated operation and compare state or geometry in a headless fixture.

## Laws

- The callback receives Documents once.

## Invariants

- The last breadcrumb remains the current location when an earlier callback runs.

## Scenarios

```gherkin
Rule: The callback receives Documents once

  Scenario: The callback receives Documents once
    Given The path has Home, Documents and Projects
    When I activate Documents with its callback configured
    Then The callback receives Documents once
```



## Verification

Use the [proposed plan](../plans/01-base.md) and the [source evidence](../research/01-source.md).
