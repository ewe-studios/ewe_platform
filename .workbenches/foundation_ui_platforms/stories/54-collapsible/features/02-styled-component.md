# Collapsible — Styled component

## Context

Check the rendered layout and state.

<!-- story-kit-preview-start -->
[![Light theme. Basic, Row trigger, Bottom trigger, Settings, Row actions](../../../design/explorer-review/reference/light/16-collapsible.jpg)](../../../design/explorer-review/reference/light/16-collapsible.jpg)

Light theme. Basic, Row trigger, Bottom trigger, Settings, Row actions. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Verbs (actions)

- Expand the row.

## Scope

Render the stated variant and compare the named visual result in both themes.

## Laws

- The answer appears below the question and ChevronRight changes to ChevronDown.

## Invariants

- The question stays visible when the answer closes.

## Scenarios

```gherkin
Rule: The answer appears below the question and ChevronRight changes to ChevronDown

  Scenario: The answer appears below the question and ChevronRight changes to ChevronDown
    Given The password question is closed
    When I click the question text away from the arrow
    Then The answer appears below the question and ChevronRight changes to ChevronDown
```

## Verification

Use the [proposed plan](../plans/02-styled-component.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)
