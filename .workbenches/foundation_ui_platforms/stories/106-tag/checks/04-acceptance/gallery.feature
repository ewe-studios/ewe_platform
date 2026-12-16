Feature: Tag in the component gallery

  Background:
    Given I open the English gallery in Local or signed Server mode
    And the root font size is 16 pixels with room for the full Colors block

  Scenario: Open Tag
    Given I have the component gallery open
    When I open Tag
    Then the page title is Tag and the button reads "Size: Medium"
    And the only sections are Default, Outline, Rounded, Square and Colors in that order
    And I see 44 text tags without icons or individual actions
    And Default and Outline each show Tag, Secondary, Danger, Success, Warning, Info and Custom in order
    And the outlined tags use colored edges and the matching label colors without the filled backgrounds

  Scenario: Compare the six matching labels
    Given Rounded and Square are visible
    When I compare the six matching labels
    Then the two sets have the same semantic colors in the same order with distinct corner shapes

  Scenario: Choose Small
    Given the size menu shows Medium
    When I choose Small
    Then the adjustable tags shrink without changing their text or semantic color
    And all 44 tags shrink from 25 to 18.5 logical pixels in height before rounding
    And Colors wraps within 640 pixels with 8 pixel gaps
    And the button reads "Size: Small"

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | A short item that can be used to categorize or label content. |

  Scenario: Check where Custom appears
    Given all five groups are visible
    When I check where Custom appears
    Then only Default and Outline include Custom

  Scenario: Choose Large for tags
    Given the gallery shows all five tag groups at Medium
    When I choose Large for tags
    Then the page title is Tag and the button reads "Size: Large"
    And the only sections are Default, Outline, Rounded, Square and Colors in that order
    And I see 44 text tags without icons or individual actions
    And Default, Outline, Rounded, Square and Colors grow and retain their original labels
    And each tag measures 27.5 logical pixels high before rounding

  Scenario: Read Colors across wrapped lines
    Given Colors is visible
    When I read the tags in row order
    Then Neutral, Red, Orange, Amber, Yellow, Lime, Green, Emerald, Teal and Cyan fill the first line
    And Sky, Blue, Indigo, Violet, Purple, Fuchsia, Pink and Rose fill the second line
    And Gray is absent and each label occurs once
