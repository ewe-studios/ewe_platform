Feature: DescriptionList in the component gallery

  Scenario: Open DescriptionList
    Given I have the component gallery open
    When I open DescriptionList
    Then Name shows GPUI Component, Version shows 0.1.0, License shows Apache-2.0 and Author shows Longbridge
    And Repository shows https://github.com/longbridge/gpui-kit and Category shows UI, Desktop, Framework
    And This is a long label for Platform pairs with macOS, Windows, Linux

  Scenario: Enable Vertical
    Given the description is horizontal
    When I enable Vertical
    Then every label moves above its own value and the long platform label still belongs to the three platforms

  Scenario: Enable Bordered
    Given the list has no border
    When I enable Bordered
    Then the new dividing lines separate complete entries without moving the repository address into the next entry

  Scenario: Disable Vertical
    Given the list is vertical and bordered
    When I disable Vertical
    Then the entries return to horizontal pairs with the borders retained

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | Present labels and values in a structured summary. |

  Scenario: Read Options for DescriptionList
    Given the example is untouched
    When I read Options for DescriptionList
    Then Size reads Medium, Bordered is checked and Vertical is clear

  Scenario: Read the Description row
    Given the bordered horizontal layout is visible
    When I read the Description row
    Then the description spans three columns with three paragraphs
    And the middle paragraph emphasizes Button, Input, Table, List, Select and DatePicker in order
    And the last says “You can easily create your native desktop application by using GPUI Component.”

  Scenario: Inspect the divider
    Given the description list is horizontal
    When I inspect the divider
    Then a rule follows Version, License and Author
    And Repository spans two columns with Category beside it

  Scenario: Disable Bordered
    Given the bordered horizontal layout is visible
    When I disable Bordered
    Then the border disappears and every label stays with its original value

  Scenario Outline: Set Size to <size>
    Given the original example shows Medium
    When I select <size> in Size
    Then the labels and values use <size> and the divider stays below Version, License and Author

    Examples:
      | size |
      | XSmall |
      | Small |
      | Medium |
      | Large |
