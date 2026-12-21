# Feature: Marker — Styled component

## Context

This example tracks the status text and busy state. Compare light and dark themes with the same content.

<!-- story-kit-preview-start -->
[![Light theme. Variants, Alignment, Status, With icon, Loading styles](../../../design/explorer-review/reference/light/44-marker.jpg)](../../../design/explorer-review/reference/light/44-marker.jpg)

Light theme. Variants, Alignment, Status, With icon, Loading styles. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Read a delivery status

  Rule: The variant determines the frame around the text

    Scenario: B3 — I compare Earlier messages and Unread messages
      Given both notices appear in Variants
      When I compare Earlier messages and Unread messages
      Then a separator marks the first and a border marks the second
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B3 | I compare Earlier messages and Unread messages | a separator marks the first and a border marks the second |

## Scope

The themed component owns visible layout and color. The base behavior owns the result.

## Laws

L1. The variant determines the frame around the text.

## Invariants

I1. Loading decoration never replaces the message.
I2. Repeating an observation leaves the status text and busy state unchanged.

## Verification

Run each scenario with independent data. Compare visible content, geometry and accessible names at both widths.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

## Code layout

See the [proposed plan](../plans/02-styled-component.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).

[Kit visual references](../research/01-source.md#reference-images)

[Section measurements and limits](../checks/04-acceptance/visuals.md) · [Light Kit image](../../../design/explorer-review/reference/light/44-marker.jpg)

Check the two equal lines beside Earlier messages. Reject a box around Unread messages.
Compare trailing Today with the centered Today in Separator. Only the trailing example omits the second line.
