# Speech · Base behavior

## Context

The headless contract lets a caller dictate into an editable draft. The reference implements this contract in the component layer. The base feature specifies the result through a headless check.

<!-- story-kit-preview-start -->
[![Light theme. With a custom recognizer, System recognizer](../../../design/explorer-review/reference/light/69-speech.jpg)](../../../design/explorer-review/reference/light/69-speech.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Speech Base behavior

  Rule: The user can cancel partial dictation

    Scenario: Cancel partial dictation
      Given the draft contains Plan and the recognizer emits a partial result
      When I cancel recognition
      Then the draft still contains Plan
```

<!-- supplemental-cases-start -->
```gherkin
Feature: Foundation application contracts

  Rule: Cancel discards partial dictation

    Scenario: Cancel the custom recognizer without committing text
      Given the draft contains "Plan" and the microphone is active
      And the custom recognizer displays "review" as partial text
      When I cancel recognition
      Then microphone activity stops
      And the draft still contains exactly "Plan"
      And the application receives zero final transcripts
```
<!-- supplemental-cases-end -->

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Cancel partial dictation | The draft still contains Plan. |

## Scope

Own the state and emitted effects needed to cancel partial dictation. The themed component owns drawing and focus appearance.

## Laws

L1. Only a final transcript enters the draft.

## Invariants

I1. Cancel preserves the draft.

## Verification

Drive the state through its public contract. Read the result and count emitted effects where the case specifies a count. See the [proposed plan](../plans/01-base.md).

Reject a late final result after cancellation. Stop commits a nonempty result once. Failure preserves the draft.
