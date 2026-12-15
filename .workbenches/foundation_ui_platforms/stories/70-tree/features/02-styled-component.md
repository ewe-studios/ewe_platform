# Tree — Styled component

## Context

Check the rendered layout and state.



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



## Verification

Use the [proposed plan](../plans/02-styled-component.md) and the [source evidence](../research/01-source.md).

- [Reference image 83-tree](../../../design/explorer-review/reference/light/83-tree.jpg)
