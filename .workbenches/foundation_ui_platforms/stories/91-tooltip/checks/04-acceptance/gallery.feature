Feature: Tooltip in the component gallery

  Scenario: Open Tooltip
    Given I have the component gallery open
    When I open Tooltip
    Then Tooltip has the description “Describe a control on hover.”
    And Search, Info and Hover me occupy the first example
    And Immediate, Default and Slow show separate delay choices
    And Checkbox, Radio, Switch, Toggle, Clipboard, Custom content and Removed trigger follow

  Scenario: Hover over Search
    Given the pointer is outside Search
    When I hover over Search
    Then This is a search Button. appears on the preferred left side when space permits

  Scenario: Hover over Info
    Given Info is visible
    When I hover over Info
    Then the hint below Info reads “This is a tooltip with Action for display keybinding.”
    And the shortcut reads Control+Shift+Delete

  Scenario: Hover over Hover me
    Given the right side has room
    When I hover over Hover me in Button
    Then the hint opens on the right with “This tooltip prefers the right side.”

  Scenario: Enter Immediate
    Given no other tooltip is open
    When I enter Immediate
    Then the tooltip immediately reads “Shows as soon as the pointer enters.”

  Scenario: Hover over Slow for less than one second
    Given no other tooltip is open
    When I hover over Slow for less than one second
    Then the slow hint remains hidden

  Scenario: Wait one second
    Given no hint is open and the pointer enters Slow
    When I wait one second
    Then the hint reads “Shows after 1 second.”

  Scenario: Move directly to another tooltip trigger
    Given Immediate shows “Shows as soon as the pointer enters.”
    When I move directly to Slow
    Then only “Shows after 1 second.” appears without waiting

  Scenario: Hover over the checkbox
    Given Remember me starts checked
    When I hover over the checkbox
    Then the tooltip reads “This is a tooltip” and Remember me stays checked

  Scenario: Hover over the radio option
    Given the radio option is checked
    When I hover over the radio option
    Then the tooltip reads This is a radio button and the radio stays checked

  Scenario: Hover over the switch
    Given the switch is visible
    When I hover over the switch
    Then the tooltip reads This is a switch and the value stays unchanged

  Scenario: Hover over Bold
    Given Bold is visible
    When I hover over Bold
    Then the tooltip reads Toggle bold

  Scenario: Hover over the icon
    Given the outline Heart follows Bold
    When I hover over the icon
    Then the tooltip reads Toggle favorite

  Scenario: Hover over Copy
    Given Copy shows the overlapping sheets icon
    When I hover over Copy
    Then the tooltip reads Copy to clipboard without copying the value

  Scenario: Click Remove me
    Given the removal hint is open
    When I click Remove me
    Then the trigger and hint disappear together and Restore button becomes available

  Scenario: Choose Restore button
    Given the trigger is absent
    When I choose Restore button
    Then Remove me returns without a stale tooltip
    And Restore button disappears

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | Describe a control on hover. |
      | Button | Prefer the left, bottom, or right side, with an optional keyboard shortcut hint. |
      | Show delay | Override the delay per trigger. Moving between triggers switches without waiting again. |
      | Checkbox | Tooltips work on selection controls. |
      | Radio | Explain an individual radio option. |
      | Switch | Add context without extending the visible label. |
      | Toggle | Describe text and icon-only toggles. |
      | Clipboard | Clarify the copy action. |
      | Custom content | Build tooltip content with an action hint. |
      | Removed trigger | Dismiss cleanly when the trigger leaves the view. |

  Scenario: Read the controls before hovering
    Given the examples have just opened without a hint
    When I read the controls before hovering
    Then Remember me, Radio with tooltip and the switch all start checked
    And Check appears in the square and circle and the thumb sits on the right

  Scenario: Read the default delay hint
    Given no hint is active
    When I hover over Default for the application delay
    Then the tooltip reads “Shows after the application default delay.”

  Scenario: Read the custom action hint
    Given Custom content is visible
    When I hover over Hover me in Custom content
    Then the hint reads “This is a default tooltip style by GPUI.”
    And the action shortcut is Control+Shift+Delete

  Scenario: Read the removal warning
    Given Removed trigger shows Remove me
    When I hover over Remove me
    Then the hint reads “Clicking this button removes the trigger.”

  Scenario: Replace the trigger without moving its center
    Given the window measures 728 by 881 points with the sidebar hidden
    And the pale red Remove me button measures about 96 points across
    When I choose Remove me
    Then a neutral Restore button measures about 118 points across
    And its center stays 364 points from the window left
    And it has no removal hint

  Scenario: Read the hint again after restoration
    Given I restore Remove me with Restore button
    When I hover over the restored Remove me button
    Then the hint reads “Clicking this button removes the trigger.”
    And only one hint appears
