# Slider visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/68-slider-page2.jpg](../../../../design/explorer-review/reference/light/68-slider-page2.jpg)
- [light/68-slider.jpg](../../../../design/explorer-review/reference/light/68-slider.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Inspect the track | a range slider has its lower thumb at 25 and its upper thumb at 75 | I inspect the track | the selected fill runs between the two thumbs |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Move the thumb across several steps | the logarithmic sample is at its minimum | I move the thumb across several steps | the displayed value follows the configured mapping and stays within its bounds |

Use the gallery acceptance checks for these examples.

- Default
- Range
- Reverse
- Duration
- Color temperature
- Color Picker
- Playback speed
- Output level

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 11-slider
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.

Follow the [eight section measurements](../04-acceptance/visuals.md). Compare both scroll positions. Only light captures are available.
