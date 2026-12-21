# Tree — Styled component

## Context

Check the rendered layout and state.

<!-- story-kit-preview-start -->
[![Light theme. Select Item and File tree](../../../design/explorer-review/reference/light/83-tree.jpg)](../../../design/explorer-review/reference/light/83-tree.jpg)

Light theme. Select Item and File tree. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Verbs (actions)

- Select the file.

## Scope

Render the stated variant and compare the named visual result in both themes.

## Laws

- The file has the selection mark and remains indented below its parent.

## Invariants

- The child keeps its parent and depth after selection.

## Scenarios

```gherkin
Rule: The file has the selection mark and remains indented below its parent

  Scenario: The file has the selection mark and remains indented below its parent
    Given A file appears beneath an expanded folder
    When I select the file
    Then The file has the selection mark and remains indented below its parent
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

Use the [proposed plan](../plans/02-styled-component.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)
