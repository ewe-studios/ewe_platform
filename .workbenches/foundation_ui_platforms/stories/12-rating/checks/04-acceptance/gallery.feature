Feature: Rating in the component gallery

  Scenario: Open Rating
    Given I have the component gallery open
    When I open Rating
    Then Default has three filled stars out of five
    And Disabled has two and Color uses the current rating with a different color

  Scenario: Select the fifth star
    Given Default is at three
    When I select the fifth star
    Then all five stars fill in Default and Color while Disabled stays at two

  Scenario: Select the first star
    Given Default is at five
    When I select the first star
    Then all five stars clear in Default and Color while Disabled keeps two green stars

  Scenario: Click its fourth star
    Given Disabled is at two
    When I click its fourth star
    Then the disabled rating stays at two

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | A simple interactive star rating component. |
      | Default | Select a value directly from the rating. |

  Scenario: Select the second filled star
    Given Default is at five
    When I select the second filled star
    Then only the first star remains filled in Default and Color

  Scenario: Hover over the fourth star
    Given Default is at three
    When I hover over the fourth star
    Then the first four stars gain emphasis without changing the Color selection

  Scenario: Move away from the stars
    Given the fourth star is only hovered
    When I move away from the stars
    Then three stars remain filled

  Scenario: Enlarge the star examples
    Given Size is Medium and Default and Color each have four filled stars
    When I select Large
    Then all three rows show larger stars
    And Default and Color keep four filled stars while Disabled keeps two

  Scenario: Change Color independently
    Given Default and Color have three filled stars
    When I click the fifth star in Color
    Then Color shows five filled green stars
    And Default keeps three filled stars and Disabled keeps two

  Scenario: Change Default after choosing a different Color rating
    Given Default has three filled stars and Color has five
    When I select the fourth star in Default
    Then Default and Color each show four filled stars
    And Disabled keeps two filled green stars
