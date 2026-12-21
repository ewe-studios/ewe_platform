# RevealTabFocus — Styled component

## Context

Check the rendered layout and state.

<!-- story-kit-preview-start -->
[![Light theme. Nested scroll areas](../../../design/explorer-review/reference/light/58-reveal-tab-focus.jpg)](../../../design/explorer-review/reference/light/58-reveal-tab-focus.jpg)

Light theme. Nested scroll areas. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Verbs (actions)

- Press Shift+Tab to reach a clipped Field 8.

## Scope

Use the [Kit geometry](../checks/04-acceptance/visuals.md). Only the light theme has a reference capture.

## Laws

- Field 8 appears with focus inside both scroll areas.

## Invariants

- Revealing a field preserves keyboard focus on that field.

## Scenarios

```gherkin
Rule: Field 8 appears with focus inside both scroll areas

  Scenario: Field 8 appears with focus inside both scroll areas
    Given Field 9 has focus and the inner viewport clips Field 8 above it
    When I press Shift+Tab
    Then Field 8 appears with focus inside both scroll areas
```

<!-- supplemental-cases-start -->
```gherkin
Feature: Gallery checks for retained outcomes

  Rule: Revealed keyboard focus is visible in each theme

    Scenario Outline: Reveal a focused control in the nested viewport in <theme> theme
      Given the nested Reveal Tab Focus sample uses the "<theme>" theme
      And the next focusable control is outside the visible portion of the nested viewport
      When I press Tab from the preceding focusable control
      Then the nested viewport scrolls until the newly focused control is visible
      And a visible focus indicator identifies that control

      Examples:
        | theme |
        | light |
        | dark  |
```
<!-- supplemental-cases-end -->

## Verification

Use the [proposed plan](../plans/02-styled-component.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)
