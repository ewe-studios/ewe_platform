# Separator visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/61-separator.jpg](../../../../design/explorer-review/reference/light/61-separator.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| The labels remain readable and the line patterns differ | A horizontal separator has the label With Label | I render it next to the dashed variant | The labels remain readable and the line patterns differ |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Horizontal lines span across content and vertical lines divide adjacent items | The Horizontal and Vertical examples are visible | I inspect the solid and dashed examples | Horizontal lines span across content and vertical lines divide adjacent items |
| The solid line is continuous and the dashed line has repeated gaps | The Vertical example has Solid and Dashed styles | I inspect each line between the adjacent items | The solid line is continuous and the dashed line has repeated gaps |

Use the gallery acceptance checks for these examples.

- Horizontal
- Vertical
- In Context

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 64-separator
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
