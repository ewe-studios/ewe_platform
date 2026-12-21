# Styled Button

## Context

The themed control shows the Button state with the active theme.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

<!-- story-kit-preview-start -->
[![Kit icon-only commands below the selection group](../../../design/explorer-review/reference/light/10-button-page2.jpg)](../../../design/explorer-review/reference/light/10-button-page2.jpg)

Kit icon-only commands below the selection group. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Styled Button

  Rule: The shadow disappears until I release the pointer

    Scenario: Hold the pointer down on Press me
      Given the shadowed Press me example has focus
      When I hold the pointer down on Press me
      Then the shadow disappears until I release the pointer
```

## Verbs (actions)

I hold the pointer down on Press me.

## Scope

Use the base behavior to show selected, focused or disabled states where applicable. The gallery owns its example data.

## Laws

When I hold the pointer down on Press me, the shadow disappears until I release the pointer.

## Invariants

Pressing the example cannot remove its accessible name. Release restores its small shadow.
At Medium, Compact reduces horizontal padding on Default. Press me keeps its width.

## Verification

Inspect the themed view in light and dark themes at wide and narrow widths.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/02-styled-component.md).

## Kit captures

- [Light top](../../../design/explorer-review/reference/light/10-button.jpg)
- [Light continuation](../../../design/explorer-review/reference/light/10-button-page2.jpg)
- [Dark top](../../../design/explorer-review/reference/dark/10-button.jpg)
