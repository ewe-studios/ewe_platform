# Tree visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/83-tree.jpg](../../../../design/explorer-review/reference/light/83-tree.jpg)

Use the [measured layout](../04-acceptance/visuals.md). Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| The file has the selection mark and remains indented below its parent | A file appears beneath an expanded folder | I select the file | The file has the selection mark and remains indented below its parent |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Selection details show the same item as the selected tree row | The File tree example has a Select Item control | I select an item with that control | Selection details show the same item as the selected tree row |
| Its descendant rows disappear from the visible list | A folder in File tree is expanded | I click the expanded folder row | Its descendant rows disappear from the visible list |

Use the gallery acceptance checks for these examples.

- File tree
- Data
- Select Item
- Shortcut
- Row input
- Folder menu
- Menu navigation
- Appearance
- Selection details

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 70-tree
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
