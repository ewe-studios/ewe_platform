Feature: Menu in the component gallery

  Scenario: Open Menu
    Given I have the component gallery open
    When I open Menu
    Then Popup Menu, Context Menu and Scrollable appear in order
    And Edit and Destructive Actions are separate triggers above three right-click regions

  Scenario: Open Edit
    Given Edit is closed
    When I open Edit
    Then Handle Click, Copy, Cut and Paste have no leading icons
    And Edit offers Links, two Search rows and three custom rows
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
    Then feedback identifies the custom element

  Scenario: Choose Disabled Item
    Given Edit is open
    When I choose Disabled Item
    Then the action does not run

  Scenario: Read the destinations
    Given Links is open
    When I read the destinations
    Then GPUI Component, GPUI Kit and Zed identify different destinations
    And Other Links offers Crates and Rust Docs with deeper nested choices

  Scenario: Inspect the action order
    Given the destructive group is open
    When I inspect the action order
    Then Rename and Close precede Delete and Delete Permanently
    And the destructive choices are visually distinct

  Scenario: Right-click the first region
    Given the first context region is visible
    When I right-click the first region
    Then Settings contains Info 0, Item 1, Item 2 and More while Search All stays at the root

  Scenario: Navigate through Even More to Deepest
    Given More is open
    When I navigate through Even More to Deepest
    Then Leaf 1 and Leaf 2 appear in the final submenu

  Scenario: Right-click the other region
    Given the first menu is closed
    When I right-click “Here is another area with context menu.”
    Then About precedes a separator and Item 1 with an external link symbol beside About

  Scenario: Open the 100-item menu
    Given Scrollable is visible
    When I open the 100-item menu
    Then the count reads 100 and later items require scrolling inside the menu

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
    Then the next menu shows the check at the left

  Scenario: Choose Check Side a second time
    Given the check appears on the left
    When I choose Check Side a second time
    Then the next menu shows the check at the right

  Scenario: Choose Check Side a third time
    Given the check appears on the right
    When I choose Check Side a third time
    Then the next menu has no side check

  Scenario: Try Delete Permanently
    Given Destructive Actions is visible
    When I try Delete Permanently
    Then the unavailable action produces no deletion or feedback

  Scenario: Scroll from Item 0 to More 99
    Given the long menu is open
    When I scroll from Item 0 to More 99
    Then every tenth row reads More 9, More 19 and so on through More 99
    And the other rows retain their item numbers

  Scenario: Read all five rows
    Given the short menu is open
    When I read all five rows
    Then the label reads “Total 100 items”
    And only Item 0 through Item 4 appear in order without any More row

  Scenario: Choose Rename
    Given Destructive Actions is open
    When I choose Rename
    Then the menu closes and the report reads You have clicked Rename
