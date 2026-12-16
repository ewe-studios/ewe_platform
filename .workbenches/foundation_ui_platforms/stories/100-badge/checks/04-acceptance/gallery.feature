Feature: Badge in the component gallery

  Scenario: Open Badge
    Given I have the component gallery open
    When I open Badge
    Then Icon shows 3 on Bell and 99+ on Inbox for the count of 103
    And Count shows the same values over the first and second portraits
    And Count overlays two portraits while Icon overlays icons

  Scenario: Compare the two markers
    Given Badge icon is visible
    When I compare the two markers
    Then a cyan check and yellow star appear on separate portraits
    And Dot shows one small marker without a number

  Scenario: Compare Color and Nested
    Given the Color section is visible
    When I compare Color and Nested
    Then the blue count shows 3 and the green dot has no numeral
    And the nested examples keep their distinct outer and inner markers without hiding the portraits

  Scenario: Select a larger size
    Given the size menu shows Medium
    When I select a larger size
    Then the host icons and adjustable portraits grow and their badges stay attached to the same corners

  Scenario: Read the dot over the first portrait
    Given Dot is visible
    When I read the dot over the first portrait
    Then the single dot contains no numeral even though the count is one

  Scenario: Compare the outer and inner badges from left to right
    Given all four nested portraits are visible
    When I compare the outer and inner badges from left to right
    Then the combinations appear in this order
      | Portrait | Outer | Inner |
      | 5518 | 99+ for 212 | Cyan check |
      | 20092316 | Green 2 | Yellow star |
      | 22312482 | Green 3 | Green asterisk |
      | 150917089 | Dot | Red sun |

  Scenario: Compare Badge icon with Count
    Given the first two portrait examples are visible
    When I compare Badge icon with Count
    Then the cyan check overlays the first Count portrait and the yellow star overlays the third Avatar portrait

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | A red dot that indicates the number of unread messages. |

  Scenario Outline: Set Size to <size>
    Given the original example shows Medium
    When I select <size> in Size
    Then Bell and Inbox use <size>
    And the first two outer badges in Nested stay Large
    And the second nested portrait stays Large and the last stays Small
    And the first and third nested portraits use <size>

    Examples:
      | size |
      | XSmall |
      | Small |
      | Medium |
      | Large |

  Scenario: Read the example groups from top to bottom
    Given Badge opens in the light theme at Medium
    When I inspect the full gallery page
    Then Icon, Count, Badge icon, Dot, Color and Nested each appear once in that order
    And each group centers its examples inside its own bordered box
    And only the Size trigger appears above the six groups
    And no Inbox command, Clear button, Document pin or Reset button appears

  Scenario: Inspect the markers on the actual pictures
    Given Badge opens in English at Medium
    When I compare the portraits and their markers
    Then Count shows portraits 5518 and 28998859 with red 3 and 99+ at the upper right
    And Badge icon shows portraits 5518 and 20092316 with cyan Check and yellow Star at the lower right
    And Dot and both Color examples show portrait 5518
    And the four Nested examples keep counts or dots above symbols on the right
    And every picture shows its original image instead of initials or an empty circle

  Scenario: Open the Size menu
    Given Size reads Medium
    When I open Size
    Then the menu offers XSmall, Small, Medium and Large in order
    And only Medium has the selection mark
