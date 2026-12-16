# Feature: Carousel — Styled component

## Context

This example tracks the ordered items and current position. Compare light and dark themes with the same content.

## Scenarios

```gherkin
Feature: Move through a collection

  Rule: Navigation availability follows the current position

    Scenario: B3 — I reach the last item in a bounded row
      Given looping is off
      When I reach the last item in a bounded row
      Then the Next control looks disabled and cannot advance
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B3 | I reach the last item in a bounded row | the Next control looks disabled and cannot advance |

## Scope

The themed component owns visible layout and color. The base behavior owns the result.

## Laws

L1. Navigation availability follows the current position.

## Invariants

I1. A bounded Previous or Next action moves at most one position.
I2. Repeating an observation leaves the ordered items and current position unchanged.

## Verification

Run each scenario with independent data. Compare visible content, geometry and accessible names at both widths.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

## Code layout

See the [proposed plan](../plans/02-styled-component.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).

[Kit visual references](../research/01-source.md#reference-images)

## Gallery comparison

Check square slides, the three equal columns and the two rectangular rows. Center each numeral.
Compare disabled controls, custom labels, selected pages and arrow directions with the reference.

[Visual checks and local images](../checks/04-acceptance/visuals.md) · [Gallery scenarios](../checks/04-acceptance/gallery.feature)
