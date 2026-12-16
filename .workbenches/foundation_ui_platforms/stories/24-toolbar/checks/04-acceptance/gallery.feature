Feature: Toolbar in the component gallery

  Scenario: Open Toolbar
    Given I have the component gallery open
    When I open Toolbar
    Then the document group contains New and Save, History contains Undo and Redo, and Formatting contains Bold, Italic and Underline
    And three vertical dividers separate Document, History, Formatting and the Inter picker
    And Search, All markets, Order status, Refresh and Configure columns follow in a separate row
    And New, Save, Undo, Redo, Refresh and Configure columns leave all values unchanged

  Scenario: Move right with the keyboard
    Given New has focus
    When I move right with the keyboard
    Then repeated right arrows visit Save, Undo, Redo, B, I, U, Font and New without activation

  Scenario: Move left with the keyboard
    Given New has focus
    When I move left with the keyboard
    Then repeated left arrows visit Font, U, I, B, Redo, Undo, Save and New without activation

  Scenario: Choose Bold
    Given the formatting controls are clear
    When I choose Bold
    Then Bold becomes selected without selecting Italic or Underline

  Scenario: Choose Georgia
    Given the font menu is open
    When I choose Georgia
    Then Georgia replaces Inter and the menu closes
    And the font choices are Inter, SF Pro, Helvetica and Georgia in order

  Scenario: Choose Hong Kong
    Given the market selector is open
    When I choose Hong Kong
    Then the market changes from All markets and the order status stays unchanged

  Scenario: Search for fill
    Given the order search lists Open, In progress, Filled and Cancelled in order
    When I search for fill
    Then Filled remains while Open, In progress and Cancelled disappear

  Scenario: Confirm Filled
    Given the filtered option is active
    When I confirm Filled with Enter
    Then the popup closes, Order status shows Filled and the market choice remains unchanged

  Scenario: Choose XSmall
    Given the toolbar uses Medium with Georgia, Hong Kong, Filled and AAPL
    When I choose XSmall
    Then both rows and their triggers shrink and retain Georgia, Hong Kong, Filled and AAPL
    And the menu lists XSmall, Small and Medium before a divider and Disabled
    And only XSmall has a check mark

  Scenario: Try to open Market
    Given Disabled is on with Georgia, Hong Kong, Filled and AAPL
    When I try to open Market
    Then the popup stays closed and the selection stays unchanged
    And Font, Order status, Search and all three format toggles reject changes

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
    And Font reads Inter, Market reads All markets and Order status is empty
    And Search shows its placeholder and the size reads Medium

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
