Feature: Toolbar in the component gallery

  Scenario: Open Toolbar
    Given I have the component gallery open
    When I open Toolbar
    Then the document group contains New and Save, History contains Undo and Redo, and Formatting contains Bold, Italic and Underline
    And Font, Market, Order status, Search, Refresh and Configure columns remain individually reachable

  Scenario: Move right with the keyboard
    Given the document toolbar has focus
    When I move right with the keyboard
    Then focus moves to the next available command without running it

  Scenario: Move left with the keyboard
    Given a toolbar command is focused
    When I move left with the keyboard
    Then the previous available command receives focus

  Scenario: Choose Bold
    Given the formatting controls are clear
    When I choose Bold
    Then Bold becomes selected without selecting Italic or Underline

  Scenario: Choose Georgia
    Given the font menu is open
    When I choose Georgia
    Then Georgia replaces the previous font among Inter, SF Pro, Helvetica and Georgia

  Scenario: Choose Hong Kong
    Given the market selector is open
    When I choose Hong Kong
    Then the market changes from All markets and the order status stays unchanged

  Scenario: Search for fill
    Given the order search is open
    When I search for fill
    Then Filled remains while Open, In progress and Cancelled disappear

  Scenario: Confirm Filled
    Given the filtered option is active
    When I confirm Filled
    Then the popup closes, Order status shows Filled and the market choice remains unchanged

  Scenario: Choose XSmall
    Given the toolbar uses Medium
    When I choose XSmall
    Then both groups and their popup triggers shrink and retain the current values

  Scenario: Try to open Market
    Given Disabled is on
    When I try to open Market
    Then the popup stays closed and the selection stays unchanged

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | Groups commands and controls into one keyboard-navigable row. |
      | Default | Keep document, history, and formatting commands in one compact editor toolbar. |
      | Mixed controls | Select and Combobox inherit the same density while preserving their own popup behavior. |

  Scenario: Read the default selections
    Given the toolbar has just opened
    When I read the default selections
    Then B is pressed while I and U are clear for Bold, Italic and Underline
    And Market reads All markets and Order status is empty

  Scenario: Clear Bold
    Given only Bold is pressed
    When I clear Bold
    Then B, I and U all have an unpressed state

  Scenario: Toggle Italic
    Given Bold is pressed
    When I toggle Italic
    Then Bold and Italic are pressed while Underline stays clear

  Scenario: Toggle Underline
    Given Bold and Italic are pressed
    When I toggle Underline
    Then all three controls appear pressed and the font stays unchanged

  Scenario: Read the market choices
    Given Market reads All markets
    When I open Market
    Then All markets, US market, Hong Kong and Singapore appear in order

  Scenario: Keep the toolbar query separate
    Given Hong Kong and Filled are selected
    When I type AAPL into the Search field
    Then Search shows AAPL while Market shows Hong Kong and Order status retains Filled
