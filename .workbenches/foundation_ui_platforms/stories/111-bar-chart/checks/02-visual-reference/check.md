# BarChart — Read a cash surplus or deficit visual reference check

**Capture coverage** shared

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

Use the frames below for this example within a shared panel.

- [light/13-chart-page10.jpg](../../../../design/explorer-review/reference/light/13-chart-page10.jpg)
- [light/13-chart-page11.jpg](../../../../design/explorer-review/reference/light/13-chart-page11.jpg)
- [light/13-chart-page3.jpg](../../../../design/explorer-review/reference/light/13-chart-page3.jpg)
- [light/13-chart-page4.jpg](../../../../design/explorer-review/reference/light/13-chart-page4.jpg)
- [light/13-chart-page5.jpg](../../../../design/explorer-review/reference/light/13-chart-page5.jpg)
- [light/13-chart-page6.jpg](../../../../design/explorer-review/reference/light/13-chart-page6.jpg)
- [light/13-chart-page7.jpg](../../../../design/explorer-review/reference/light/13-chart-page7.jpg)
- [light/13-chart-page8.jpg](../../../../design/explorer-review/reference/light/13-chart-page8.jpg)
- [light/13-chart-page9.jpg](../../../../design/explorer-review/reference/light/13-chart-page9.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| B3 — I compare the bars around zero | the chart contains a surplus and a deficit | I compare the bars around zero | the deficit extends below zero and the surplus extends above zero |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| B4 — I open Net Cash Flow | the cash flow contains both signs | I open Net Cash Flow | the legend distinguishes Surplus from Deficit |
| B5 — I compare Orders and Refunds in the alignment examples | the bar examples are open | I compare Orders and Refunds in the alignment examples | Orders grow upwards and Refunds hang from the top |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 111-bar-chart
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
