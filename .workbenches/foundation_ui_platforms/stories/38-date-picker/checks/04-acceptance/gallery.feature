Feature: DatePicker in the component gallery

  Scenario: Open DatePicker
    Given the current date is 16 December 2026
    When I open DatePicker
    Then Default shows 2026/12/16 and the report reads Value: None
    And the first time example shows the current date and minute without seconds
    And With seconds and the 12-hour clock start empty and both Value reports start at None
    And Disabled dates, Date range, Empty range, Year range and Custom style follow

  Scenario: Choose Yesterday
    Given Default is open on Wednesday December 16, 2026
    When I choose Yesterday
    Then the field reads 2026/12/15 and the report includes 2026-12-15

  Scenario: Use Clear
    Given Default has a date
    When I use Clear
    Then the field reads Select date and the report reads Value: None

  Scenario: Change seconds to 45
    Given the clock shows 09:15:30
    When I change seconds to 45
    Then the seconds field shows 09:15:45 without changing the day

  Scenario: Choose PM
    Given the twelve-hour example shows 9 AM
    When I choose PM
    Then the field shows 09:00 PM and the time report includes 21:00:00

  Scenario: Choose Saturday December 19
    Given the weekend example shows December 2026
    When I choose Saturday December 19
    Then the date does not replace the selected weekday

  Scenario: Choose the fifth
    Given the first five days are unavailable
    When I choose the fifth
    Then the field keeps its value and the sixth remains available

  Scenario: Open Date range
    Given the date is 16 December 2026
    When I open Date range
    Then two consecutive months show the range from December 16 to December 20

  Scenario: Choose Last 7 Days
    Given the range presets are open on 16 December 2026
    When I choose Last 7 Days
    Then the start is December 9 and the end is December 16

  Scenario: Choose the start date
    Given an empty range has no dates
    When I choose the start date
    Then only the first endpoint is set until a second date is chosen

  Scenario: Choose December 14 as the end
    Given December 10 is the start
    When I choose December 14 as the end
    Then the calendar closes and the field shows 2026/12/10 - 2026/12/14

  Scenario: Open the birthday year chooser
    Given the year is 2026
    When I open the birthday year chooser
    Then the available years start at 1927 and stop at 2026

  Scenario: Open the unframed date control
    Given Without appearance is visible
    When I open the unframed date control
    Then the calendar remains usable without the normal field border

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | A date picker to select a date or date range. |
      | Default | Single-date selection with presets and clear action. |
      | Date and time | Edit the time of day below the calendar; changes apply as you make them. |
      | Disabled dates | Matchers can block intervals, ranges, or custom dates. |
      | Date range | Two months with range presets. |
      | Empty range | Empty range with presets. |
      | Year range | Custom year range. |
      | Custom style | Appearance-free input. |

  Scenario: Read the default trigger
    Given the reference date is December 15, 2026
    When I read the default trigger
    Then the date reads 2026/12/15 with Value: None underneath

  Scenario: Choose Last Week
    Given today is December 16, 2026
    When I choose Last Week
    Then the default field reads 2026/12/09

  Scenario: Choose Last Month
    Given today is December 16, 2026
    When I choose Last Month
    Then the default field reads 2026/11/16

  Scenario: Choose Last 14 Days
    Given the current day is December 16, 2026
    When I choose Last 14 Days
    Then December 2 to December 16 becomes the selected range

  Scenario: Choose Last 30 Days
    Given the current day is December 16, 2026
    When I choose Last 30 Days
    Then November 16 to December 16 becomes the selected range

  Scenario: Choose Last 90 Days
    Given the current day is December 16, 2026
    When I choose Last 90 Days
    Then September 17 to December 16 becomes the selected range

  Scenario: Select December 16 with seconds
    Given the empty seconds example is open
    When I select December 16 with seconds
    Then the field shows December 16 with 09:00:00

  Scenario: Open Empty range
    Given the empty range control reads Range mode picker
    When I open Empty range
    Then one month appears without a selected endpoint

  Scenario: Compare the three Disabled dates examples
    Given the date is December 16, 2026
    When I compare the three Disabled dates examples
    Then the first accepts December 16 through 21 and excludes December 15 and 22
    And the second shows 2026-12-15 and blocks December 16 through 23
    And the third blocks days one through five each month
