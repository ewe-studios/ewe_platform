# Native Menu behavior

## Context

The base control specifies the Native Menu result for a consumer that has no renderer.

[Source evidence](../research/01-source.md)

<!-- story-kit-preview-start -->
[![Light theme. Builder API, Menu Items, Dropdown](../../../design/explorer-review/reference/light/47-nativemenu.jpg)](../../../design/explorer-review/reference/light/47-nativemenu.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Native Menu behavior

  Rule: The application receives the matching item action once

    Scenario: Select that item
      Given a supported host receives a menu with one enabled item
      When I select that item
      Then the application receives the matching item action once

    Scenario: Reject disabled input
      Given Disabled item is unavailable and Word Wrap is checked
      When I attempt to select Disabled item
      Then the host sends no action and Word Wrap stays checked

    Scenario: Cancel the selection
      Given the host shows the demo menu
      When I press Escape
      Then the menu closes without an action
```

## Verbs (actions)

I select that item.

## Scope

Use values and input events. Theme, layout and gallery navigation belong to later features.

## Laws

When I select that item, the application receives the matching item action once.

## Invariants

An enabled item emits its own action once.

## Verification

Observe the control through its public behavior contract without a renderer.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/01-base.md).
