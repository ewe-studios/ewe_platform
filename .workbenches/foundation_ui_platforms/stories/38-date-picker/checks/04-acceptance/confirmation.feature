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
