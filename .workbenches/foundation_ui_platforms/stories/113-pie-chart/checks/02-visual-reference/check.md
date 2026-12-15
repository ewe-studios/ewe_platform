# PieChart — Compare shares of a total visual reference check

**Capture coverage** shared

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

Use the frames below for this example within a shared panel.

- [dark/13-chart.jpg](../../../../design/explorer-review/reference/dark/13-chart.jpg)
- [light/13-chart-page2.jpg](../../../../design/explorer-review/reference/light/13-chart-page2.jpg)
- [light/13-chart.jpg](../../../../design/explorer-review/reference/light/13-chart.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| B3 — I compare a disk with a ring | the same shares fit a disk or a ring | I compare a disk with a ring | the ring leaves its center open and the disk fills it |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| B4 — I compare Traffic Sources and Browser Share | the pie examples are available | I compare Traffic Sources and Browser Share | the first uses a disk and the second uses a ring |
| B5 — I open Revenue by Region in the pie group | the pie group is open | I open Revenue by Region in the pie group | each labeled slice identifies its region |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 113-pie-chart
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
