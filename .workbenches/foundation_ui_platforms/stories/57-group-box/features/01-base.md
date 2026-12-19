# GroupBox — Base

## Context

Use the [five Kit sections](../checks/04-acceptance/check.md) in their source order.

<!-- story-kit-preview-start -->
[![Light theme. Default, Filled, Outlined, Without Title, Custom Style](../../../design/explorer-review/reference/light/32-groupbox.jpg)](../../../design/explorer-review/reference/light/32-groupbox.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Verbs (actions)

Change a checkbox, switch or radio choice.

## Scope

Each control owns its value.

## Laws

Each control owns its value.

## Invariants

The two profile switches have the same label and independent values.

## Scenarios

```gherkin
Rule: Each control owns its value

  Scenario: Each control owns its value
    Given the three email choices start clear and Appearance shows System
    When I select Product updates
    Then only Product updates is checked
    When I select Dark and return to System
    Then Product updates stays checked and only System is selected

  Scenario: Identical labels keep separate values
    Given both profile switches start on and private contributions starts off
    When I turn off the untitled switch
    Then Filled keeps its first switch on and its second switch off
```

## Verification

Use the [proposed plan](../plans/01-base.md) and the [source evidence](../research/01-source.md).
