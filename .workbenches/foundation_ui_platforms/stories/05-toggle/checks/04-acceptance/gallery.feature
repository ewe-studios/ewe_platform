Feature: Toggle in the component gallery

  Scenario: Open Toggle
    Given I have the component gallery open
    When I open Toggle
    Then one Size menu reads "Size: Medium" above Default
    And Preview starts selected and the Star icon starts clear
    And Ghost and Outline each show only Bell, Inbox and Check in that order
    And Bold, Italic and Code form a connected text group without a summary
    And Week alone is selected in the joined Day, Week and Month row
    And Compact, Comfortable and Spacious form a separate clear row

  Scenario: Activate Preview
    Given Preview is selected
    When I activate Preview
    Then Preview clears and Favorite stays unchanged

  Scenario: Activate the favorite icon
    Given Favorite is clear
    When I activate the favorite icon
    Then Favorite becomes selected without changing Preview

  Scenario: Choose Italic
    Given Bold is selected
    When I choose Italic
    Then Bold and Italic are selected together and Code stays clear

  Scenario: Clear Bold
    Given Bold and Italic are selected
    When I clear Bold
    Then Italic remains selected

  Scenario: Choose Month
    Given Week is selected
    When I choose Month
    Then only Month is selected in the period group

  Scenario: Choose Week again
    Given Week is selected
    When I choose Week again
    Then the period group has no selected item

  Scenario: Choose Comfortable
    Given the density group is clear
    When I choose Comfortable
    Then only Comfortable is selected and the period group retains its selection

  Scenario: Choose Spacious
    Given Comfortable is selected
    When I choose Spacious
    Then Spacious replaces Comfortable without changing the formatting group

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | Turn an option on or off, alone or in a group. |
      | Default | Text and icon toggles with clear selected states. |
      | Variants | Ghost and outline treatments for different surfaces. |
      | Group | Connected toggles keep related choices together. |
      | Single selection | One item at a time. Selecting the chosen item again clears it. |

  Scenario: Check the remaining toggle states
    Given the examples have just opened
    When I check the remaining toggle states
    Then Ghost and Outline each show Bell, Inbox and Check with all six clear
    And Bold, Italic and Code also start clear

  Scenario: Select Bold
    Given the formatting group is clear
    When I select Bold
    Then only Bold is pressed without changing the selected Week or Preview

  Scenario: Select Code
    Given Bold and Italic are pressed
    When I select Code
    Then all three remain pressed while the period selection stays unchanged

  Scenario: Clear Code
    Given all three formatting controls are pressed
    When I clear Code
    Then Bold and Italic stay pressed

  Scenario: Press Bell in Ghost
    Given Ghost and Outline are clear
    When I press Bell in Ghost
    Then only the Ghost bell gains a pressed state and Outline stays clear
    And Ghost Bell has the Preview fill without a border

  Scenario: Press Inbox in Outline
    Given Ghost Bell is pressed
    When I press Inbox in Outline
    Then Outline Inbox and Ghost Bell are both pressed
    And both have the Preview fill and only Outline Inbox has an outline among those two

  Scenario: Select the first density
    Given Week is selected and the density choices read Compact, Comfortable and Spacious with none selected
    When I choose Compact
    Then only Compact is selected in the density group and Week stays selected

  Scenario: Clear the first density
    Given Compact and Week are selected
    When I choose Compact again
    Then no density is selected and Week stays selected
    And Star and both Bell, Inbox and Check rows retain their icons, borders and pressed states
