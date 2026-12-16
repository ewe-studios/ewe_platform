# LiveRegion · Themed component

## Context

The themed LiveRegion presents the state the base feature supplies. The [source record](../research/01-source.md) lists the visual references.

## Scenarios

```gherkin
Feature: LiveRegion Themed component

  Rule: The user can expose urgent status with its priority

    Scenario: Expose urgent status with its priority
      Given the failed-save message appears
      When I inspect the status region
      Then it exposes Could not save: disk full as an assertive update
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Expose urgent status with its priority | It exposes Could not save: disk full as an assertive update. |

## Scope

Own the appearance and accessibility needed to expose urgent status with its priority. The base contract owns value changes and effects.

## Laws

L1. An urgent error exposes assertive priority.

## Invariants

I1. Updates do not move focus into the status region.

## Verification

Render the case with the configured theme. Compare the output and inspect the accessibility tree where the case specifies it. See the [proposed plan](../plans/02-styled-component.md).

[Kit visual references](../research/01-source.md#reference-images)

Expose one accessible message per populated region. Keep the same priority when the text changes.
Use polite priority for the count and assertive priority for the error.
Compare the [initial rows and text alignment](../checks/04-acceptance/visuals.md).
