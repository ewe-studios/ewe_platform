# Clipboard · Base behavior

## Context

The headless contract lets a caller copy the current field value. The reference implements this contract in the component layer. The base feature specifies the result through a headless check.

## Scenarios

```gherkin
Feature: Clipboard Base behavior

  Rule: The user can copy the latest draft

    Scenario: Copy the latest draft
      Given the current field value changes from first to second
      When I activate copy
      Then the clipboard receives second once
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Copy the latest draft | The clipboard receives second once. |

## Scope

Own the state and emitted effects needed to copy the latest draft. The themed component owns drawing and focus appearance.

## Laws

L1. The action reads the value at activation time.

## Invariants

I1. Copy leaves the source text intact.

## Verification

Drive the state through its public contract. Read the result and count emitted effects where the case specifies a count. See the [proposed plan](../plans/01-base.md).
