# Diff — Base behavior

## Context

Track supplied lines separately from omitted lines. Expand all preserves the context setting. Collapse all restores it.

<!-- story-kit-preview-start -->
[![Light theme. Unified and Split toolbar, Find in the diff, Pull request, src/retry.rs patch and Alex review comment](../../../design/explorer-review/reference/light/24-diff.jpg)](../../../design/explorer-review/reference/light/24-diff.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Actions

I choose Next change twice. I choose Source file.

## Scope

[Story and examples](../STORY.md) · [Kit opening view](../../../design/explorer-review/reference/light/24-diff.jpg) · [Detailed cases](03-story.md#scenarios)

## Laws

- L1. Navigation follows the top visible row across files.
- L2. Both change commands are disabled when I choose Source file.

## Invariants

- I1. Display options never edit the supplied text.

## Scenarios

```gherkin
Feature: Diff — Base behavior
  Rule: Navigation follows the top visible row across files.
    Scenario: Navigate from the opening position
      Given the first retry heading is at the top
      When I choose Next change twice
      Then the targets in order are lines 12 and 21 of the first file

    Scenario: Disable navigation
      Given the pull request has changes
      When I choose Source file
      Then both change commands are disabled
```

<!-- supplemental-cases-start -->
```gherkin
Feature: Foundation application contracts

  Rule: File-local change navigation uses only the current file

    Scenario: Reject navigation when the selected patch file has no changes
      Given the file-local patch fixture has two changes in "a.txt" and no changes in "b.txt"
      And the first change of "a.txt" is current
      When I select "b.txt"
      Then Previous change and Next change are both disabled
      And no change is current

    Scenario: Keep the second change while switching layouts
      Given the first change in "a.txt" is current in the file-local patch fixture
      And "a.txt" has two changes and "c.txt" has a change at the second change line number
      When I choose Next change
      Then change 2 of "a.txt" becomes current
      When I switch from the unified layout to the split layout
      Then change 2 of "a.txt" is still current
      And "a.txt" is still the displayed file
```
<!-- supplemental-cases-end -->

## Verification

Read the public state and action count after each step. Use no theme.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/01-base.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)
