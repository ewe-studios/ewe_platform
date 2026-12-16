Feature: Dialog in the component gallery

  Scenario: Open Dialog
    Given I have the component gallery open
    When I open Dialog
    Then Default, Custom actions, Scrollable, Data table and Without title appear in order
    And Padding, Custom style, Custom content and Selectable text follow
    And on desktop Focus return check and Run Action come last

  Scenario: Choose Open Dialog
    Given the name, selection and birth date are empty
    When I choose Open Dialog
    Then Basic Dialog shows Your Name, Please select, Date of Birth, Open Other Dialog, Cancel and Confirm

  Scenario: Choose Open Other Dialog
    Given Basic Dialog is open
    When I choose Open Other Dialog
    Then Other Dialog appears above the original with “This is another dialog.”

  Scenario: Close the top dialog
    Given Other Dialog is open
    When I close the top dialog
    Then the original form returns with the entered name and date intact

  Scenario: Choose Confirm
    Given I enter “ada” and set the date to 2000-01-01
    When I choose Confirm
    Then the dialog closes with “You have pressed confirm.”
    And the story saves “Hello, ada, date: ” followed by the formatted date without displaying the greeting

  Scenario: Close the dialog
    Given the focus field contains “keep me” and its dialog is open
    When I close the dialog
    Then focus returns and the draft still reads “keep me”

  Scenario: Choose Run Action
    Given the empty field shows “Type before opening a dialog” before opening and after Cancel
    And Run Action shows “Verify actions still dispatch after a dialog closes.” on hover both times
    When I choose Run Action
    Then the feedback reads “You have clicked the TestAction.”

  Scenario: Choose Dialog without Title
    Given Without title is visible
    When I choose Dialog without Title
    Then no heading or footer appears
    And the body reads “This is a dialog without title, you can use it when the title is not necessary.”

  Scenario: Choose Later
    Given Custom Buttons shows TriangleAlert above “Update successful, we need to restart the application.”
    And Later and Restart Now appear in that order
    When I choose Later
    Then the feedback reads “You have pressed later.”

  Scenario: Choose Restart Now
    Given Custom Buttons shows TriangleAlert above “Update successful, we need to restart the application.”
    And Later and Restart Now appear in that order
    When I choose Restart Now
    Then the feedback reads “You have pressed restart.”

  Scenario: Scroll its long text
    Given Dialog with scrollbar is open
    When I scroll its long text
    Then the Kit readme scrolls inside the 720 by 600 pixel dialog
    And Cancel and Confirm remain reachable without moving the gallery

  Scenario: Choose Table Dialog
    Given the example list is visible
    When I choose Table Dialog
    Then Dialog with Table requests 800 by 600 pixels and shows 200 records
    And the first and last records match
      | ID | Name | Email | Role | Status |
      | 0 | User 0 | user-0@mail.com | User | Active |
      | 199 | User 199 | user-199@mail.com | User | Active |

  Scenario: Open Custom Width (400px)
    Given the custom width example is visible
    When I open Custom Width (400px)
    Then Custom Width measures 400 pixels and shows “This dialog has a custom width of 400px.”
    And Cancel and Done have equal widths

  Scenario: Select part of a paragraph
    Given TextView Dialog shows “This is a dialog with a selectable TextView in it. This text should be selectable.”
    And the paragraph has no selection
    And the clipboard contains “before”
    When I drag from the start of the paragraph to the gap between “This is” and the following space
    Then only the first seven characters “This is” are highlighted
    And the following space and the rest of the paragraph remain unselected
    And neither the heading nor the footer is highlighted
    And the clipboard still contains “before”

  Scenario: Copy the selected paragraph prefix
    Given TextView Dialog shows “This is a dialog with a selectable TextView in it. This text should be selectable.”
    And only the first seven characters “This is” are highlighted
    And the clipboard contains “before”
    When I press Command+C
    Then the clipboard contains exactly “This is” without a trailing space or newline
    And only “This is” remains highlighted in the open dialog

  Scenario: Click outside the dialog
    Given Close on overlay click is disabled
    When I click outside the dialog
    Then Basic Dialog stays open with Cancel available and no confirmation

  Scenario: Press Escape
    Given Keyboard dismissal is disabled
    When I press Escape
    Then Basic Dialog stays open with Cancel available and no confirmation

  Scenario: Read Entrance
    Given the Options menu is open
    When I read Entrance
    Then Slide down, Fade, Fade and slide and No animation are separate choices

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | Present focused content above the current view. |
      | Default | Compose form controls and footer actions. |
      | Custom actions | Replace the default footer actions. |
      | Scrollable | Keep long content inside a fixed dialog size. |
      | Data table | Embed a full interactive component. |
      | Without title | Render content without a heading. |
      | Padding | Control spacing around dialog content. |
      | Custom style | Customize color, radius, and foreground. |
      | Custom content | Compose header, body, and footer explicitly. |
      | Selectable text | Embed selectable rich text. |

  Scenario: Open Custom Paddings
    Given Padding is visible
    When I choose Custom Paddings
    Then the heading reads Custom Dialog Title
    And the same inset separates all four edges from the content
    And the body reads
      """
      This is a custom dialog content, we can use paddings to control the layout and spacing within the dialog.
      """

  Scenario: Open Custom Dialog Style
    Given Custom style is visible
    When I choose Custom Dialog Style
    Then Custom Dialog Title appears above “This is a custom dialog content.”
    And the cyan surface uses the theme’s large corner radius and information foreground color

  Scenario: Read Dialog Options
    Given the page has just opened
    When I read Dialog Options
    Then Overlay, Close on overlay click, Close button and Keyboard are checked
    And Entrance starts at Slide down

  Scenario: Press Escape with Keyboard enabled
    Given Basic Dialog opens with the default settings
    When I press Escape with Keyboard enabled
    Then the dialog closes and focus returns to its opener

  Scenario: Click outside with Close on overlay click enabled
    Given Basic Dialog opens with the default overlay
    When I click outside with Close on overlay click enabled
    Then the dialog closes without confirming

  Scenario: Open Basic Dialog without a close button
    Given the Close button setting is clear
    When I open Basic Dialog without a close button
    Then no close cross appears and Cancel and Confirm remain available

  Scenario: Open the fading dialog
    Given the active entrance is Fade
    When I open the fading dialog
    Then the dialog appears at its final position without moving

  Scenario: Open the short sliding dialog
    Given the active entrance is Fade and slide
    When I open the short sliding dialog
    Then the dialog moves a short distance downward while fading in

  Scenario: Open the static dialog
    Given No animation is selected
    When I open the static dialog
    Then the complete dialog appears immediately without a slide or fade

  Scenario: Cancel the basic form
    Given the form has an unsaved name
    When I cancel the basic form
    Then the saved greeting stays empty and the launcher regains focus
    And no confirmation appears

  Scenario: Open the selection after Your Name
    Given Basic Dialog is open
    When I open the selection after Your Name
    Then Option 1, Option 2 and Option 3 appear in order
