# InputGroup · Base behavior

## Context

The headless contract lets a caller edit a field and use its adjacent actions. The base reference defines behavior before the themed component presents it.

## Scenarios

```gherkin
Feature: InputGroup Base behavior

  Rule: The user can select the address

    Scenario: Select the address
      Given the address field contains example.test
      When I invoke Select all
      Then the selection covers example.test
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Select the address | The selection covers example.test. |

## Scope

Own the state and emitted effects needed to select the address. The themed component owns drawing and focus appearance.

## Laws

L1. Select all applies to the field the action belongs to.

## Invariants

I1. Selecting the address preserves its characters.

## Verification

Drive the state through its public contract. Read the result and count emitted effects where the case specifies a count. See the [proposed plan](../plans/01-base.md).
