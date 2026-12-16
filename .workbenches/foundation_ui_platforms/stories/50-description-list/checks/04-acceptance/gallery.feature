Feature: DescriptionList in the component gallery

  Scenario: Open DescriptionList
    Given I have the component gallery open
    When I open DescriptionList
    Then Name shows GPUI Component, Version shows 0.1.0, License shows Apache-2.0 and Author shows Longbridge
    And Repository shows https://github.com/longbridge/gpui-kit and Category shows UI, Desktop, Framework
    And each label has a right rule and only License, Author and Category have a left rule
    And This is a long label for Platform pairs with macOS, Windows, Linux

  Scenario: Enable Vertical
    Given the description is horizontal
    When I enable Vertical
    Then every label moves above its own value and the long platform label still belongs to the three platforms
    And each label has only a bottom rule and the five row rules remain

  Scenario: Enable Bordered
    Given the list has no border
    When I enable Bordered
    Then the outer frame and dividing lines separate complete entries without moving the repository address into the next entry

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
    Then Size reads Medium and Options shows Vertical clear above Bordered checked

  Scenario: Read the Description row
    Given the bordered horizontal layout is visible
    When I read the Description row
    Then the description spans three columns with the three exact paragraphs in visuals.md
    And the middle paragraph emphasizes Button, Input, Table, List, Select and DatePicker in order
    And the last says “You can easily create your native desktop application by using GPUI Component.”

  Scenario: Inspect the divider
    Given the description list is horizontal
    When I inspect the divider
    Then a blank eight-pixel band follows Version, License and Author
    And Repository spans two columns with Category beside it

  Scenario: Disable Bordered
    Given the bordered horizontal layout is visible
    When I disable Bordered
    Then the border disappears and every label stays with its original value
    And no label fill, separator fill or internal rule remains

  Scenario Outline: Set Size to <size>
    Given the original example shows Medium
    And I select <start> in Size
    When I select <size> in Size
    Then the labels and values use <size> and the divider stays below Version, License and Author

    Examples:
      | start  | size   |
      | Medium | XSmall |
      | Medium | Small  |
      | Large  | Medium |
      | Medium | Large  |

  Scenario: Follow the repository link
    Given the horizontal summary shows Repository
    When I activate its address
    Then the desktop receives exactly one link request for https://github.com/longbridge/gpui-kit

  Scenario: Compare the default light layout
    Given the light gallery measures 1141 by 1399 pixels
    When I open DescriptionList
    Then the toolbar and all six rows match the measured positions in visuals.md

  Scenario: Remove borders after stacking labels
    Given I enable Vertical
    When I clear Bordered
    Then Vertical stays checked and every label stays above its value
    And the blank separator stays between Author and Repository
