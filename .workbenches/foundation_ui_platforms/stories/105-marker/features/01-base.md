# Feature: Marker — Base

## Context

This example tracks the status text and busy state. Observe the result without a window or theme.

<!-- story-kit-preview-start -->
[![Light theme. Variants, Alignment, Status, With icon, Loading styles](../../../design/explorer-review/reference/light/44-marker.jpg)](../../../design/explorer-review/reference/light/44-marker.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Read a delivery status

  Rule: Loading decoration never replaces the message

    Scenario: B1 — I switch from a spinner to moving highlights
      Given a busy notice contains a message
      When I switch from a spinner to moving highlights
      Then the message retains its text and busy state

    Scenario: B2 — I supply a status symbol while loading
      Given a loading notice accepts a custom symbol
      When I supply a status symbol while loading
      Then no second spinner accompanies the symbol
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B1 | I switch from a spinner to moving highlights | the message retains its text and busy state |
| B2 | I supply a status symbol while loading | no second spinner accompanies the symbol |

## Scope

The headless behavior owns the result without drawing it. The caller owns the source values.

## Laws

L1. Loading decoration never replaces the message.

## Invariants

I1. Loading decoration never replaces the message.
I2. Repeating an observation leaves the status text and busy state unchanged.

## Verification

Run each scenario with independent data. Compare the returned values and the original input after each action.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

## Code layout

See the [proposed plan](../plans/01-base.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).

[Section measurements and limits](../checks/04-acceptance/visuals.md) · [Light Kit image](../../../design/explorer-review/reference/light/44-marker.jpg)

Use the same busy message for both styles. A supplied Info icon suppresses the automatic spinner.
Keep the icon during shimmer. Disable loading and check that the message remains without motion.
