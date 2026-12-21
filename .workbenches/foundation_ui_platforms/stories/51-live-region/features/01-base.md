# LiveRegion · Base behavior

## Context

The headless contract lets a caller hear save results without losing keyboard focus. The reference implements this contract in the component layer. The base feature specifies the result through a headless check.

<!-- story-kit-preview-start -->
[![Light theme. Polite, Assertive](../../../design/explorer-review/reference/light/42-liveregion.jpg)](../../../design/explorer-review/reference/light/42-liveregion.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: LiveRegion Base behavior

  Rule: The user can deduplicate unchanged status

    Scenario: Deduplicate unchanged status
      Given the status changes from empty to Saved 1 time
      When I render Saved 1 time again
      Then the announcement queue contains one update
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Deduplicate unchanged status | The announcement queue contains one update. |

## Scope

Own the state and emitted effects needed to deduplicate unchanged status. The themed component owns drawing and focus appearance.

## Laws

L1. A repeated render of the same status adds no announcement.

## Invariants

I1. Updates do not move focus into the status region.

## Verification

Drive the state through its public contract. Read the result and count emitted effects where the case specifies a count. See the [proposed plan](../plans/01-base.md).

Keep each region identity stable. Distinguish a changed value from a spoken message.
An empty value clears the region silently. A second Save changes the count and must produce a new update.
