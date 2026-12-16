Feature: Tag in the component gallery

  Scenario: Open Tag
    Given I have the component gallery open
    When I open Tag
    Then Default and Outline each show Tag, Secondary, Danger, Success, Warning, Info and Custom in order
    And the outlined tags use colored edges and the matching label colors without the filled backgrounds

  Scenario: Compare the six matching labels
    Given Rounded and Square are visible
    When I compare the six matching labels
    Then the two sets have the same semantic colors in the same order with distinct corner shapes

  Scenario: Choose Small
    Given the size menu shows Medium
    When I choose Small
    Then the adjustable tags shrink without changing their text or semantic color
    And the color examples stay within their row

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
    Given the gallery shows all five tag groups
    When I choose Large for tags
    Then Default, Outline, Rounded, Square and Colors grow and retain their original labels

  Scenario: Read Colors across wrapped lines
    Given Colors is visible
    When I read the tags in row order
    Then Neutral, Red, Orange, Amber, Yellow, Lime, Green, Emerald and Teal appear first
    And Cyan, Sky, Blue, Indigo, Violet, Purple, Fuchsia, Pink and Rose follow
    And Gray is absent and each label occurs once
