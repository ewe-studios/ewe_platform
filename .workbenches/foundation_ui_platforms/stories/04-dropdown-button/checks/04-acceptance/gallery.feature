Feature: DropdownButton in the component gallery

  Background:
    Given I use a fresh English gallery in Local or signed Server mode

  Scenario: Open DropdownButton
    Given I have the component gallery open
    When I open DropdownButton
    Then Size reads Medium and Options follows it
    And Last action reads Nothing yet
    And Basic split shows Export, Inner button options shows Save and Inherited styling shows Open latest

  Scenario: Choose the main Export button
    Given the Export menu is closed
    When I choose the main Export button
    Then Last action reads Exported current view and no menu opens

  Scenario: Choose Export all rows (.csv)
    Given the Export menu is open
    When I choose Export all rows (.csv)
    Then Last action reads Exported as CSV and the menu closes

  Scenario: Choose Download report (.pdf)
    Given the Export menu is open
    When I choose Download report (.pdf)
    Then Last action reads Exported as PDF and all split menus are closed

  Scenario: Choose Save
    Given the Save menu is closed
    When I choose Save
    Then Last action reads Saved document and all split menus are closed

  Scenario: Choose Save as new file…
    Given the Save menu is open
    When I choose Save as new file…
    Then Last action reads Saved as a new file and all split menus are closed

  Scenario: Choose Save as template…
    Given the Save menu is open
    When I choose Save as template…
    Then Last action reads Saved as a template and all split menus are closed

  Scenario: Choose Open latest
    Given the recent menu is closed
    When I choose Open latest
    Then Last action reads Opened latest file and all split menus are closed

  Scenario: Choose Quarterly Report.gpui
    Given the recent menu is open
    When I choose Quarterly Report.gpui
    Then Last action reads Opened Quarterly Report.gpui and all split menus are closed

  Scenario: Choose Watchlist Layout.gpui
    Given the recent menu is open
    When I choose Watchlist Layout.gpui
    Then Last action reads Opened Watchlist Layout.gpui and all split menus are closed

  Scenario: Try the Export arrow
    Given Disabled is enabled
    When I try the Export arrow
    Then no menu opens and the last action stays unchanged

  Scenario: Turn Loading on
    Given a file action is visible
    When I turn Loading on
    Then only the main Save action shows activity and its arrow remains available
    And Export and Open latest remain usable

  Scenario: Open Options
    Given the style controls are visible
    When I open Options
    Then Disabled, Loading, Selected and Compact are clear in that order
    And Shadow follows them and is checked in the default light theme

  Scenario: Turn off the theme shadow
    Given Shadow is checked and Last action reads Saved document
    When I choose Shadow in Options
    Then Last action still reads Saved document and the three split buttons keep their labels

  Scenario: Inspect Shadow after turning it off
    Given I saved the document and turned off Shadow
    When I reopen Options
    Then Shadow is clear and Last action reads Saved document

  Scenario: Inspect Shadow after restoring it
    Given I saved the document and turned Shadow off and back on
    When I reopen Options
    Then Shadow is checked and Last action reads Saved document
    And all three split faces and arrows keep their positions through both changes
    And the Export menu keeps its shadow and top right alignment through both changes

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | A button with an attached dropdown menu for additional options. |

  Scenario: Read the three split buttons
    Given DropdownButton is open
    When I read the examples from top to bottom
    Then Basic split shows Export with the primary treatment
    And Inner button options shows Save with an outline
    And Inherited styling shows a small ghost button labeled Open latest
    And each frame centers a joined pair with one square ChevronDown trigger
    And the three heights are 32, 32 and 24 pixels in order

  Scenario: Open the Save arrow
    Given Loading is on
    When I open the Save arrow
    Then Save as new file… and Save as template… appear in order

  Scenario: Hover over Save
    Given the main Save action is ready
    When I hover over Save
    Then the tooltip reads Save the current document

  Scenario: Open the Export arrow
    Given the initial report reads Nothing yet
    When I open the Export arrow
    Then Export all rows (.csv) precedes Download report (.pdf) and the report stays unchanged

  Scenario: Press Escape in Open latest
    Given the recent files menu is open
    When I press Escape in Open latest
    Then the menu closes and Last action stays unchanged

  Scenario: Choose Large from Size
    Given the three split buttons are visible
    When I choose Large from Size
    Then Export and Save grow wider and stay 32 pixels high
    And Open latest stays Small with a ghost treatment

  Scenario: Enable Selected
    Given the three split buttons are visible
    When I enable Selected
    Then Export and Open latest gain selection styling and Save stays unselected

  Scenario: Enable Compact
    Given the three split buttons are visible
    When I enable Compact
    Then Export and Save use less space and Open latest keeps its spacing

  Scenario: Try to open the Save arrow
    Given Disabled is checked
    When I try to open the Save arrow
    Then both halves stay unavailable and no menu appears
    And neither half of Open latest changes the result or opens a menu
