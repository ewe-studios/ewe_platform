# RadarChart — Compare two product profiles visual reference check

**Capture coverage** shared

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

Use the frames below for this example within a shared panel.

- [light/13-chart-page2.jpg](../../../../design/explorer-review/reference/light/13-chart-page2.jpg)
- [light/13-chart-page3.jpg](../../../../design/explorer-review/reference/light/13-chart-page3.jpg)
- [light/13-chart-page4.jpg](../../../../design/explorer-review/reference/light/13-chart-page4.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| B3 — I compare both profiles on that spoke | Alpha scores 3 and Beta scores 5 on one spoke | I compare both profiles on that spoke | the Beta point lies farther from the center |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| B4 — I open Alpha vs Beta | the profile cards use two products | I open Alpha vs Beta | two filled profiles share the labeled spokes |
| B5 — I open Beta Profile | the radar group is open | I open Beta Profile | the outline has no visible interior fill |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 114-radar-chart
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
