# Scrollbar — Styled component

## Context

Check the rendered layout and state.

<!-- story-kit-preview-start -->
[![Light theme. Options and the scrollable Item list](../../../design/explorer-review/reference/light/59-scrollbar.jpg)](../../../design/explorer-review/reference/light/59-scrollbar.jpg)

Light theme. Options and the scrollable Item list. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Verbs (actions)

- Display the matching thumb on each axis.

## Scope

Render the stated variant and compare the named visual result in both themes.

## Laws

- Each thumb appears on its own track and represents its own offset.

## Invariants

- Moving one thumb preserves the offset on the other axis.

## Scenarios

```gherkin
Rule: Each thumb appears on its own track and represents its own offset

  Scenario: Each thumb appears on its own track and represents its own offset
    Given A two-axis view has overflowing content
    When I display the matching thumb on each axis
    Then Each thumb appears on its own track and represents its own offset
```

<a id="scenario-reference-1"></a>

### Verification – Placement changes the edges without moving the content

```gherkin
Rule: Placement changes the edges without moving the content

  Scenario: Change only the vertical edge
    Given I scroll Wide with TopLeft selected
    When I select TopRight
    Then the vertical track moves right and the horizontal track stays at the top
    And the same row stays at the same position
```

## Verification

Use the [proposed plan](../plans/02-styled-component.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)

Use the [frame and track measurements](../checks/04-acceptance/visuals.md#list-and-tracks).

[See the scenarios for Placement changes the edges without moving the content](#scenario-reference-1).
