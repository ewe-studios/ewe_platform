# SpeechButton · Base behavior

## Context

The headless contract lets a caller start and stop microphone capture with a named control. The reference implements this contract in the component layer. The base feature specifies the result through a headless check.

## Scenarios

```gherkin
Feature: SpeechButton Base behavior

  Rule: The user can dispatch a capture request

    Scenario: Dispatch a capture request
      Given an available recognizer is idle
      When I activate the microphone action
      Then the recognizer receives one start request
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Dispatch a capture request | The recognizer receives one start request. |

## Scope

Own the state and emitted effects needed to dispatch a capture request. The themed component owns drawing and focus appearance.

## Laws

L1. One activation of an idle available recognizer requests one start.

## Invariants

I1. An active session remains stoppable.

## Verification

Drive the state through its public contract. Read the result and count emitted effects where the case specifies a count. See the [proposed plan](../plans/01-base.md).
