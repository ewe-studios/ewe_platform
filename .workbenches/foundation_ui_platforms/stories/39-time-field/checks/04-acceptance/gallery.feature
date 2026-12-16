Feature: TimeField in the component gallery

  Scenario: Open TimeField
    Given I have the component gallery open
    When I open TimeField
    Then Default starts at 09:30, With seconds shows 09:30:00 and the twelve-hour example shows 09:30 AM
    And the report under Default reads “Value: 09:30:00”
    And Disabled and Invalid are separate examples

  Scenario: Press Up
    Given the minutes of Default have focus at 09:30
    When I press Up
    Then the minute reads 31 and the hour stays 09
    And the report reads “Value: 09:31:00”

  Scenario: Press Down
    Given the minute segment reads 30
    When I press Down
    Then the minute reads 29

  Scenario: Type 14
    Given the hour segment is selected
    When I type 14
    Then the hour reads 14 and focus advances to minutes

  Scenario: Enter 45
    Given With seconds has its seconds segment active and Default reads 09:30
    When I enter 45
    Then With seconds shows 09:30:45 and the Default report still reads “Value: 09:30:00”

  Scenario: Type p in the period segment
    Given the twelve-hour example shows AM
    When I type p in the period segment
    Then the period changes to PM without changing 9:30

  Scenario: Type a in the period segment
    Given the period is PM
    When I type a in the period segment
    Then the period returns to AM

  Scenario: Try to increment its hour
    Given the disabled time shows 09:30
    When I try to increment its hour
    Then the displayed time stays unchanged

  Scenario: Compare it with Disabled
    Given the invalid example is visible
    When I compare it with Disabled
    Then the error styling remains distinct from the unavailable treatment

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | Edit a time of day segment by segment, on a 24-hour or 12-hour clock. |
      | Default | Up/Down change the selected segment; digits type it and move to the next. |
      | With seconds | Set the precision to edit seconds as well. |
      | 12-hour clock | An AM/PM segment follows the time; type a or p to set it. |
      | Invalid | Show a validation result from the owner. |

  Scenario: Read their initial times
    Given the five time examples are visible
    When I read their initial times
    Then all five show 09:30 with zero seconds wherever seconds appear

  Scenario: Press Up in the seconds segment
    Given With seconds shows 09:30:00 with the seconds segment focused
    When I press Up in the seconds segment
    Then With seconds shows 09:30:01 and Disabled stays at 09:30

  Scenario: Press Left in Default
    Given the minutes in Default have focus
    When I press Left in Default
    Then the hour segment gains focus without a value change

  Scenario: Press Right in Default
    Given the hour segment has focus
    When I press Right in Default
    Then the minute segment gains focus without a value change
