# LineChart — Follow a monthly trend visual reference check

**Capture coverage** shared

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

Use the frames below for this example within a shared panel.

- [light/13-chart-page11.jpg](../../../../design/explorer-review/reference/light/13-chart-page11.jpg)
- [light/13-chart-page12.jpg](../../../../design/explorer-review/reference/light/13-chart-page12.jpg)
- [light/13-chart-page13.jpg](../../../../design/explorer-review/reference/light/13-chart-page13.jpg)
- [light/13-chart-page14.jpg](../../../../design/explorer-review/reference/light/13-chart-page14.jpg)
- [light/13-chart-page3.jpg](../../../../design/explorer-review/reference/light/13-chart-page3.jpg)
- [light/13-chart-page4.jpg](../../../../design/explorer-review/reference/light/13-chart-page4.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| B3 — I compare a straight line with a stepped line | the series changes between months | I compare a straight line with a stepped line | the stepped line holds each value until the next month |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| B4 — I open Deploys | the line examples show monthly data | I open Deploys | a dot identifies each monthly observation |
| B5 — I open Active Subscriptions | the line group is open | I open Active Subscriptions | the line changes in steps |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 112-line-chart
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
