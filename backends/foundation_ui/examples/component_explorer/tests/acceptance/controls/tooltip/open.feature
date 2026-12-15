# These cases remain open. The current desktop inspector can press named buttons.
# It cannot send hover or keyboard focus, read focus, or control tooltip time.
# It also lacks clipboard, radio and switch observations.
# The two registered button transitions do not prove any of these outcomes.

Feature: Read a tooltip without activating its control

  Scenario: Removing a button closes its tip and keeps keyboard access
    Given I can read the tip "Clicking this button removes the trigger." on "Remove me"
    When I activate "Remove me"
    Then the button and its tip are gone
    And I can reach "Restore button" with the keyboard

  Scenario: Restoring a button brings back its tip
    Given I have removed the button
    When I restore the button
    Then I can read "Clicking this button removes the trigger." again

  Scenario: Search explains its purpose on the left
    Given Search is available
    When I point at Search
    Then I read "This is a search Button." on the left

  Scenario: Info shows its keyboard shortcut
    Given Info is available
    When I point at Info
    Then I read "This is a tooltip with Action for display keybinding." below Info
    And I see the Control, Shift and Delete shortcut

  Scenario: Hover me shows the tip on the right
    Given the Hover me button is available
    When I point at the button
    Then I read "This tooltip prefers the right side." on the right

  Scenario: Immediate shows help without a delay
    Given Immediate is available
    When I point at Immediate
    Then I read "Shows as soon as the pointer enters." without waiting

  Scenario: Default waits half a second
    Given Default is available
    When I pause over Default
    Then "Shows after the application default delay." first appears after half a second

  Scenario: Slow waits one second
    Given Slow is available
    When I pause over Slow
    Then "Shows after 1 second." first appears after one second

  Scenario: Moving between tips skips the second wait
    Given I can read the Immediate tip
    When I move to Slow
    Then the Slow tip replaces the Immediate tip without waiting

  Scenario: Leaving early cancels the Slow tip
    Given Slow is available
    When I leave Slow before its tip appears
    Then no tip appears later

  Scenario: Reading the checkbox tip keeps Remember me checked
    Given Remember me is checked
    When I point at Remember me
    Then I read "This is a tooltip"
    And Remember me stays checked

  Scenario: Reading the radio tip preserves the choice
    Given Radio with tooltip is selected
    When I point at the radio option
    Then I read "This is a radio button"
    And the option stays selected

  Scenario: Reading the switch tip keeps the switch on
    Given the switch is on
    When I point at the switch
    Then I read "This is a switch"
    And the switch stays on

  Scenario: Bold describes the text toggle
    Given Bold is available
    When I point at Bold
    Then I read "Toggle bold"

  Scenario: The heart describes the favorite toggle
    Given the heart is available
    When I point at the heart
    Then I read "Toggle favorite"

  Scenario: The copy tip identifies the clipboard action
    Given Copy is available
    When I point at Copy
    Then I read "Copy to clipboard"

  Scenario: Copying the greeting puts it on the clipboard
    Given Copy is available
    When I copy the greeting
    Then the clipboard contains "Hello, World!"

  Scenario: Custom help includes the Info shortcut
    Given the custom example is available
    When I point at its Hover me label
    Then I read "This is a default tooltip style by GPUI."
    And I see the Control, Shift and Delete shortcut
