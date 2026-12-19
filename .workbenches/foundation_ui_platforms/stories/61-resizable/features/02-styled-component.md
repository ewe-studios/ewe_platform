# Resizable — Styled component

## Context

Check the rendered layout and state.

<!-- story-kit-preview-start -->
[![Light theme. Nested Panels, Growing Panel](../../../design/explorer-review/reference/light/57-resizable.jpg)](../../../design/explorer-review/reference/light/57-resizable.jpg)

Light theme. Nested Panels, Growing Panel. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Verbs (actions)

- Drag the divider to the right.

## Scope

Render the stated variant and compare the named visual result in both themes.

## Laws

- The left pane grows and the right pane shrinks.

## Invariants

- The divider preserves each pane’s configured minimum.

## Scenarios

```gherkin
Rule: The left pane grows and the right pane shrinks

  Scenario: The left pane grows and the right pane shrinks
    Given Left 2 starts at 200 pixels beside Right (Grow)
    When I drag the divider 70 pixels to the right
    Then Left 2 measures 270 pixels and Right (Grow) loses 70 pixels
    And the frame stays 400 pixels high
```

## Verification

Use the [proposed plan](../plans/02-styled-component.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)
