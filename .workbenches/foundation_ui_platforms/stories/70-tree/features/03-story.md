# Tree — Story

## Context

Follow a visible example from the component explorer.

The gallery registers [TreeStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L150). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tree_story.rs#L215).

## Verbs (actions)

- Select a root with Select Item. Click a row to select it and toggle its children.

## Scope

Use the controls and examples named below in the component explorer or the linked shared example.

## Laws

- Selection details show the same item as the selected tree row.

## Invariants

- The child keeps its parent and depth after selection.

<!-- kit-reference-start -->
## Kit reference for Tree

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/tree_story.rs`.

Page title — **Tree**

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| File tree | — |

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[File](../../../design/kit-icons/file.svg) · [FolderOpen](../../../design/kit-icons/folder-open.svg) · [Folder](../../../design/kit-icons/folder.svg)

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/file.svg" width="24" height="24" alt="File"> | File | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/folder-open.svg" width="24" height="24" alt="FolderOpen"> | FolderOpen | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/folder.svg" width="24" height="24" alt="Folder"> | Folder | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/83-tree.jpg](../../../design/explorer-review/reference/light/83-tree.jpg) | 1141 × 1399 | 228, 817 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 83-tree](../../../design/explorer-review/reference/light/83-tree.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Tree | 271 | 62 | 47 | 17 |
| Select Item | 283 | 162 | 71 | 11 |
| File tree | 272 | 200 | 56 | 12 |

</details>

### Keyboard commands by focus context

A command applies while its control has focus and the action is available.
Kit can assign different actions to the same key in different contexts.
Read each source location from the Kit `crates` directory.

| Key combination | Kit action | Desktop | Source location |
| --- | --- | --- | --- |
| `enter` | Rename | Shared | `story/src/stories/tree_story.rs#L29` |
| `up` | Select Up | Shared | `base/src/tree.rs#L23` |
| `down` | Select Down | Shared | `base/src/tree.rs#L24` |
| `left` | Select Left | Shared | `base/src/tree.rs#L25` |
| `right` | Select Right | Shared | `base/src/tree.rs#L26` |

### Select an existing tree item

The project root is gpui-component. The component source branch contains tree.rs and list/mod.rs. Select Item chooses from the available entries.

