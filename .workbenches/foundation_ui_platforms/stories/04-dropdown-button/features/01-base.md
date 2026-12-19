# Dropdown Button behavior

## Context

The base control specifies the Dropdown Button result for a consumer that has no renderer.

[Source evidence](../research/01-source.md)

<!-- story-kit-preview-start -->
[![Light theme. Last action, Basic split, Inner button options, Inherited styling](../../../design/explorer-review/reference/light/26-dropdownbutton.jpg)](../../../design/explorer-review/reference/light/26-dropdownbutton.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Dropdown Button behavior

  Rule: The alternatives open and no primary Export action fires

    Scenario: Activate only the arrow
      Given Export offers a primary action and an arrow
      When I activate only the arrow
      Then the alternatives open and no primary Export action fires
```

## Verbs (actions)

I activate only the arrow.

## Scope

Use values and input events. Theme, layout and gallery navigation belong to later features.

## Laws

When I activate only the arrow, the alternatives open and no primary Export action fires.

## Invariants

Opening alternatives emits no primary action.

## Verification

Observe the control through its public behavior contract without a renderer.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/01-base.md).

## Command boundaries

Each split has one primary action and one menu trigger.
Only a command changes the reported result. Escape closes the menu without an action.
Disabled blocks both halves. Loading blocks only the busy primary action.
Use the [command examples](03-story.md#scenarios) to distinguish these states.
