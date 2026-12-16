Feature: OtpInput in the component gallery

  Background:
    Given I repeat each example in Local and signed Server modes in English

  Scenario: Open OtpInput
    Given I have the component gallery open
    When I open OtpInput
    Then Default has six empty positions without a completed value and Masked starts checked
    And Size: Medium precedes Options
    And Default and Disabled each have two triples of 32-pixel cells
    And Grouping has six cells above three pairs and Custom size has four 55-pixel cells
    And the four populated rows show 22 centered Asterisk icons

  Scenario: Type 012345
    Given the empty six-cell code has focus with Masked off
    When I type 012345
    Then the cells read 0, 1, 2, 3, 4 and 5 in order and the value retains its leading zero

  Scenario: Press Backspace at the end
    Given Default has completed 012345
    When I press Backspace at the end
    Then the last digit clears without moving the first five and the last complete report stays 012345

  Scenario: Enable Masked
    Given Default shows 012345 with Masked off
    When I enable Masked
    Then the code cells conceal each digit without losing the entered code

  Scenario: Turn Masked off
    Given Default contains 012345 with Masked on
    When I turn Masked off
    Then the same digits reappear in their original positions

  Scenario: Compare grouping
    Given Masked is off and Grouping initially shows 123456 above 01 23 45
    And four Backspace presses leave only 01 in the second row
    When I type 2 in the second row
    Then the second pair starts with 2 and the disabled code stays 123456
    And the first row stays 123456

  Scenario: Reveal the disabled code
    Given Default is empty and Disabled shows six faint Asterisk icons in two triples
    When I clear Masked
    Then Disabled shows 123 and 456 in the same two triples
    And Default stays empty without a report

  Scenario: Click the first disabled cell
    Given Masked is off and Disabled shows 123456
    And Default is empty and no editable row has focus
    When I click the first disabled cell
    Then Disabled still shows 123456 without a focus ring or caret
    And Default stays empty without a report

  Scenario: Press Backspace after the disabled click
    Given Masked is off and Default is empty
    And the first disabled cell received a click while Disabled showed 123456
    When I press Backspace
    Then Disabled still shows 123456 including the final 6
    And Default stays empty without a report

  Scenario: Try to replace the first digit
    Given Masked is off and Default is empty
    And Disabled still shows 123456 after a first-cell click and Backspace
    When I type 9
    Then Disabled still shows 123456 with 1 first and 6 last
    And Default stays empty without a report
    And Grouping still shows 123456 above 012345 and Custom size still shows 6543

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | Enter short verification and recovery codes with clear grouping and masking controls. |
      | Default | Six cells with masking and value updates. |
      | Grouping | Cells can be shown as one or several groups. |
      | Custom size | Custom cell dimensions. |
      | Disabled | Disabled input with a value. |

  Scenario: Reveal the initial examples
    Given all five examples start masked
    When I reveal the initial examples
    Then Grouping shows 123456 together and 012345 in three pairs
    And Custom size shows 6543 across four 55 pixel cells and Disabled shows 123456

  Scenario: Type the final digit 5
    Given the first five digits are 01234
    When I type the final digit 5
    Then the complete report reads 012345 including the leading zero

  Scenario: Type a seventh digit
    Given the six positions contain 012345
    When I type 9
    Then the stored code stays 012345

  Scenario: Type １２３
    Given the empty unmasked field has focus
    When I type １２３
    Then the first three cells show 1, 2 and 3 in order

  Scenario: Paste a copied six-digit code
    Given the empty default field has focus
    When I paste the copied code 012345
    Then all six positions remain empty

  Scenario: Type a letter
    Given Default has focus with Masked off and shows 012
    When I type x
    Then Default still shows 012 followed by three empty cells without a report

  Scenario: Enlarge the standard cells
    Given Size is Medium and Masked is off
    When I select Large
    Then the cells in Default, Grouping and Disabled grow from 32 to 44 pixels
    And Custom size still shows 6543 in four 55-pixel cells

  Scenario: Select XSmall with a completed masked code
    Given Size is Large and Masked is checked
    And Default contains 012345 with the report “Value: 012345”
    When I select XSmall
    Then Size reads XSmall and Default, Grouping and Disabled use 24-pixel cells
    And Custom size keeps four 55-pixel cells
    And all 28 cells show centered Asterisk icons and the report still reads “Value: 012345”

  Scenario: Select Small with a completed masked code
    Given Size is XSmall and Masked is checked
    And Default contains 012345 with the report “Value: 012345”
    When I select Small
    Then Size reads Small and Default, Grouping and Disabled use 24-pixel cells
    And Custom size keeps four 55-pixel cells
    And all 28 cells show centered Asterisk icons and the report still reads “Value: 012345”

  Scenario: Select Medium with a completed masked code
    Given Size is Small and Masked is checked
    And Default contains 012345 with the report “Value: 012345”
    When I select Medium
    Then Size reads Medium and Default, Grouping and Disabled use 32-pixel cells
    And Custom size keeps four 55-pixel cells
    And all 28 cells show centered Asterisk icons and the report still reads “Value: 012345”
