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

## Scenarios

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

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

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
