Feature: Menu in the component gallery

  Scenario: Open Menu
    Given I have the component gallery open
    When I open Menu
    Then Popup Menu, Context Menu and Scrollable appear in order
    And the report starts with empty text
    And Edit and Destructive Actions are separate triggers above three right-click regions

  Scenario: Open Edit
    Given Edit is closed
    When I open Edit
    Then Handle Click, Copy, Cut and Paste have no leading icons
    And Edit offers Links, Other Links, two Search rows and three custom rows
    And the second Search icon is larger and Info precedes Custom element
    And Disabled Item is unavailable and Destructive Actions stays outside Edit

  Scenario: Choose Copy
    Given Edit is open
    When I choose Copy
    Then the menu closes and feedback reads You have clicked copy

  Scenario: Choose Cut
    Given Edit is open
    When I choose Cut
    Then feedback reads You have clicked cut

  Scenario: Choose Paste
    Given Edit is open
    When I choose Paste
    Then feedback reads You have clicked paste

  Scenario: Choose Handle Click
    Given Edit is open
    When I choose Handle Click
    Then feedback reads You have clicked Handle Click

  Scenario: Activate Custom Element above This is sub-title
    Given Edit is open
    When I activate Custom Element above This is sub-title
    Then feedback reads You have clicked on custom element

  Scenario: Choose Disabled Item
    Given I have chosen Rename and opened Edit
    When I choose Disabled Item
    Then the action does not run and the previous report stays unchanged

  Scenario: Read the destinations
    Given Links is open
    When I read the destinations
    Then GPUI Component, GPUI Kit and Zed identify different destinations
    And Other Links offers Crates and Rust Docs with deeper nested choices

  Scenario: Inspect the action order
    Given the destructive group is open
    When I inspect the action order
    Then Rename and Close precede Delete and Delete Permanently
    And Close and Delete use the danger color below a separator and Delete Permanently appears muted
    And Copy, Search, Close and both Delete rows have matching icons

  Scenario: Right-click the first region
    Given “Right click to open ContextMenu” is visible with no menu open
    When I right-click the first region
    Then About, Cut, Copy, Paste, This is a label and Check Side None appear in order
    And Settings precedes Search All at the root

  Scenario: Open Settings
    Given the first region’s context menu shows Settings above Search All
    When I open Settings
    Then Settings shows Info 0, a separator, Item 1, Item 2, a separator and More
    And Search All stays at the root

  Scenario: Open More
    Given Settings is open in the first region’s context menu
    And More follows the separator below Item 2
    When I open More
    Then More shows More Item 1, More Item 2, a separator and Even More in order

  Scenario: Open Even More
    Given More is open under Settings in the first region’s context menu
    And Even More follows the separator below More Item 2
    When I open Even More
    Then Even More shows Deep Item 1, Deep Item 2, a separator and Deepest in order
    And Deepest has a submenu arrow

  Scenario: Open Deepest
    Given Even More is open under Settings and More in the first region’s context menu
    And Deepest follows the separator below Deep Item 2
    When I open Deepest
    Then the final submenu shows only Leaf 1 above Leaf 2
    And both leaves fit beside Deepest without clipping

  Scenario: Choose Leaf 2
    Given Deepest is open under Even More in the first region’s context menu
    And Leaf 2 appears below Leaf 1
    When I choose Leaf 2
    Then the final submenu and root menu close
    And the report reads “You have clicked info: 2”

  Scenario: Right-click the other region
    Given no menu is open
    When I right-click “Here is another area with context menu.”
    Then About precedes a separator and Item 1 with an external link symbol beside About

  Scenario: Open the 100-item menu
    Given Scrollable is visible
    When I open the 100-item menu
    Then the label reads “Total 100 items” and the menu height is at most 300 pixels
    And later items require scrolling inside the menu

  Scenario: Open the five-item menu
    Given the short trigger is visible
    When I open the five-item menu
    Then all five items fit together without the long menu height

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | Popup menu and context menu |
      | Popup Menu | Supports actions, links, checks, icons, destructive items, custom rows, and nested menus. |
      | Context Menu | Different regions can provide their own right-click actions. |
      | Scrollable | Long menus constrain their height while short menus stay compact. |

  Scenario: Right-click the third region
    Given the lower two context regions are visible
    When I right-click the third region
    Then About has the external link symbol and a separator precedes Item 1

  Scenario: Inspect About in the first context menu
    Given the first context region is visible
    When I inspect About in the first context menu
    Then About has no external link symbol

  Scenario: Choose Check Side once
    Given the menu has no check position
    When I choose Check Side once
    Then the next menu shows both checks at the left and reports “You have used check at side: Some(Left)”

  Scenario: Choose Check Side a second time
    Given the check appears on the left
    When I choose Check Side a second time
    Then the next menu shows both checks at the right and reports “You have used check at side: Some(Right)”

  Scenario: Choose Check Side a third time
    Given the check appears on the right
    When I choose Check Side a third time
    Then the next menu has neither check and reports “You have used check at side: None”

  Scenario: Try Delete Permanently
    Given I have chosen Rename and reopened Destructive Actions
    When I try Delete Permanently
    Then the disabled row rejects activation and preserves the previous report

  Scenario: Scroll from Item 0 to More 99
    Given the long menu is open
    When I scroll from Item 0 to More 99
    Then every tenth row reads More 9, More 19 and so on through More 99
    And the other rows retain their item numbers
    And More 99 opens Item 99 copy and Item 99 duplicate
    And the full last row, arrow and submenu stay inside the window

  Scenario: Read all five rows
    Given the short menu is open
    When I read all five rows
    Then the label reads “Total 100 items”
    And only Item 0 through Item 4 appear in order without any More row

  Scenario: Choose Rename
    Given Destructive Actions is open
    When I choose Rename
    Then the menu closes and the report reads You have clicked Rename
