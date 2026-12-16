Feature: Stepper in the component gallery

  Scenario: Open Stepper
    Given I have the component gallery open
    When I open Stepper
    Then the horizontal example starts on Step 2 of three and the icon example starts on Order Details
    And the vertical example has four descriptions and the centered example has three

  Scenario: Choose Step 3
    Given the horizontal example shows Step 2
    When I choose Step 3
    Then Step 3 becomes current and the icon example still shows Order Details

  Scenario: Choose Shipping
    Given Order Details is current
    When I choose Shipping
    Then Shipping becomes current between Order Details and Preview
    And Finish stays last

  Scenario: Choose Step 4
    Given the vertical example is visible
    When I choose Step 4
    Then its matching fourth description remains beside the active marker

  Scenario: Enable Disabled
    Given the examples are enabled
    When I enable Disabled
    Then the current steps remain visible and no step accepts a new choice

  Scenario: Try to select Finish
    Given Disabled is on
    When I try to select Finish
    Then the current order step stays unchanged

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | A step-by-step process for users to navigate through a series of steps. |

  Scenario: Compare their initial positions in order
    Given the four examples are visible
    When I compare their initial positions in order
    Then the active steps are 2, 1, 3 and 1
    And completed enabled steps retain their assigned numbers or symbols

  Scenario: Compare the step descriptions
    Given Vertical Stepper and Text Center are visible
    When I read the descriptions in step order
    Then each step shows its own text
      | Step | Vertical Stepper | Text Center |
      | 1 | Description for step 1. | Desc for step 1. |
      | 2 | Description for step 2. | Desc for step 2. |
      | 3 | Description for step 3. | Desc for step 3. |
      | 4 | Description for step 4. | |
    And Text Center places each caption and description below its numbered circle

  Scenario: Advance Text Center independently
    Given all four steppers have their initial selections
    When I select Step 3 in Text Center
    Then Text Center marks Step 3 and the other three selections remain Step 2, Order Details and Step 3
