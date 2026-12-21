# VirtualList visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/84-virtuallist.jpg](../../../../design/explorer-review/reference/light/84-virtuallist.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Row 25 appears in the middle of the viewport | The viewport is shorter than the content | I align row 25 to the center | Row 25 appears in the middle of the viewport |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Row 25 appears centered vertically | The Standard data set and Both axes are selected | I choose Center 25 | Row 25 appears centered vertically |
| Row 50 aligns with the padded top | The Stress data set is selected in Vertical mode at Bottom | I choose Row 50 | Row 50 aligns with the padded top |

Use the gallery acceptance checks for these examples.

- Datasets and axes
- Scroll commands
- Standard
- Wide
- Stress
- Short
- Both
- Vertical
- Horizontal
- Top
- Row 50
- Center 25
- Bottom

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 60-virtual-list
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.

Use the [section measurements](../04-acceptance/visuals.md).
