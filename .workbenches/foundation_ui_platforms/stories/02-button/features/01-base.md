# Button behavior

## Context

The base control specifies the Button result for a consumer that has no renderer.

[Source evidence](../research/01-source.md)

<!-- story-kit-preview-start -->
[![Kit icon-only commands below the selection group](../../../design/explorer-review/reference/light/10-button-page2.jpg)](../../../design/explorer-review/reference/light/10-button-page2.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Button behavior

  Rule: The action count is one and the second activation is rejected

    Scenario: Try Save while it is busy
      Given Save already accepted one activation and is still busy
      When I attempt to activate Save again
      Then the action count is one and the second activation is rejected
```

<!-- supplemental-cases-start -->
```gherkin
Feature: Foundation application contracts

  Rule: Save accepts one request while a save is pending

    Scenario: Complete a save after a repeated activation
      Given the Save action has one accepted request and shows a loading indicator
      When I activate Save again before the request completes
      Then the application still has one accepted Save request
      When the application completes that request successfully
      Then the Save result shows completion
```
<!-- supplemental-cases-end -->

## Verbs (actions)

I attempt to activate Save again.

## Scope

Use values and input events. Theme, layout and gallery navigation belong to later features.

## Laws

When I attempt to activate Save again, the action count is one and the second activation is rejected.

## Invariants

A pending Save accepts at most one activation. The application owns Save. The Kit gallery uses Press me.

## Verification

Observe the control through its public behavior contract without a renderer.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/01-base.md).
