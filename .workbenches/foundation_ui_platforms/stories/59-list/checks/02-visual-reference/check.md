# List visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/41-list.jpg](../../../../design/explorer-review/reference/light/41-list.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| The row shows selection and the title stays above the row | A list section has a title and a selected row | I display the section | The row shows selection and the title stays above the row |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Harbor Labs appears at the center and Veum Group stays selected | Program Development has Harbor Labs as its second company in section 5. Veum Group is selected | I choose “Section 5, Row 1” from Go To | Harbor Labs appears at the center and Veum Group stays selected |
| The first row becomes visible again | The List example is at the bottom with the Go To menu open | I choose Top | The first row becomes visible again |

Use the gallery acceptance checks for these examples.

- Scroll commands
- List options
- Top
- Selected
- Section 5 Row 1
- Bottom
- Selectable
- Searchable
- Loading
- Lazy load
- Draggable

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 59-list
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.

Use the [measured List layout](../04-acceptance/visuals.md) for each industry and the page controls.
