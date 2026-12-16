Feature: Calendar in the component gallery

  Scenario: Open Calendar
    Given today is Wednesday December 16, 2026
    When I open Calendar
    Then Single month shows December 2026
    And Multiple months shows December 2026, January 2027 and February 2027 in order
    And Disabled dates shows a separate December grid
    And each grid group has one ChevronLeft and one ChevronRight in English
    And no fourth example, reset button or example chooser appears

  Scenario: Select December 15 in Single month
    Given December 2026 is visible
    When I select December 15 in Single month
    Then only the chosen day becomes selected in that example

  Scenario: Choose next month
    Given Single month shows December 2026
    When I choose next month
    Then January 2027 appears and the other examples retain their month headings

  Scenario: Choose previous month
    Given Single month shows January 2027
    When I choose previous month
    Then December 2026 returns

  Scenario: Select Tuesday December 15
    Given the disabled example shows December 2026
    When I select Tuesday December 15
    Then the day accepts selection

  Scenario: Choose Wednesday December 16
    Given December 15 is selected in Disabled dates
    When I choose Wednesday December 16
    Then December 15 stays selected and the blocked day rejects keyboard focus and activation

  Scenario: Choose Saturday December 19
    Given December 15 is selected in Disabled dates
    When I choose Saturday December 19
    Then December 15 stays selected and the blocked day rejects keyboard focus and activation

  Scenario: Choose Sunday December 20
    Given December 15 is selected in Disabled dates
    When I choose Sunday December 20
    Then December 15 stays selected and the blocked day rejects keyboard focus and activation

  Scenario: Select February 29
    Given February 2028 is visible
    When I select February 29
    Then the leap day becomes selected and the grid keeps its weekday alignment

  Scenario: Inspect the first week in Single month
    Given today is December 16, 2026
    When I inspect the first week in Single month
    Then Sunday November 29 and Monday November 30 precede Tuesday December 1
    And December 16 has the today treatment

  Scenario: Compare the adjacent days
    Given December 15 is selected and today is December 16
    When I compare the adjacent days
    Then only December 15 has the selection treatment and December 16 still identifies today

  Scenario: Advance the three-month view
    Given the three months start at December 2026
    When I advance the three-month view
    Then January, February and March 2027 replace the three headings in order
    And Single month and Disabled dates stay in December 2026

  Scenario: Scroll the three-month example horizontally
    Given the viewport clips the last month
    When I scroll the three-month example horizontally
    Then the February 2027 grid becomes readable without moving the other examples

  Scenario: Open the month heading
    Given December 2026 is visible
    When I open the month heading
    Then January through December appear in three columns with only December active
    And both paging arrows reject focus and activation

  Scenario: Choose February
    Given the month choices for 2026 are open
    When I choose February
    Then February 2026 returns to the day grid without changing the other calendars

  Scenario: Open the year heading
    Given December 2026 is visible
    When I open the year heading
    Then twenty years from 2016 through 2035 appear in five columns with only 2026 active

  Scenario: Choose 2028
    Given the year list includes 2028
    When I choose 2028
    Then the calendar shows December 2028 without changing the other two calendars

  Scenario: Inspect the final week
    Given the February 2028 grid is visible
    When I inspect the final week
    Then Tuesday February 29 follows Monday February 28 and precedes Wednesday March 1

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | A calendar to select a date or date range. |
      | Single month | Single-date selection. |
      | Multiple months | Three months shown together. |
      | Disabled dates | Recurring unavailable weekdays. |

  Scenario: Check all three initial grids
    Given the reference day is December 16, 2026
    When I check all three initial grids
    Then today stands out without a selected date in any grid

  Scenario: Move right one day
    Given Tuesday December 15 has keyboard focus
    When I move right one day
    Then focus reaches Wednesday December 16 without selecting it

  Scenario: Move down one week
    Given Tuesday December 15 has keyboard focus
    When I move down one week
    Then focus reaches Tuesday December 22

  Scenario: Move up one week
    Given Tuesday December 22 has keyboard focus
    When I move up one week
    Then focus returns to Tuesday December 15

  Scenario: Press Space on December 15
    Given December 15 has keyboard focus
    When I press Space on December 15
    Then the selected date becomes December 15 and the other examples retain their values
