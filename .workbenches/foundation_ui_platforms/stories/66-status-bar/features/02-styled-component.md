# StatusBar — Styled component

## Context

Check the rendered layout and state.

<!-- story-kit-preview-start -->
[![Light theme. Editor, Application, Alignment](../../../design/explorer-review/reference/light/71-statusbar.jpg)](../../../design/explorer-review/reference/light/71-statusbar.jpg)

Light theme. Editor, Application, Alignment. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Verbs (actions)

- Render the status bar.

## Scope

Render the stated variant and compare the named visual result in both themes.

## Laws

- The main branch and UTF-8 appear in their assigned regions.

## Invariants

- Start and end items remain in their assigned regions.

## Scenarios

```gherkin
Rule: The main branch and UTF-8 appear in their assigned regions

  Scenario: The main branch and UTF-8 appear in their assigned regions
    Given Editor has a branch at the start and encoding at the end
    When I render the status bar
    Then The main branch and UTF-8 appear in their assigned regions
```

<a id="scenario-reference-1"></a>

### Layout checks – Progress stays between the pinned groups

```gherkin
Rule: Progress stays between the pinned groups

  Scenario: Keep the center clear of both ends
    Given Application shows Connected and All changes saved beside Bell and 3
    When I render the bar at 760 logical pixels
    Then the 45 percent ring and Syncing… share the available middle space
    And neither group overlaps the progress display
```

## Verification

Use the [proposed plan](../plans/02-styled-component.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)

## Layout checks

Use the [Kit measurements](../checks/04-acceptance/visuals.md) for the seven strips.
Compare the light image and check theme roles separately in dark mode.

[See the scenarios for Progress stays between the pinned groups](#scenario-reference-1).
