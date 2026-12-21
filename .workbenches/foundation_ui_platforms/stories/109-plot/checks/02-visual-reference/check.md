# Plot — Locate a value on a plot visual reference check

**Capture coverage** shared

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

Use the frames below for this example within a shared panel.

- [light/13-chart-page3.jpg](../../../../design/explorer-review/reference/light/13-chart-page3.jpg)
- [light/13-chart-page4.jpg](../../../../design/explorer-review/reference/light/13-chart-page4.jpg)
- [light/13-chart-page5.jpg](../../../../design/explorer-review/reference/light/13-chart-page5.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| B3 — I move from one point to another | two points have different values | I move from one point to another | the guide and floating value move to the second point together |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| B4 — I inspect two months on the revenue line | the monthly revenue line has two distinct values | I inspect two months on the revenue line | the displayed amount follows the selected month |
| B5 — I clear the selection | a point is selected | I clear the selection | the temporary value closes |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 109-plot
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
