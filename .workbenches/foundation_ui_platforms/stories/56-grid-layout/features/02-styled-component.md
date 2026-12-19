# GridLayout — Styled component

## Context

Check the rendered layout and state.

<!-- story-kit-preview-start -->
[![Light theme. Dashboard, Drag Handle](../../../design/explorer-review/reference/light/31-gridlayout.jpg)](../../../design/explorer-review/reference/light/31-gridlayout.jpg)

Light theme. Dashboard, Drag Handle. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Verbs (actions)

- Switch One column on.

## Scope

Render the stated variant and compare the named visual result in both themes.

## Laws

- All seven tiles fill one column in reading order without resize grips.

## Invariants

- Cards occupy distinct cells when collision prevention is enabled.

## Scenarios

```gherkin
Rule: All seven tiles fill one column in reading order without resize grips

  Scenario: All seven tiles fill one column in reading order without resize grips
    Given Dashboard shows seven tiles across twelve columns
    When I switch One column on
    Then All seven tiles fill one column in reading order without resize grips
```

## Verification

Use the [proposed plan](../plans/02-styled-component.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)
