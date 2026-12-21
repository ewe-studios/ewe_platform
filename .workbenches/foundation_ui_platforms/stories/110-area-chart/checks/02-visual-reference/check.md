# AreaChart — Compare visitor totals over time visual reference check

**Capture coverage** shared

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

Use the frames below for this example within a shared panel.

- [dark/13-chart.jpg](../../../../design/explorer-review/reference/dark/13-chart.jpg)
- [light/13-chart-page13.jpg](../../../../design/explorer-review/reference/light/13-chart-page13.jpg)
- [light/13-chart-page14.jpg](../../../../design/explorer-review/reference/light/13-chart-page14.jpg)
- [light/13-chart-page15.jpg](../../../../design/explorer-review/reference/light/13-chart-page15.jpg)
- [light/13-chart-page16.jpg](../../../../design/explorer-review/reference/light/13-chart-page16.jpg)
- [light/13-chart.jpg](../../../../design/explorer-review/reference/light/13-chart.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| B3 — I compare the two filled bands | the chart stacks desktop and mobile visits | I compare the two filled bands | the upper boundary shows their combined total |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| B4 — I open Visitors | the stacked visitor example is available | I open Visitors | Desktop and Mobile share the April to June 2025 timeline |
| B5 — I inspect Intraday Price | the time series gallery is open | I inspect Intraday Price | the chart leaves room for the rest of the day |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 110-area-chart
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
