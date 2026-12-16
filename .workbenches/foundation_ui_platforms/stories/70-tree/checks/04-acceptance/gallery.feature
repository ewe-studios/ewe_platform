Feature: Tree in the component gallery
  Background:
    Given I run the same example locally or through the in-process server

  Scenario: Open Tree
    Given the browser sample has loaded
    When I open Tree
    Then Select Item precedes File tree and its keyboard instructions
    And the rows are gpui-component, crates, ui, src, Cargo.toml, story and README.md
    And only gpui-component, crates and ui show open folders
    And no selection or report appears

  Scenario: Expand crates
    Given I close crates under gpui-component
    When I click crates again
    Then ui and story return at depth 2 and README.md stays at depth 1
    And crates shows FolderOpen and index 1 with path gpui-component/crates

  Scenario: Expand src
    Given ui is open and src is closed
    And dragging away from src leaves it closed and unselected
    When I click src
    Then tree.rs and mod.rs appear at depth 4 before Cargo.toml at depth 3
    And src shows FolderOpen and index 3 with path gpui-component/crates/component/src

  Scenario: Select tree.rs
    Given src is open
    When I click tree.rs
    Then only tree.rs is selected and src stays open
    And the reports read "Selected Index: 4" and "Selected: gpui-component/crates/component/src/tree.rs"

  Scenario: Press Enter
    Given tree.rs is selected
    When I press Enter
    Then Rename logs tree.rs and gpui-component/crates/component/src/tree.rs once
    And index 4 and its path remain unchanged without an editor or file opening

  Scenario: Choose Copy Name
    Given tree.rs is selected at index 4 and the clipboard contains "Before"
    And its Copy submenu shows Name above Path with no copy command logged
    When I choose Name
    Then both menus close and the clipboard still contains "Before"
    And only tree.rs stays selected at index 4 with path gpui-component/crates/component/src/tree.rs
    And the only new log line reads "Copying name: tree.rs"

  Scenario: Choose Copy Path
    Given tree.rs is selected at index 4 and the clipboard contains "Before"
    And its Copy submenu shows Name above Path with no copy command logged
    When I choose Path
    Then both menus close and the clipboard still contains "Before"
    And only tree.rs stays selected at index 4 with path gpui-component/crates/component/src/tree.rs
    And the only new log line reads "Copying path: gpui-component/crates/component/src/tree.rs"

  Scenario: Collapse that folder
    Given tree.rs is selected
    When I click src
    Then tree.rs and mod.rs disappear and Cargo.toml follows src
    And src shows Folder and index 3 with path gpui-component/crates/component/src

  Scenario: Press Escape
    Given the tree.rs menu is open with Copy closed
    When I press Escape
    Then the menu closes without a command and tree.rs stays selected at index 4

  Scenario: Inspect the first repository entries
    Given the Mac uses the captured Kit checkout
    When I open Tree
    Then the closed folders start with .agents, .cargo, .claude, .claude-plugin and .github
    And crates, docs, examples, script, skills, tests, themes and website follow
    And .gitignore and .rustfmt.toml complete the first 15 rows
    And only the first 20 pixels of theme-schema.json appear with no further row visible

  Scenario: Read the context actions
    Given tree.rs is selected
    When I right-click tree.rs
    Then Open, Rename, Copy, a separator and Delete appear in order with Enter beside Rename
    And Copy has a submenu arrow with Name and Path hidden
    And tree.rs stays selected at index 4

  Scenario: Open the Copy submenu
    Given tree.rs is selected at index 4 and its file menu shows Copy with the submenu closed
    And the clipboard contains "Before"
    When I activate Copy
    Then the file menu stays open and the submenu shows only Name followed by Path
    And tree.rs stays selected at index 4 and the clipboard still contains "Before"
    And no copy command runs

  Scenario: Read the folder actions
    Given src is expanded and tree.rs is selected at index 4 with all menus closed
    When I right-click src
    Then the src menu shows Rename, Copy, a separator and Delete in order without Open
    And the Copy submenu stays closed and tree.rs stays selected at index 4

  Scenario: Choose Delete on the sample
    Given the menu targets the selected tree.rs
    When I choose Delete
    Then Delete logs tree.rs and its path once
    And the menu closes without a dialog and tree.rs stays selected at index 4

  Scenario: Select the only browser root
    Given gpui-component is the only browser root
    When I press Select Item
    Then gpui-component stays open and the reports read "Selected Index: 0" and "Selected: gpui-component"

  Scenario: Distinguish the display parent from the file path
    Given src is open
    When I click mod.rs
    Then the reports read "Selected Index: 5" and "Selected: gpui-component/crates/component/src/list/mod.rs"
    And src remains the visible parent without a list row
