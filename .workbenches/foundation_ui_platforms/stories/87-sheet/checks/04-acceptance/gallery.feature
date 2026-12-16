Feature: Sheet in the component gallery

  Scenario: Open Sheet
    Given I have the component gallery open
    When I open Sheet
    Then Options precedes Placement with Left Sheet..., Top Sheet..., Right Sheet... and Bottom Sheet... in order
    And Scrollable Sheet and Focus back test follow

  Scenario: Choose Left Sheet
    Given the window has no sheet
    When I choose Left Sheet...
    Then Sheet Title enters from the left and shows Your Name and Date of Birth
    And the sheet is 400 pixels wide when the window has enough space

  Scenario: Choose Top Sheet
    Given the window has no sheet
    When I choose Top Sheet...
    Then the sheet attaches to the upper edge
    And the sheet is 540 pixels high when the window has enough space

  Scenario: Choose Right Sheet
    Given the window has no sheet
    When I choose Right Sheet...
    Then the sheet attaches to the right edge
    And the sheet is 400 pixels wide when the window has enough space

  Scenario: Choose Bottom Sheet
    Given the window has no sheet
    When I choose Bottom Sheet...
    Then the sheet attaches to the bottom edge
    And the sheet is 540 pixels high when the window has enough space

  Scenario: Search for Sushi
    Given a sheet is open
    When I search for Sushi
    Then only Sushi (Japan) remains among matching foods
    And mixed case gives the same result

  Scenario: Read the list
    Given a food search has no match
    When I read the list
    Then a centred 50-pixel Inbox above No matches found replaces all food rows

  Scenario: Choose the food
    Given Sushi (Japan) is visible
    When I choose the food
    Then Check marks the confirmed row
    And the selection report reads “You have selected: Sushi (Japan)”

  Scenario: Choose Test Notification
    Given the form is open
    When I choose Test Notification
    Then the notification reads Hello this is message from Sheet.

  Scenario: Choose Open Confirm Dialog
    Given the sheet has a draft
    When I choose Open Confirm Dialog
    Then the alert reads “Confirm dialog opened from sheet.” with only OK

  Scenario: Choose Cancel
    Given I opened Right Sheet... and see the sheet footer without a dialog
    When I choose Cancel
    Then the sheet closes without an alert notification and Right Sheet... regains focus

  Scenario: Choose Confirm
    Given the sheet footer has focus without a dialog
    When I choose Confirm
    Then the sheet closes without the alert notification

  Scenario: Scroll inside the sheet
    Given Scrollable Sheet... opens a 350-pixel right panel with 150 lines of “This is a scrollable sheet.”
    When I scroll inside the sheet
    Then later lines appear without changing the page behind it

  Scenario: Click the overlay
    Given Close on overlay click is off
    When I click the overlay
    Then the sheet remains open

  Scenario: Close the sheet
    Given the focus test field contained Draft and had focus immediately before the sheet opened
    When I close the sheet
    Then focus returns to the original field with the draft intact

  Scenario: Choose Test Action
    Given the sheet is closed
    When I choose Test Action
    Then the notification reads “You have clicked the TestAction.” once

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | Sheet for open a popup in the edge of the window |
      | Placement | Open a sheet from any edge of the window. |

  Scenario: Read Sheet Options
    Given the gallery has just opened
    When I read Sheet Options
    Then Overlay and Close on overlay click are both checked

  Scenario: Click outside the right sheet
    Given Right Sheet... had focus when I opened its sheet with default settings
    When I click outside the right sheet
    Then the sheet closes and focus returns to Right Sheet...

  Scenario: Scroll to its last paragraph
    Given the scrollable sheet opens
    When I scroll to its last paragraph
    Then line 150 is fully visible and line 1 leaves the viewport
    And the gallery remains fixed

  Scenario: Accept the alert above the sheet
    Given the confirmation alert is open above a completed name field
    When I choose OK
    Then the alert closes with “You have pressed ok.”
    And the sheet stays open with the same name

  Scenario: Press Heart without choosing a food
    Given Sushi (Japan) is visible and no food has been confirmed
    When I press the Heart beside Sushi (Japan)
    Then the sheet stays open without a confirmation check beside Sushi (Japan)
    And no “You have selected:” report appears

  Scenario: Cancel the alert above the sheet
    Given I open Right Sheet... and type Ada into Your Name
    And I choose Open Confirm Dialog and see only OK
    When I press Escape once
    Then the alert closes with “You have pressed cancel.”
    And the right sheet stays open with Ada in Your Name
    And no success notice appears
