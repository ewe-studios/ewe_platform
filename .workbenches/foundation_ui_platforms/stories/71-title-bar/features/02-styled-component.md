# TitleBar — Styled component

## Context

Check the rendered layout and state.

<!-- story-kit-preview-start -->
[![title bar in the Kit gallery, 01-introduction with light theme](../../../design/explorer-review/reference/light/01-introduction.jpg)](../../../design/explorer-review/reference/light/01-introduction.jpg)

title bar in the Kit gallery, 01-introduction with light theme. See the [shared Kit page and its notes](03-story.md#kit-reference-for-this-shared-example).
<!-- story-kit-preview-end -->

## Verbs (actions)

- Display the title bar with its title and controls.

## Scope

Render the stated variant and compare the named visual result in both themes.

## Laws

- The title content stays clear of the system buttons.

## Invariants

- Starting a window move preserves the title.

## Scenarios

```gherkin
Rule: The title content stays clear of the system buttons

  Scenario: The title content stays clear of the system buttons
    Given macOS paints the window buttons
    When I display the title bar with its title and controls
    Then The title content stays clear of the system buttons
```

## Verification

Use the [proposed plan](../plans/02-styled-component.md) and the [source evidence](../research/01-source.md).

[Kit visual references](../research/01-source.md#reference-images)
