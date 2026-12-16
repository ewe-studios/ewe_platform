Feature: OtpInput in the component gallery

  Scenario: Open OtpInput
    Given I have the component gallery open
    When I open OtpInput
    Then Default has six empty positions without a completed value and Masked starts checked
    And Grouping shows the grouped code examples, Custom size has distinct cells and Disabled retains a populated code

  Scenario: Type 012345
    Given the empty six-cell code has focus with Masked off
    When I type 012345
    Then the cells read 0, 1, 2, 3, 4 and 5 in order and the value retains its leading zero

  Scenario: Press Backspace at the end
    Given Default has completed 012345
    When I press Backspace at the end
    Then the last digit clears without moving the first five and the last complete report stays 012345

  Scenario: Enable Masked
    Given a six-digit code is set
    When I enable Masked
    Then the code cells conceal each digit without losing the entered code

  Scenario: Turn Masked off
    Given the code is masked
    When I turn Masked off
    Then the same digits reappear in their original positions

  Scenario: Compare grouping
    Given the grouped examples are visible
    When I compare grouping
    Then the one-group and three-group layouts preserve six digits and their original order

  Scenario: Try to replace the first digit
    Given the disabled example contains 123456
    When I try to replace the first digit
    Then all six digits remain unchanged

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
    When I type a seventh digit
    Then the stored code stays 012345

  Scenario: Type １２３
    Given the empty unmasked field has focus
    When I type １２３
    Then the first three cells show 1, 2 and 3 in order

  Scenario: Paste a copied six-digit code
    Given the empty default field has focus
    When I paste a copied six-digit code
    Then all six positions remain empty

  Scenario: Type a letter
    Given three digits are present
    When I type a letter
    Then no additional cell fills

  Scenario: Enlarge the standard cells
    Given Size is Medium and Masked is off
    When I select Large
    Then the cells in Default, Grouping and Disabled grow
    And Custom size still shows 6543 in four 55-pixel cells
