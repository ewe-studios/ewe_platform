# Bubble — Base behavior

## Context

The headless example tracks the reply and its reaction count without a visual theme. These scenarios describe proposed Foundation outcomes.

<!-- story-kit-preview-start -->
[![Light theme. Variants, Alignment, Reactions, Group](../../../design/explorer-review/reference/light/09-bubble.jpg)](../../../design/explorer-review/reference/light/09-bubble.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Actions

A reply has an unselected reaction at its end. I activate the reaction. Check that one reaction action occurs and the reply stays unselected.

## Scope

The base defines state and action results without drawing the control.

## Laws

- L1. I activate the reaction. One reaction action occurs and the reply stays unselected.
- L2. When I move focus to the reaction without activating it, the selection and count stay unchanged.

## Invariants

- I1. The application supplies the reaction count.

## Scenarios

```gherkin
Feature: Bubble — Base behavior
  Rule: The application supplies the reaction count
    Scenario: React to a single reply
      Given a reply has an unselected reaction at its end
      When I activate the reaction
      Then one reaction action occurs and the reply stays unselected

    Scenario: The reaction starts unselected
      Given the reaction starts unselected
      When I move focus to the reaction without activating it
      Then the selection and count stay unchanged
```

<!-- supplemental-cases-start -->
```gherkin
Feature: Foundation application contracts

  Rule: A reaction changes only when the application handles an activation

    Scenario: Focus then activate an unselected reaction
      Given the application gives an unselected thumbs-up reaction a count of 3
      When I move keyboard focus to that reaction
      Then the reaction remains unselected with count 3
      And the application receives zero reaction actions
      When I press Space on the reaction
      Then the application receives one reaction action for that reply
      And the reaction remains unselected with count 3 until the application supplies an update
      When the application supplies a selected reaction with count 4 in response
      Then the reaction is selected with count 4
```
<!-- supplemental-cases-end -->

## Verification

Read the public state and action count after each step. Use no theme.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/01-base.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

## Action evidence

The [desktop reaction check](../../../../../backends/foundation_ui_native/tests/desktop_language/messages.rs#L18-L40) supplies a selected reaction and counts one activation.
The unselected case remains open. Configure an unselected reply and observe zero actions on focus and one after activation.
Verify that the reply remains unselected. The static gallery example cannot establish this result.
