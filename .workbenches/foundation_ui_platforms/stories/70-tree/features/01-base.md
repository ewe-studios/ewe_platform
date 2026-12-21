# Tree — Base

## Context

Check the state or output without rendering a window.



<!-- story-kit-preview-start -->
[![Light theme. Select Item and File tree](../../../design/explorer-review/reference/light/83-tree.jpg)](../../../design/explorer-review/reference/light/83-tree.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Verbs (actions)

- Select the child.

## Scope

Exercise the stated operation and compare state or geometry in a headless fixture.

## Laws

- The child becomes selected and the parent stays expanded.

## Invariants

- The child keeps its parent and depth after selection.

## Scenarios

```gherkin
Rule: The child becomes selected and the parent stays expanded

  Scenario: The child becomes selected and the parent stays expanded
    Given A folder has one child and is expanded
    When I select the child
    Then The child becomes selected and the parent stays expanded
```



<a id="scenario-reference-1"></a>

### Browser example – Keep the displayed parent and full path separate

```gherkin
Rule: Keep the displayed parent and full path separate

Scenario: Select a nested file
  Given src at index 3 shows tree.rs and mod.rs
  When I select mod.rs
  Then only mod.rs at index 5 is selected
  And src remains expanded at depth 3
  And mod.rs stays at depth 4 with path gpui-component/crates/component/src/list/mod.rs
  And no list folder appears
```

## Browser example

[See the scenarios for Keep the displayed parent and full path separate](#scenario-reference-1).

## Verification

Use the [proposed plan](../plans/01-base.md) and the [source evidence](../research/01-source.md).
