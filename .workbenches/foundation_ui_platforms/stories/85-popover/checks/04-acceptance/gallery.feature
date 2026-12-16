Feature: Popover in the component gallery

  Scenario: Open Popover
    Given I have the component gallery open
    When I open Popover
    Then Default Open initially displays its explanatory text
    And Form, List, Right click, Custom style, Async submenu, Boundary and Anchor have separate triggers

  Scenario: Open the default trigger
    Given the regular popover is closed
    When I open the default trigger
    Then the panel reads Hello, this is a Popover. beside the trigger

  Scenario: Choose Popup Form
    Given the form is closed
    When I choose Popup Form
    Then the focused form explains that Submit dismisses it

  Scenario: Choose Submit
    Given the form is open
    When I choose Submit
    Then the form closes and focus returns to its trigger

  Scenario: Scroll inside its items
    Given Popup List is open
    When I scroll inside its items
    Then later numbered items appear without moving the page behind it

  Scenario: Right-click Right Click Popover
    Given the secondary trigger is visible
    When I right-click Right Click Popover
    Then the panel opens at the bottom right and offers Dismiss

  Scenario: Choose Dismiss
    Given the secondary panel is open
    When I choose Dismiss
    Then the panel closes and dismissal feedback appears once

  Scenario: Choose Style Popover
    Given the custom trigger is visible
    When I choose Style Popover
    Then the colored background, text, rounded corners and shadow distinguish the panel

  Scenario: Enter Async Submenu
    Given Async Menu is open
    When I enter Async Submenu
    Then Loading... gives way to the numbered loaded items without reopening the parent

  Scenario: Choose Open under With boundary
    Given the bounded trigger is near its pane edge
    When I choose Open under With boundary
    Then the wide panel remains inside that pane

  Scenario: Choose Open under Without
    Given the unbounded example is near the pane edge
    When I choose Open under Without
    Then the panel can extend beyond the pane within the window

  Scenario: Choose an anchor
    Given Arrow is enabled
    When I choose an anchor
    Then the panel points back to the chosen edge of the trigger

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | Show focused content beside a trigger. |
      | Default | Display lightweight contextual content. |
      | Form | Keep focus and controlled open state around a form. |
      | List | Place a scrollable selection list in the popover. |
      | Right click | Open from the secondary mouse button. |
      | Custom style | Customize appearance, radius, and shadow. |
      | Async submenu | Rebuild submenu content after asynchronous loading. |
      | Boundary | Keep a popover inside the pane its trigger sits in, not just the window. |
      | Anchor | Position content from each edge of the trigger. |

  Scenario: Read its entire list
    Given the List popover is open
    When I read its entire list
    Then Item 0 through Item 9 appear in ascending order

  Scenario: Choose Item 7
    Given Item 7 is visible
    When I choose Item 7
    Then the popover closes without a selected item report

  Scenario: Wait one second
    Given Async Submenu reads Loading...
    When I wait one second
    Then Loaded Item 1, Loaded Item 2 and Loaded Item 3 replace Loading... in order

  Scenario: Choose Loaded Item 2
    Given the async submenu is ready
    When I choose Loaded Item 2
    Then the feedback reads You have clicked info: 2

  Scenario: Read the anchor positions
    Given Anchor is visible
    When I inspect the three rows of triggers
    Then TopLeft, TopCenter and TopRight form the first row
    And LeftCenter and RightCenter sit at opposite ends of the second row
    And BottomLeft, BottomCenter and BottomRight form the third row

  Scenario: Open an anchor without an arrow
    Given Arrow is off
    When I choose TopCenter
    Then the panel reads “Popover content” without a pointer
