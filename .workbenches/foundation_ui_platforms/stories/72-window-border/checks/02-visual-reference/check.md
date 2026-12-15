# WindowBorder visual reference check

**Capture coverage** unavailable

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

No Kit capture shows this example. Use the feature checks to record the missing comparison.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| The tiled left edge has no outer inset | A window has a tiled left edge | I render its outline | The tiled left edge has no outer inset |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| The tiled edge loses its outer inset | The desktop host uses a window border with an untiled left edge | I tile the left edge | The tiled edge loses its outer inset |
| Width increases and height stays fixed | A supported desktop window has a free right edge | I drag the right edge to the right | Width increases and height stays fixed |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 72-window-border
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
