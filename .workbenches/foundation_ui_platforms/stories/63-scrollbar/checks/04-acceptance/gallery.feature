Feature: Scrollbar in the component gallery

  Scenario: Open Scrollbar
    Given I have the component gallery open
    When I open Scrollbar
    Then Options sits above a bordered scrolling region
    And Item 0 starts the sequence of evenly spaced gray rows
    And the numbers increase by one without gaps
    And at 1141 by 1399 pixels the frame measures 854 by 1162 pixels
    And Item 0 through Item 22 fit above the clipped next strip

  Scenario: Open Dataset
    Given Options is open
    When I open Dataset
    Then Standard is checked and Wide, Stress and Short are available in that order
    And Dataset and Placement each have a right chevron
    And only BottomRight has a check in Placement

  Scenario: Scroll to the last row
    Given Wide is selected
    When I scroll to the last row
    Then the last row reads Item 99 and there is no Item 100

  Scenario: Scroll to the bottom of Stress
    Given Stress is selected
    When I scroll to the bottom of Stress
    Then the last row reads Item 499999

  Scenario: Scroll to the bottom of Standard
    Given Standard is selected
    When I scroll to the bottom of Standard
    Then the last row reads Item 4999

  Scenario: Select Short
    Given the window fits more than five rows
    When I select Short
    Then only Item 0 through Item 4 appear and vertical scrolling cannot expose another row
    And horizontal scrolling remains available

  Scenario: Change Placement to TopLeft
    Given Wide and BottomRight are selected
    When I change Placement to TopLeft
    Then the horizontal bar moves to the top and the vertical bar moves left

  Scenario: Choose TopRight
    Given TopLeft is selected
    When I choose TopRight
    Then the top bar stays and the vertical bar moves right

  Scenario: Choose BottomLeft
    Given TopRight is selected
    When I choose BottomLeft
    Then the horizontal bar moves to the bottom and the vertical bar moves left

  Scenario: Choose BottomRight
    Given BottomLeft is selected
    When I choose BottomRight
    Then the bottom bar stays and the vertical bar moves right
    And the selected dataset stays unchanged

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Scrollbar | Add scrollbar to a scrollable element. |

  Scenario: Compare horizontal travel
    Given the viewport has the same width for each dataset
    When I compare the scrollable row sizes
    Then each row occupies 50 pixels vertically
    And Standard rows are 3000 pixels wide and Wide, Stress and Short rows are each 10000 pixels wide
