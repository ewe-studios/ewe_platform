# SankeyChart — Trace a flow between accounts visual reference check

**Capture coverage** shared

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

Use the frames below for this example within a shared panel.

- [light/13-chart-page17.jpg](../../../../design/explorer-review/reference/light/13-chart-page17.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| B3 — I compare the two ribbons | costs take 60 while profit takes 40 | I compare the two ribbons | the costs ribbon is wider and both ribbons meet their named destinations |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| B4 — I inspect an income statement node | the gallery shows an income statement | I inspect an income statement node | its label identifies the account and amount |
| B5 — I move to the next statement period | another statement period is available | I move to the next statement period | the heading and flows refer to that period |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 116-sankey-chart
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.

## Shared Automotive checks

Use the page 17 image at the start of this check.
Run the [pointer and keyboard checks](../../../102-chart/checks/04-acceptance/check.md#automotive-pointer-and-keyboard-checks).
Compare both fiscal years. Check the permanent captions separately from the tooltip.

## Check the permanent captions

Run the [annual caption checks](../../../102-chart/checks/04-acceptance/check.md#annual-node-captions).
Read the two Other accounts separately in each year.
The first account feeds Net Income. The second account receives operating expenses.
Neither account shows a growth rate.
The final column places selling expenses above income tax.
Check the same five columns after Replay.
