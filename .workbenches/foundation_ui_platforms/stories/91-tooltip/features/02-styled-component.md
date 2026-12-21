# Tooltip — Styled component

## Context

The themed view presents the trigger and its pending hint. These scenarios describe proposed Foundation outcomes.

<!-- story-kit-preview-start -->
[![Light theme. Button, Show delay, Checkbox, Radio, Switch, Toggle, Clipboard, Custom content, Removed trigger (heading and description)](../../../design/explorer-review/reference/light/82-tooltip.jpg)](../../../design/explorer-review/reference/light/82-tooltip.jpg)

Light theme. Button, Show delay, Checkbox, Radio, Switch, Toggle, Clipboard, Custom content, Removed trigger (heading and description). See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Actions

The Info control has a shortcut. I focus Info. Check that the hint stays separate from the Info control name.

## Scope

The theme controls appearance, layout and accessible names. Base retains the action rules.

## Laws

- L1. I focus Info. The hint stays separate from the Info control name.
- L2. When I show its hint, the hint contains no shortcut from Info.

## Invariants

- I1. A hint requires a live trigger.

## Scenarios

```gherkin
Feature: Tooltip — Styled component
  Rule: A hint requires a live trigger
    Scenario: Keep the Info name separate from the hint
      Given the Info control has a shortcut
      When I focus Info
      Then the hint stays separate from the Info control name

    Scenario: The Search button has no shortcut binding
      Given the Search button has no shortcut binding
      When I show its hint
      Then the hint contains no shortcut from Info
```

## Appearance

[Light layout and popup styles](../checks/04-acceptance/visuals.md)

Search prefers left, Info prefers below and the button Hover me prefers right.
Info and the plain Hover me share Control+Shift+Delete. Keep that shortcut out of all other hints.

## Verification

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/02-styled-component.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[Kit visual references](../research/01-source.md#reference-images)
