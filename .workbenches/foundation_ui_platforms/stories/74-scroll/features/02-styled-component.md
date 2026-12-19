# Scroll — Styled component

## Context

Check the rendered layout and state.

<!-- story-kit-preview-start -->
[![scroll in the Kit gallery, 59-scrollbar with light theme](../../../design/explorer-review/reference/light/59-scrollbar.jpg)](../../../design/explorer-review/reference/light/59-scrollbar.jpg)

scroll in the Kit gallery, 59-scrollbar with light theme. See the [shared Kit page and its notes](03-story.md#kit-reference-for-this-shared-example).
<!-- story-kit-preview-end -->

## Verbs (actions)

- Scroll to the end of the vertical axis.

## Scope

Render the stated variant and compare the named visual result in both themes.

## Laws

- The final content is visible and stays within the viewport bounds.

## Invariants

- Scrolling leaves the perpendicular offset unchanged.

## Scenarios

```gherkin
Rule: The final content is visible and stays within the viewport bounds

  Scenario: The final content is visible and stays within the viewport bounds
    Given The content exceeds the viewport height
    When I scroll to the end of the vertical axis
    Then The final content is visible and stays within the viewport bounds
```

## Verification

Use the [proposed plan](../plans/02-styled-component.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)
