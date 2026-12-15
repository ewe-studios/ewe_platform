# DescriptionList · Base behavior

## Context

The headless contract lets a caller read each label with its corresponding value after reflow. The reference implements this contract in the component layer. The base feature specifies the result through a headless check.

## Scenarios

```gherkin
Feature: DescriptionList Base behavior

  Rule: The user can keep label and value paired

    Scenario: Keep label and value paired
      Given Owner maps to Pat and Status maps to Active
      When I reorder the view from columns to stacked rows
      Then each term keeps its original value
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Keep label and value paired | Each term keeps its original value. |

## Scope

Own the state and emitted effects needed to keep label and value paired. The themed component owns drawing and focus appearance.

## Laws

L1. Each term stays associated with its value across layout changes.

## Invariants

I1. A separator remains distinct from term-value entries.

## Verification

Drive the state through its public contract. Read the result and count emitted effects where the case specifies a count. See the [proposed plan](../plans/01-base.md).
