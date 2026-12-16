# Form · Themed component

## Context

The themed Form presents the state the base feature supplies. The [source record](../research/01-source.md) lists the visual references.

## Scenarios

```gherkin
Feature: Form Themed component

  Rule: The user can retain names when moving labels

    Scenario: Retain names when moving labels
      Given the form shows Email above its control
      When I enable horizontal labels
      Then Email moves beside the control and still names it
    Scenario: Use two columns with horizontal labels
      Given Horizontal is on and labels reserve 140 logical pixels
      When I enable Multiple columns
      Then labels reserve 100 logical pixels and Name shares a row with Email
      And the plain line below Bio spans both columns without an indent
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Retain names when moving labels | Email moves beside the control and still names it. |

## Scope

Own the appearance and accessibility needed to retain names when moving labels. The base contract owns value changes and effects.

## Laws

L1. A label identifies its field in both layouts.

## Invariants

I1. Field identity stays stable across layout changes.

## Verification

Render the case with the configured theme. Compare the output and inspect the accessibility tree where the case specifies it. See the [proposed plan](../plans/02-styled-component.md).

[Kit visual references](../research/01-source.md#reference-images)

Compare the [measured positions and source rules](../checks/04-acceptance/visuals.md) in both modes.
