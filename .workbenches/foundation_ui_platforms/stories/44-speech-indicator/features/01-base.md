# SpeechIndicator · Base behavior

## Context

The headless contract lets a caller read whether speech recognition is in progress. The reference implements this contract in the component layer. The base feature specifies the result through a headless check. SpeechButton renders the indicator during capture.

<!-- story-kit-preview-start -->
The inventory has no Kit capture for this example. See the [Kit source and scope](../research/01-source.md#reference-images).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: SpeechIndicator Base behavior

  Rule: The user can publish capture status

    Scenario: Publish capture status
      Given the recognizer is ready
      When I signal capture started
      Then the status changes to capturing
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Publish capture status | The status changes to capturing. |

## Scope

Own the state and emitted effects needed to publish capture status. The themed component owns drawing and focus appearance.

## Laws

L1. Starting capture marks the recognizer active.

## Invariants

I1. Its status comes from the button's recognizer.

## Verification

Drive the state through its public contract. Read the result and count emitted effects where the case specifies a count. See the [proposed plan](../plans/01-base.md).
