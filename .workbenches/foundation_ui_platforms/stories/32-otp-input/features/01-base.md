# OtpInput · Base behavior

## Context

The headless contract lets a caller enter a one-time password across grouped cells. The base reference defines behavior before the themed component presents it.

## Scenarios

```gherkin
Feature: OtpInput Base behavior

  Rule: The user can enter across a group boundary

    Scenario: Enter across a group boundary
      Given a six-cell code has two groups of three cells
      When I type 1234
      Then the code contains 1234 in that order
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Enter across a group boundary | The code contains 1234 in that order. |

## Scope

Own the state and emitted effects needed to enter across a group boundary. The themed component owns drawing and focus appearance.

## Laws

L1. The group boundary leaves the order of digits intact.

## Invariants

I1. Group gaps never enter the code buffer.

## Verification

Drive the state through its public contract. Read the result and count emitted effects where the case specifies a count. See the [proposed plan](../plans/01-base.md).
