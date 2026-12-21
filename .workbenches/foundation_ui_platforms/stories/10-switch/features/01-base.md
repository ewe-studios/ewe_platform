# Switch behavior

## Context

The base control specifies the Switch result for a consumer that has no renderer.

[Source evidence](../research/01-source.md)

<!-- story-kit-preview-start -->
[![Light theme. Default, Long labels, Disabled, Color](../../../design/explorer-review/reference/light/73-switch.jpg)](../../../design/explorer-review/reference/light/73-switch.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Switch behavior

  Rule: Only available settings request a change

    Scenario: Activate it once
      Given a labeled switch is off and enabled
      When I activate it once
      Then the setting changes to on and emits one change

    Scenario: Turn an available setting off
      Given Product updates is on
      When I activate it once
      Then the application receives one request for off
      And the switch reflects the value the application returns

    Scenario: Reject unavailable input
      Given Airplane mode is on and unavailable
      When I click the Airplane mode label
      Then the value stays on and the control sends no request

    Scenario: Reject a click on the unavailable track
      Given Airplane mode is on and unavailable
      When I click the Airplane mode track
      Then the value stays on and the control sends no request
```

## Verbs (actions)

I activate it once.

## Scope

Use values and input events. Theme, layout and gallery navigation belong to later features.

## Laws

When I activate it once, the setting changes to on and emits one change.

## Invariants

One accepted activation changes one binary value.

## Verification

Observe the control through its public behavior contract without a renderer.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/01-base.md).
