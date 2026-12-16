Feature: Popover in the component gallery

  Scenario: Open Popover
    Given I have the component gallery open
    When I open Popover
    Then only Default Open displays “This popover is open by default when first rendered.”
    And Popover sits left of Default Open without a Close button
    And at 1141 by 1399 the rounded white surface measures 402 by 50 pixels inside the outer ring
    And its left edge aligns with Default Open four pixels below the button
    And Escape removes the message and reopening restores it once without the greeting
    And Form, List, Right click, Custom style, Async submenu, Boundary and Anchor have separate triggers

  Scenario: Open the default trigger
    Given the regular popover is closed
    When I open the default trigger
    Then the 400 pixel panel reads “Hello, this is a Popover.” above a horizontal divider
    And below it I read “You can put any content here, including text,buttons, forms, and more.”

  Scenario: Choose Popup Form
    Given the form is closed
    When I choose Popup Form
    Then “This is a form container.” precedes “Click submit to dismiss the popover.”
    And the input has focus above the primary Submit button
    And Escape keeps my draft without submission when I reopen the form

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
    Then the panel opens below the trigger with their left edges aligned when space permits
    And “Hello, this is a Popover on the Bottom Right.” precedes a divider and Dismiss
    And a primary click on the closed trigger does not open it

  Scenario: Choose Dismiss
    Given the secondary panel is open
    When I choose Dismiss
    Then the panel closes and “You have clicked dismiss via DismissEvent.” appears once

  Scenario: Choose Style Popover
    Given the custom trigger is visible
    When I choose Style Popover
    Then I read “A styled Popover with custom background and text color.”
    And the panel uses primary fill, primary foreground, half the theme radius and shadow_2xl

  Scenario: Enter Async Submenu
    Given Async Menu has just opened with Copy, a separator and Async Submenu in order
    When I enter Async Submenu
    Then Loading... rejects activation until one second after the parent opens

  Scenario: Enter the submenu after the delay
    Given Async Menu has been open for two seconds
    When I enter Async Submenu
    Then Loaded Item 1, Loaded Item 2 and Loaded Item 3 appear immediately in order
    And no loading line appears

  Scenario: Choose Copy in Async Menu
    Given Async Menu shows Copy above a divider and Async Submenu below it
    When I choose Copy
    Then “You have clicked copy” appears below the trigger

  Scenario: Choose Open under With boundary
    Given the bounded trigger is near its pane edge
    When I choose Open under With boundary
    Then the panel reads “Opens leftward from the trigger, wider than the room.” inside all four pane edges

  Scenario: Choose Open under Without
    Given the unbounded example is near the pane edge
    When I choose Open under Without
    Then the same panel extends left of the pane but stays inside the window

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
    Then exactly Item 0 through Item 9 appear in ascending order
    And typing 7 keeps all ten rows and search focus

  Scenario: Choose Item 7
    Given Item 7 is visible
    When I choose Item 7
    Then the popover closes without a selected item report

  Scenario: Wait one second
    Given I enter Async Submenu immediately after opening Async Menu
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

  Scenario: Keep the open panel inside the right pane
    Given the window measures 728 by 881 points with the sidebar hidden
    And the Boundary panes have equal widths and a 16 point gap
    When I choose Open under With boundary
    Then the panel appears below Open at about 372 points from the window left
    And the first line reads “Opens leftward from the”
    And the second line reads “trigger, wider than the room.”
    And the panel stays inside the right pane

  Scenario: Allow the left panel to cross the pane edge
    Given the window measures 728 by 881 points with the sidebar hidden
    When I choose Open under Without
    Then the panel appears below Open about 7 points from the window left
    And its left edge crosses the pane border
    And the message wraps after “the” and remains fully visible

  Scenario: Point up from below TopCenter
    Given the window measures 728 by 881 points with the sidebar hidden
    And Arrow is on
    When I choose TopCenter
    Then the panel shows “Popover content” below the button
    And the panel measures about 146 points across
    And the triangle points up at the button center about 364 points from the window left
