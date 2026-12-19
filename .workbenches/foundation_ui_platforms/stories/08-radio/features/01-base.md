# Radio behavior

## Context

The base control specifies the Radio result for a consumer that has no renderer.

[Source evidence](../research/01-source.md)

<!-- story-kit-preview-start -->
[![Light theme. Delivery, Billing cycle](../../../design/explorer-review/reference/light/55-radio.jpg)](../../../design/explorer-review/reference/light/55-radio.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Radio behavior

  Rule: Standard becomes checked once

    Scenario: Select Standard through its label
      Given Standard is clear and enabled
      When I select Standard through its label
      Then Standard becomes checked once
```

<a id="scenario-reference-1"></a>

### Repeated and disabled input – Radio selection requests

```gherkin
Feature: Radio selection requests

  Rule: Only an enabled clear choice requests selection
    Scenario: Repeat a selection
      Given Standard delivery is checked
      When I activate Standard delivery again
      Then the control emits no new selection request

    Scenario: Reject unavailable pickup
      Given Store pickup is disabled and clear
      When I attempt activation
      Then the control emits no selection request
```

## Verbs (actions)

I select Standard through its label.

## Scope

Use values and input events. Theme, layout and gallery navigation belong to later features.

## Laws

When I select Standard through its label, Standard becomes checked once.

## Invariants

A disabled radio emits no selection action.

## Verification

Observe the control through its public behavior contract without a renderer.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/01-base.md).

## Repeated and disabled input

[See the scenarios for Radio selection requests](#scenario-reference-1).
