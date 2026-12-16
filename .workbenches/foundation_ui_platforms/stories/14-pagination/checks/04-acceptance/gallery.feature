Feature: Pagination in the component gallery

  Scenario: Open Pagination
    Given I have the component gallery open
    When I open Pagination
    Then the size is Medium and the sections read Default, Visible Pages, Compact Style and Disabled in order
    And Default selects 5 among 1, …, 4, 5, 6, …, 10
    And Visible Pages selects 1 among 1, 2, 3, 4, 5, …, 50 with Previous disabled
    And Compact Style starts at 3 of 10 with only ChevronLeft and ChevronRight
    And Disabled selects 4 among 1, …, 3, 4, 5, …, 10 with every control muted and disabled

  Scenario: Choose 6 in Default
    Given Default is on 5 and Visible Pages is on 1
    When I choose 6 in Default
    Then only Default moves to 6 after one accepted change
    And 5 and 7 flank the current page and links to 1 and 10 remain

  Scenario: Choose Next in Visible Pages
    Given Visible Pages starts on 1
    When I choose Next in Visible Pages
    Then page 2 becomes current and Previous becomes available
    And Default stays on 5 and Disabled stays on 4

  Scenario: Choose Previous
    Given Visible Pages is on 2
    When I choose Previous
    Then page 1 becomes current and Previous becomes disabled

  Scenario: Choose 50
    Given Visible Pages is on 1
    When I choose 50
    Then 50 becomes current among 1, …, 46, 47, 48, 49, 50 and Next becomes disabled
    And Next leaves 50 current and choosing 1 returns to the first page

  Scenario: Choose the left arrow
    Given Compact Style has just opened on page 3
    When I choose the left arrow
    Then page 2 is current and both arrows remain available

  Scenario: Choose the left arrow again
    Given Compact Style is on page 2
    When I choose the left arrow again
    Then page 1 is current and only the left arrow becomes disabled

  Scenario: Choose the right arrow
    Given Compact Style is on the first page
    When I choose the right arrow
    Then page 2 is current and both arrows become available

  Scenario: Choose page 5 in Disabled
    Given Disabled shows 4
    When I choose page 5 in Disabled
    Then 4 remains current and no other example changes
    And the accepted change count remains zero

  Scenario: Choose a larger size
    Given Default is on 6 and Visible Pages is on 50
    And Compact Style is on its first page and Disabled shows 4
    And I choose Small from XSmall, Small, Medium and Large
    When I choose Large
    Then all four examples grow and Default stays on 6
    And Visible Pages stays on 50 with Next disabled
    And Compact Style keeps its left arrow disabled and its right arrow enabled
    And Disabled stays on 4 with all controls unavailable

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Pagination | Pagination with page navigation, next and previous links. |
      | Visible Pages | Control how many page links remain visible in a larger result set. |
