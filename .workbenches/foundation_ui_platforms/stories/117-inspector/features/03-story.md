# Feature: Inspector — Story

<!-- shared-kit-start -->
## Kit reference for this shared example

Inspector is a window tool. The gallery has no individual Inspector page or dedicated capture.

[Kit source and scope](../research/01-source.md)
<!-- shared-kit-end -->

## Context

This example tracks the selected element and style. Inspector is a desktop window tool. It has no separate Kit gallery registration. Use the desktop inspector on two named controls. Compare a valid edit with an invalid edit on the second control.

## Scenarios

```gherkin
Feature: Edit only the selected element

  Rule: Selection determines which style the inspector displays

    Scenario: B4 — I switch selection between two named elements
      Given the desktop inspector is open
      When I switch selection between two named elements
      Then the inspector shows the second element and its style

    Scenario: B5 — I submit an invalid edit
      Given the second element is selected
      When I submit an invalid edit
      Then the diagnostic appears without changing either element
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B4 | I switch selection between two named elements | the inspector shows the second element and its style |
| B5 | I submit an invalid edit | the diagnostic appears without changing either element |

## Scope

The desktop window supplies the named elements. The inspector owns the selection and edit diagnostics.

## Laws

L1. Selection determines which style the inspector displays.

## Invariants

I1. Only a valid edit can change the selected element.
I2. Repeating an observation leaves the selected element and style unchanged.

## Verification

Run each scenario with independent data. Repeat in Local and signed Server modes on supported hosts. Compare the selected element with the inspector entry.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

## Code layout

See the [proposed plan](../plans/03-story.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).
