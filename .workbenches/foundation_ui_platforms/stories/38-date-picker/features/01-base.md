# DatePicker · Base behavior

## Context

The headless contract lets a caller choose and confirm a date range. The base reference defines behavior before the themed component presents it.

These scenarios cover the [Foundation application fixture](#scenarios).

<!-- story-kit-preview-start -->
[![Light theme. Default, Date and time, Disabled dates, Date range, Empty range, Year range, Custom style heading](../../../design/explorer-review/reference/light/21-datepicker.jpg)](../../../design/explorer-review/reference/light/21-datepicker.jpg)

Kit reference image. Use the image for context only. The base cases check behavior.
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: DatePicker Base behavior

  Rule: The user can complete an initially empty range

    Scenario: Complete an initially empty range
      Given the draft has the start date 29 February 2028
      When I choose 3 March as the end date
      Then the draft contains both endpoints in date order
```

<!-- supplemental-cases-start -->
```gherkin
Feature: Confirm a date range in the Foundation application fixture

  Background:
    Given the separate Foundation application fixture uses 8 March 2028 at 09:00
    And the empty range has no accepted value
    And the independent prefilled range shows 8 through 12 March 2028

  Rule: Confirmation requires two valid endpoints

    Scenario: A blocked date cannot complete the draft
      Given I open the empty range
      When I choose 29 February 2028
      Then the calendar marks only 29 February 2028
      And Confirm is unavailable
      And the empty range has no accepted value
      When I click the blocked date 2 March 2028
      Then the calendar marks only 29 February 2028
      And Confirm is unavailable
      And the empty range has no accepted value
      And no range change is emitted

    Scenario: Confirm the corrected range once
      Given I open the empty range and choose 29 February 2028
      And a click on the blocked date 2 March 2028 leaves the draft incomplete
      When I choose 3 March 2028
      Then the draft contains 29 February through 3 March 2028 in date order
      And the calendar remains open with Confirm available
      And the empty range has no accepted value
      And no range change is emitted
      When I activate Confirm
      Then the picker closes
      And the field shows 29 February through 3 March 2028
      And exactly one accepted range change is emitted
      And the independent prefilled range still shows 8 through 12 March 2028

  Rule: Escape discards the draft and restores focus

    Scenario: Cancel a replacement range
      Given I confirm 29 February through 3 March 2028 in the empty range
      And I open that range again
      And I start a replacement draft on 4 March 2028
      When I press Escape
      Then the picker closes
      And the field still shows 29 February through 3 March 2028
      And the independent prefilled range still shows 8 through 12 March 2028
      And no additional range change is emitted
      And focus returns to the range opener
```
<!-- supplemental-cases-end -->

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Complete an initially empty range | The draft contains both endpoints in date order. |

## Scope

Own the state and emitted effects needed to complete an initially empty range. The themed component owns drawing and focus appearance.

## Laws

L1. A range can be confirmed only when both valid endpoints exist.

## Invariants

I1. An incomplete draft preserves the accepted range.

## Verification

Drive the state through its public contract. Read the result and count emitted effects where the case specifies a count. See the [proposed plan](../plans/01-base.md).
