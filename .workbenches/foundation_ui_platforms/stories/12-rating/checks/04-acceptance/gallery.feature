Feature: Rating in the component gallery

  Scenario: Open Rating
    Given I have the component gallery open
    When I open Rating
    Then Default has three filled stars out of five
    And Disabled has two green fills and Color has three green fills
    And Size shows Medium above Default, Disabled and Color in this order
    And each centered row has exactly five stars with dark outlines after the filled stars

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
    And Default and Color keep three and the change count stays constant

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Rating | A simple interactive star rating component. |
      | Default | Select a value directly from the rating. |
      | Disabled | |
      | Color | |

  Scenario: Select the second filled star
    Given Default is at five
    When I select the second filled star
    Then only the first star remains filled in Default and Color

  Scenario: Hover over the fourth star
    Given Default is at three
    When I hover over the fourth star
    Then three stars stay filled and the fourth outline turns gold
    And the fifth outline stays dark and Color keeps three green fills

  Scenario: Move away from the stars
    Given the fourth star is only hovered
    When I move away from the stars
    Then three stars remain filled and both outlines return to dark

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
