# ColorPicker visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/17-colorpicker.jpg](../../../../design/explorer-review/reference/light/17-colorpicker.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Keep the committed trigger during preview | a red swatch preview is active over committed indigo | I leave the swatch | the trigger shows indigo throughout |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Commit a color in the picker example | The accent popup previews red-500 over indigo-500 | I select the previewed swatch | selection updates the committed swatch once |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 40-color-picker
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.

Use the [section measurements and negative checks](../04-acceptance/visuals.md) for the closed Medium state.
Record dark and popup results separately. The Kit image shows only the light closed state.
