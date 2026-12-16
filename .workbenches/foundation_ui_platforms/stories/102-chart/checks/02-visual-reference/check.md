# Chart — Read values across chart families visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [dark/13-chart.jpg](../../../../design/explorer-review/reference/dark/13-chart.jpg)
- [light/13-chart-page10.jpg](../../../../design/explorer-review/reference/light/13-chart-page10.jpg)
- [light/13-chart-page11.jpg](../../../../design/explorer-review/reference/light/13-chart-page11.jpg)
- [light/13-chart-page12.jpg](../../../../design/explorer-review/reference/light/13-chart-page12.jpg)
- [light/13-chart-page13.jpg](../../../../design/explorer-review/reference/light/13-chart-page13.jpg)
- [light/13-chart-page14.jpg](../../../../design/explorer-review/reference/light/13-chart-page14.jpg)
- [light/13-chart-page15.jpg](../../../../design/explorer-review/reference/light/13-chart-page15.jpg)
- [light/13-chart-page16.jpg](../../../../design/explorer-review/reference/light/13-chart-page16.jpg)
- [light/13-chart-page17.jpg](../../../../design/explorer-review/reference/light/13-chart-page17.jpg)
- [light/13-chart-page2.jpg](../../../../design/explorer-review/reference/light/13-chart-page2.jpg)
- [light/13-chart-page3.jpg](../../../../design/explorer-review/reference/light/13-chart-page3.jpg)
- [light/13-chart-page4.jpg](../../../../design/explorer-review/reference/light/13-chart-page4.jpg)
- [light/13-chart-page5.jpg](../../../../design/explorer-review/reference/light/13-chart-page5.jpg)
- [light/13-chart-page6.jpg](../../../../design/explorer-review/reference/light/13-chart-page6.jpg)
- [light/13-chart-page7.jpg](../../../../design/explorer-review/reference/light/13-chart-page7.jpg)
- [light/13-chart-page8.jpg](../../../../design/explorer-review/reference/light/13-chart-page8.jpg)
- [light/13-chart-page9.jpg](../../../../design/explorer-review/reference/light/13-chart-page9.jpg)
- [light/13-chart.jpg](../../../../design/explorer-review/reference/light/13-chart.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| B3 — I compare the surplus and deficit bars | the cash flow includes both signs | I compare the surplus and deficit bars | the bars extend on opposite sides of zero |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| B4 — I scroll from Visitors to Traffic Sources | the Chart gallery starts with Visitors | I scroll from Visitors to Traffic Sources | a pie follows the Visitors area display |
| B5 — I scroll past the candle examples | the candle cards are visible | I scroll past the candle examples | the income statement flows follow the four candle cards |

Compare [Visitors](../../../../design/explorer-review/reference/light/13-chart.jpg) with [Visitors by Device](../../../../design/explorer-review/reference/light/13-chart-page4.jpg).
On April 1, the two Visitors areas show 222 and 111 from the same baseline.
The device bar stacks 222, 111, 67 and 28 for a total of 428.
Check each value against the [daily device table](../04-acceptance/values.md#daily-devices).

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 102-chart
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