[See the scenarios for Selection can target an existing tree item](#scenario-reference-1).

### Open Tree from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/83-tree.jpg)

The desktop sidebar places **Tree** at position 83, counting Introduction as the first page.
Searching for `tree` leaves only **Tree**. Keep the heading and status name equal to the selected row.

### Live Kit observation on Mac

Select Item precedes the file tree. The Mac shows folders from the launch directory.
Kit sorts folders before files and labels within each group. It excludes ignored paths and the .git directory.
Use the image as one directory example. Preserve the actual file names when the launch directory changes.


### Select a root and open its menu

Kit `tree_story.rs` chooses a random top-level entry for Select Item.
The tree stands 540 pixels tall with four pixels of padding. The focus outline replaces the normal border.
Start each item 12 pixels from the left. Add 16 pixels per level and eight pixels between icon and text.
Leave 16 pixels before the footer. Read Selected Index: on the left and Selected: with the identifier on the right.

[See the scenarios for Tree inspection identifies top-level choices, files and folders](#scenario-reference-2).

Enter requests Rename in the tree. The Kit example logs these actions. It leaves names, files and clipboard unchanged.

On the web, gpui-component, crates and ui start expanded. The ui folder contains a closed src folder and Cargo.toml.
Opening src reveals tree.rs and mod.rs. The closed story folder follows ui under crates.
Opening story reveals tree_story.rs and gallery.rs. README.md follows crates at the root.
Selecting ui reports `gpui-component/crates/component`. The identifier for mod.rs ends with `/src/list/mod.rs`.

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: Tree in the component gallery
  Background:
    Given I run the same example locally or through the in-process server

  Rule: Select Item precedes File tree and its keyboard instructions

    Scenario: Open Tree
      Given the browser sample has loaded
      When I open Tree
      Then Select Item precedes File tree and its keyboard instructions
      And the rows are gpui-component, crates, ui, src, Cargo.toml, story and README.md
      And only gpui-component, crates and ui show open folders
      And no selection or report appears

  Rule: Ui and story return at depth 2 and README.md stays at depth 1

    Scenario: Expand crates
      Given I close crates under gpui-component
      When I click crates again
      Then ui and story return at depth 2 and README.md stays at depth 1
      And crates shows FolderOpen and index 1 with path gpui-component/crates

  Rule: Tree.rs and mod.rs appear at depth 4 before Cargo.toml at depth 3

    Scenario: Expand src
      Given ui is open and src is closed
      And dragging away from src leaves it closed and unselected
      When I click src
      Then tree.rs and mod.rs appear at depth 4 before Cargo.toml at depth 3
      And src shows FolderOpen and index 3 with path gpui-component/crates/component/src

  Rule: Only tree.rs is selected and src stays open

    Scenario: Select tree.rs
      Given src is open
      When I click tree.rs
      Then only tree.rs is selected and src stays open
      And the reports read "Selected Index: 4" and "Selected: gpui-component/crates/component/src/tree.rs"

  Rule: Rename logs tree.rs and gpui-component/crates/component/src/tree.rs once

    Scenario: Press Enter
      Given tree.rs is selected
      When I press Enter
      Then Rename logs tree.rs and gpui-component/crates/component/src/tree.rs once
      And index 4 and its path remain unchanged without an editor or file opening

  Rule: Choose Copy Name. Both menus close and the clipboard still contains "Before"

    Scenario: Choose Copy Name
      Given tree.rs is selected at index 4 and the clipboard contains "Before"
      And its Copy submenu shows Name above Path with no copy command logged
      When I choose Name
      Then both menus close and the clipboard still contains "Before"
      And only tree.rs stays selected at index 4 with path gpui-component/crates/component/src/tree.rs
      And the only new log line reads "Copying name: tree.rs"

  Rule: Choose Copy Path. Both menus close and the clipboard still contains "Before"

    Scenario: Choose Copy Path
      Given tree.rs is selected at index 4 and the clipboard contains "Before"
      And its Copy submenu shows Name above Path with no copy command logged
      When I choose Path
      Then both menus close and the clipboard still contains "Before"
      And only tree.rs stays selected at index 4 with path gpui-component/crates/component/src/tree.rs
      And the only new log line reads "Copying path: gpui-component/crates/component/src/tree.rs"

  Rule: Tree.rs and mod.rs disappear and Cargo.toml follows src

    Scenario: Collapse that folder
      Given tree.rs is selected
      When I click src
      Then tree.rs and mod.rs disappear and Cargo.toml follows src
      And src shows Folder and index 3 with path gpui-component/crates/component/src

  Rule: The menu closes without a command and tree.rs stays selected at index 4

    Scenario: Press Escape
      Given the tree.rs menu is open with Copy closed
      When I press Escape
      Then the menu closes without a command and tree.rs stays selected at index 4

  Rule: The closed folders start with .agents, .cargo, .claude, .claude-plugin and .github

    Scenario: Inspect the first repository entries
      Given the Mac uses the captured Kit checkout
      When I open Tree
      Then the closed folders start with .agents, .cargo, .claude, .claude-plugin and .github
      And crates, docs, examples, script, skills, tests, themes and website follow
      And .gitignore and .rustfmt.toml complete the first 15 rows
      And only the first 20 pixels of theme-schema.json appear with no further row visible

  Rule: Open, Rename, Copy, a separator and Delete appear in order with Enter beside Rename

    Scenario: Read the context actions
      Given tree.rs is selected
      When I right-click tree.rs
      Then Open, Rename, Copy, a separator and Delete appear in order with Enter beside Rename
      And Copy has a submenu arrow with Name and Path hidden
      And tree.rs stays selected at index 4

  Rule: The file menu stays open and the submenu shows only Name followed by Path

    Scenario: Open the Copy submenu
      Given tree.rs is selected at index 4 and its file menu shows Copy with the submenu closed
      And the clipboard contains "Before"
      When I activate Copy
      Then the file menu stays open and the submenu shows only Name followed by Path
      And tree.rs stays selected at index 4 and the clipboard still contains "Before"
      And no copy command runs

  Rule: The src menu shows Rename, Copy, a separator and Delete in order without Open

    Scenario: Read the folder actions
      Given src is expanded and tree.rs is selected at index 4 with all menus closed
      When I right-click src
      Then the src menu shows Rename, Copy, a separator and Delete in order without Open
      And the Copy submenu stays closed and tree.rs stays selected at index 4

  Rule: Delete logs tree.rs and its path once

    Scenario: Choose Delete on the sample
      Given the menu targets the selected tree.rs
      When I choose Delete
      Then Delete logs tree.rs and its path once
      And the menu closes without a dialog and tree.rs stays selected at index 4

  Rule: Gpui-component stays open and the reports read "Selected Index: 0" and "Selected: gpui-component"

    Scenario: Select the only browser root
      Given gpui-component is the only browser root
      When I press Select Item
      Then gpui-component stays open and the reports read "Selected Index: 0" and "Selected: gpui-component"

  Rule: The reports read "Selected Index: 5" and "Selected: gpui-component/crates/component/src/list/mod.rs"

    Scenario: Distinguish the display parent from the file path
      Given src is open
      When I click mod.rs
      Then the reports read "Selected Index: 5" and "Selected: gpui-component/crates/component/src/list/mod.rs"
      And src remains the visible parent without a list row
```

<!-- gallery-cases-end -->

```gherkin
Rule: Selection details show the same item as the selected tree row

  Scenario: Selection details show the same item as the selected tree row
    Given The File tree example has a Select Item control
    When I select an item with that control
    Then Selection details show the same item as the selected tree row
```

```gherkin
Rule: Its descendant rows disappear from the visible list

  Scenario: Its descendant rows disappear from the visible list
    Given A folder in File tree is expanded
    When I click the expanded folder row
    Then Its descendant rows disappear from the visible list
```

<a id="scenario-reference-1"></a>

### Kit reference – Selection can target an existing tree item

```gherkin
Rule: Selection can target an existing tree item
Scenario: Select an existing tree item
  Given the tree contains several entries
  When I press Select Item
  Then the selected item information identifies an existing entry
  And the choice can vary on the next activation
```

<a id="scenario-reference-2"></a>

### Kit reference – Tree inspection identifies top-level choices, files and folders

```gherkin
Rule: Tree inspection identifies top-level choices, files and folders
Scenario: Keep the random choice at the top level
  Given a folder has visible children
  When I choose Select Item
  Then the highlighted entry belongs to the top level
  And the index and identifier below the tree describe that entry

Scenario: Inspect a file
  Given I have selected a file
  When I open its secondary menu
  Then I see Open, Rename and Copy above a divider
  And Copy offers Name and Path
  And Delete follows the divider

Scenario: Inspect a folder
  Given I have selected a folder
  When I open its secondary menu
  Then Rename comes first and Open is absent
  And Copy and Delete retain their positions around the divider
```

## Gallery acceptance checks

- **File tree**. Open a folder and inspect the nested row spacing, state icons and selection. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tree_story.rs#L253-L336)
- **Data**. Check empty loading, folder exclusions, nested folders and folder-first ordering. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tree_story.rs#L81-L155)
- **Select Item**. With loaded roots, Select Item selects a loaded root. With no roots, it keeps selection empty. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tree_story.rs#L238-L251)
- **Shortcut**. Check Enter with current selection and verify the Rename request for that row. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tree_story.rs#L25-L30)
- **Row input**. Compare row activation, canceled drag and right-click highlighting. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/tree.rs#L498-L542)
- **Folder menu**. A folder menu excludes Open. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tree_story.rs#L300-L310)
- **Menu navigation**. Navigate through Copy with arrow keys and check the focused menu item. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/tree.rs#L207-L260)
- **Appearance**. Compare the instructions, the three icon states, indentation, rounded rows and focus border. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tree_story.rs#L253-L319)
- **Selection details**. Check that the selected index and path appear below the rows. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tree_story.rs#L321-L334)

[Measured section geometry and interaction checks](../checks/04-acceptance/visuals.md)

## Kit sections and images

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| File tree | Folder precedes a closed directory. Expanding it changes the symbol to FolderOpen and reveals indented children. File precedes a leaf. The focus frame belongs to the tree. |
| Context menu | Only files offer Open. Copy has a trailing submenu chevron for Name and Path. Rename and Delete use plain text. |

### Light · Select Item and File tree

[![Light · Select Item and File tree](../../../design/explorer-review/reference/light/83-tree.jpg)](../../../design/explorer-review/reference/light/83-tree.jpg)

<!-- end Kit sections -->

## Verification

Use the [proposed plan](../plans/03-story.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)
