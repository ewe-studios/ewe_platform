Feature: Tree in the component gallery

  Scenario: Open Tree
    Given the browser uses the Kit example directory
    When I open Tree
    Then gpui-component, crates and ui start expanded with open folder symbols and indented children
    And no selection report appears before the first selection

  Scenario: Expand crates
    Given the browser fixture shows the closed crates folder beneath gpui-component
    When I expand crates
    Then ui and story appear as siblings and README.md remains at its original level

  Scenario: Expand src
    Given the ui folder is expanded
    When I expand src
    Then tree.rs and mod.rs appear under src and Cargo.toml stays under ui

  Scenario: Select tree.rs
    Given tree.rs is visible
    When I select tree.rs
    Then Selected Index identifies its row and Selected shows gpui-component/crates/component/src/tree.rs

  Scenario: Press Enter
    Given tree.rs is selected
    When I press Enter
    Then the name stays tree.rs and no file opens or rename field appears

  Scenario: Choose Copy Name
    Given the clipboard contains Before and the tree.rs menu is open
    When I choose Copy Name
    Then the menu closes without changing the clipboard or the selected tree.rs row

  Scenario: Choose Copy Path
    Given the clipboard contains Before and the tree.rs menu is open
    When I choose Copy Path
    Then the menu closes without changing the clipboard or opening a destination

  Scenario: Collapse that folder
    Given a folder contains the selected item
    When I collapse that folder
    Then its child rows disappear while the next sibling remains visible

  Scenario: Press Escape
    Given the context menu is open
    When I press Escape
    Then the menu closes without running Open, Rename or Delete

  Scenario: Inspect the first repository entries
    Given the gallery runs on the Mac with the reference checkout
    When I inspect the first repository entries
    Then the tree includes .agents and .cargo with folder disclosure controls

  Scenario: Read the context actions
    Given the sample tree.rs is selected
    When I read the context actions
    Then Open, Rename, Copy and Delete appear in order and Enter belongs to Rename
    And Copy contains Name followed by Path

  Scenario: Choose Delete on the sample
    Given the context menu targets tree.rs
    When I choose Delete on the sample
    Then the row remains in its original folder without a deletion dialog

  Scenario: Select the only browser root
    Given the browser sample has loaded with gpui-component as its only top-level item
    When I press Select Item
    Then gpui-component is selected and the reports read “Selected Index: 0” and “Selected: gpui-component”

  Scenario: Distinguish the display parent from the file path
    Given the browser sample shows mod.rs directly under src
    When I select mod.rs
    Then the report reads “Selected: gpui-component/crates/component/src/list/mod.rs”
    And the visible parent remains src
