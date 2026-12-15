# Editor · Base behavior

## Context

The headless contract lets a caller revise a document and recover the previous text. The base reference defines behavior before the themed component presents it.

## Scenarios

```gherkin
Feature: Editor Base behavior

  Rule: The user can undo a text edit

    Scenario: Undo a text edit
      Given the latest edit changed print() to print(x)
      When I undo the edit
      Then the latest edit changed print() to print(x)
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Undo a text edit | The latest edit changed print() to print(x). |

## Scope

Own the state and emitted effects needed to undo a text edit. The themed component owns drawing and focus appearance.

## Laws

L1. Undo restores the previous text state.

## Invariants

I1. Font changes add no text edit to undo history.

## Verification

Drive the state through its public contract. Read the result and count emitted effects where the case specifies a count. See the [proposed plan](../plans/01-base.md).
