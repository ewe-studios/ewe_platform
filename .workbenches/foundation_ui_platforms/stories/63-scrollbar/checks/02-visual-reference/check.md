# Scrollbar visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/59-scrollbar.jpg](../../../../design/explorer-review/reference/light/59-scrollbar.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Each thumb appears on its own track and represents its own offset | A two-axis view has overflowing content | I display the matching thumb on each axis | Each thumb appears on its own track and represents its own offset |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| The vertical track moves left and the horizontal track moves to the top | The Wide data set overflows horizontally and vertically | I select TopLeft from Placement while BottomRight is active | The vertical track moves left and the horizontal track moves to the top |
| The vertical movement leaves the horizontal offset at its new position | The Wide data set has a nonzero horizontal offset | I drag the vertical thumb | The vertical movement leaves the horizontal offset at its new position |

Use the gallery acceptance checks for these examples.

- Track placement
- Datasets
- Top left
- Top right
- Bottom left
- Bottom right
- Standard
- Wide
- Stress
- Short

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 63-scrollbar
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.

Use [the measured sections](../04-acceptance/visuals.md) for the light resting state.
Do not infer active tracks, menu appearance or dark colors from this image.
