# Clipboard · Base behavior

## Context

The headless contract lets a caller copy the current field value. The reference implements this contract in the component layer. The base feature specifies the result through a headless check.

<!-- story-kit-preview-start -->
[![Light theme. Default, With Input](../../../design/explorer-review/reference/light/15-clipboard.jpg)](../../../design/explorer-review/reference/light/15-clipboard.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Clipboard Base behavior

  Rule: The user can copy the latest draft

    Scenario: Copy the latest draft
      Given the current field value changes from first to second
      When I activate copy
      Then the clipboard receives second once

    Scenario: Ignore a second activation on the same action
      Given I copy Résumé 42 and change the field to Revised
      When I activate the suffix before two seconds pass
      Then the writer still has one write of Résumé 42
      And the copy callback has one call
      When I activate the suffix after two seconds
      Then the next write contains Revised
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Copy the latest draft | The clipboard receives second once. |

## Scope

Own the state and emitted effects needed to copy the latest draft. The themed component owns drawing and focus appearance.

## Laws

L1. The action reads the value at activation time.

## Invariants

I1. Copy leaves the source text intact.

## Verification

Drive the state through its public contract. Read the result and count emitted effects where the case specifies a count. See the [proposed plan](../plans/01-base.md).

## Independent actions

Each action reads its own provider. Preserve empty strings, Unicode and spaces. Editing alone emits no write.
