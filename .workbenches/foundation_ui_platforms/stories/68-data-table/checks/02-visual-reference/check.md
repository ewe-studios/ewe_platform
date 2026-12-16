# DataTable visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [dark/20-datatable.jpg](../../../../design/explorer-review/reference/dark/20-datatable.jpg)
- [light/20-datatable.jpg](../../../../design/explorer-review/reference/light/20-datatable.jpg)

Use the [section bounds](../04-acceptance/visuals.md). Match each theme and scroll position. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| The pinned columns stay visible and each stripe still follows its row | A table has pinned columns and striped body rows | I scroll the center columns horizontally | The pinned columns stay visible and each stripe still follows its row |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| The target cell enters the viewport | The full data set includes the target cell | I choose “Cell 5:3” from Go To | The target cell enters the viewport |
| The cell selection mark disappears | The Options menu is open and a cell is selected | I choose Clear Selection | The cell selection mark disappears |

Use the gallery acceptance checks for these examples.

- Toolbar settings
- Table options
- Go To and export
- Control size
- Header height
- Row count
- Extra columns
- Loop selection
- Column resize
- Column order
- Sorting
- Column selection
- Row selection
- Cell selection
- Row headers
- Fixed columns
- Striped rows
- Loading
- Lazy load
- Refresh data
- Group headers
- Clear selection
- Go to top
- Go to bottom
- Go to cell 5,3
- Go to cell 10,7
- Export CSV

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 68-data-table
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
