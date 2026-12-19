# DescriptionList · Base behavior

## Context

The headless contract lets a caller read each label with its corresponding value after reflow. The reference implements this contract in the component layer. The base feature specifies the result through a headless check.

<!-- story-kit-preview-start -->
[![Light theme. Name, Description, Version, License, Author, Repository, Category, Platform](../../../design/explorer-review/reference/light/22-descriptionlist.jpg)](../../../design/explorer-review/reference/light/22-descriptionlist.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: DescriptionList Base behavior

  Rule: The user can keep label and value paired

    Scenario: Keep label and value paired
      Given Version maps to 0.1.0 and Author maps to Longbridge
      When I enable Vertical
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
