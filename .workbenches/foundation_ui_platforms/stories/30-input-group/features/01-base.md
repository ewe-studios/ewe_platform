# InputGroup · Base behavior

## Context

The headless contract lets a caller edit a field and use its adjacent actions. The base reference defines behavior before the themed component presents it.

<!-- story-kit-preview-start -->
[![Light theme. Default, Alignment, Icons, Text](../../../design/explorer-review/reference/light/37-input-group.jpg)](../../../design/explorer-review/reference/light/37-input-group.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: InputGroup Base behavior

  Rule: The user can select the address

    Scenario: Select the address
      Given the address field contains https://gpui-kit.com
      When I invoke Select all
      Then the selection covers https://gpui-kit.com
      And the documentation field has focus
      When I type x
      Then the read-only field still contains https://gpui-kit.com
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Select the address | The selection covers https://gpui-kit.com. |

## Scope

Own the state and emitted effects needed to select the address. The themed component owns drawing and focus appearance.

## Laws

L1. Select all applies to the field the action belongs to.

## Invariants

I1. Selecting the address preserves its characters.

## Verification

Drive the state through its public contract. Read the result and count emitted effects where the case specifies a count. See the [proposed plan](../plans/01-base.md).
