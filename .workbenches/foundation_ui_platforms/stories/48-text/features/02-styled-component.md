# Text · Themed component

## Context

The themed Text presents the state the base feature supplies. The [source record](../research/01-source.md) lists the visual references.

<!-- story-kit-preview-start -->
[![text in the Kit gallery, 22-descriptionlist with light theme](../../../design/explorer-review/reference/light/22-descriptionlist.jpg)](../../../design/explorer-review/reference/light/22-descriptionlist.jpg)

text in the Kit gallery, 22-descriptionlist with light theme. See the [shared Kit page and its notes](03-story.md#kit-reference-for-this-shared-example).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Text Themed component

  Rule: The user can apply the code style of the selected theme

    Scenario: Apply the code style of the selected theme
      Given a formatted text block contains inline code
      When I switch to dark theme
      Then the code colors follow the dark theme and the selectable text is unchanged
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Apply the code style of the selected theme | The code colors follow the dark theme and the selectable text is unchanged. |

## Scope

Own the appearance and accessibility needed to apply the code style of the selected theme. The base contract owns value changes and effects.

## Laws

L1. Changing theme leaves selectable content intact.

## Invariants

I1. Display style does not change the link destination.

## Verification

Render the case with the configured theme. Compare the output and inspect the accessibility tree where the case specifies it. See the [proposed plan](../plans/02-styled-component.md).

[Kit visual references](../research/01-source.md#reference-images)
