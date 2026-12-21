# Link · Themed component

## Context

The themed Link presents the state the base feature supplies. The [source record](../research/01-source.md) lists the visual references.

<!-- story-kit-preview-start -->
[![link in the Kit gallery, 09-bubble-page2 with light theme](../../../design/explorer-review/reference/light/09-bubble-page2.jpg)](../../../design/explorer-review/reference/light/09-bubble-page2.jpg)

link in the Kit gallery, 09-bubble-page2 with light theme. See the [shared Kit page and its notes](03-story.md#kit-reference-for-this-shared-example).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Link Themed component

  Rule: The user can differentiate a disabled link

    Scenario: Differentiate a disabled link
      Given Documentation is disabled
      When I press Tab from the previous focus stop
      Then the link shows its disabled state and is omitted from keyboard stops
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Differentiate a disabled link | The link shows its disabled state and is omitted from keyboard stops. |

## Scope

Own the appearance and accessibility needed to differentiate a disabled link. The base contract owns value changes and effects.

## Laws

L1. A disabled link is unavailable to keyboard focus.

## Invariants

I1. A disabled link never calls the opener.

## Verification

Render the case with the configured theme. Compare the output and inspect the accessibility tree where the case specifies it. See the [proposed plan](../plans/02-styled-component.md).

[Kit visual references](../research/01-source.md#reference-images)
