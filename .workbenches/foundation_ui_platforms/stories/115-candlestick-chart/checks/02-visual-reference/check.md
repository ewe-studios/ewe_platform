# CandlestickChart — Read daily price ranges visual reference check

**Capture coverage** shared

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

Use the frames below for this example within a shared panel.

- [light/13-chart-page15.jpg](../../../../design/explorer-review/reference/light/13-chart-page15.jpg)
- [light/13-chart-page16.jpg](../../../../design/explorer-review/reference/light/13-chart-page16.jpg)
- [light/13-chart-page17.jpg](../../../../design/explorer-review/reference/light/13-chart-page17.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| B3 — I compare narrow and wide bodies | both cards use the same sessions | I compare narrow and wide bodies | the widths differ and the wicks reach the same extremes |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| B4 — I compare Daily and Every tenth label | the candle cards share 40 sessions | I compare Daily and Every tenth label | the second card shows fewer dates for the same 40 sessions |
| B5 — I inspect the closing summary | the final daily session has a closing price | I inspect the closing summary | the closing value matches the last session |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 115-candlestick-chart
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
