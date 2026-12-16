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
    Then Basic Dialog shows Your Name, an empty selection, Date of Birth, Open Other Dialog, Cancel and Confirm

  Scenario: Choose Open Other Dialog
    Given Basic Dialog is open
    When I choose Open Other Dialog
    Then Other Dialog appears above the original with “This is another dialog.”

  Scenario: Close the top dialog
    Given Other Dialog is open
    When I close the top dialog
    Then the original form returns with the entered name and date intact

  Scenario: Choose Confirm
    Given Ada and a birth date are set
    When I choose Confirm
    Then the dialog closes with “You have pressed confirm.”
    And the greeting starts “Hello, Ada, date: ” followed by the chosen date

  Scenario: Close the dialog
    Given the focus field contains “keep me” and its dialog is open
    When I close the dialog
    Then focus returns and the draft still reads “keep me”

  Scenario: Choose Run Action
    Given a dialog has closed
    When I choose Run Action
    Then the feedback reads “You have clicked the TestAction.”

  Scenario: Choose Dialog without Title
    Given Without title is visible
    When I choose Dialog without Title
    Then the body and actions appear without a heading

  Scenario: Choose Later
    Given Custom Buttons is open
    When I choose Later
    Then the feedback reads “You have pressed later.”

  Scenario: Choose Restart Now
    Given Custom Buttons is open
    When I choose Restart Now
    Then the feedback reads “You have pressed restart.”

  Scenario: Scroll its long text
    Given Dialog with scrollbar is open
    When I scroll its long text
    Then later content appears within the same dialog without scrolling the page behind it

  Scenario: Choose Table Dialog
    Given the example list is visible
    When I choose Table Dialog
    Then Dialog with Table shows ID, Name, Email, Role and Status with matching user records

  Scenario: Open Custom Width (400px)
    Given the custom width example is visible
    When I open Custom Width (400px)
    Then the narrow dialog explains its width and offers Done

  Scenario: Select part of a paragraph
    Given the text dialog is open
    When I select part of a paragraph
    Then only the selected text is highlighted

  Scenario: Click outside the dialog
    Given Close on overlay click is disabled
    When I click outside the dialog
    Then the dialog stays open

  Scenario: Press Escape
    Given Keyboard dismissal is disabled
    When I press Escape
    Then the dialog stays open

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
    Then no greeting appears and the launcher regains focus

  Scenario: Open the selection after Your Name
    Given Basic Dialog is open
    When I open the selection after Your Name
    Then Option 1, Option 2 and Option 3 appear in order
