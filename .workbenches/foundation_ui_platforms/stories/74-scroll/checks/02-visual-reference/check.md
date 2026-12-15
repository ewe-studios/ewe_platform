# Scroll visual reference check

**Capture coverage** shared

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

Use the frames below for this example within a shared panel.

- [light/59-scrollbar.jpg](../../../../design/explorer-review/reference/light/59-scrollbar.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| The final content is visible and stays within the viewport bounds | The content exceeds the viewport height | I scroll to the end of the vertical axis | The final content is visible and stays within the viewport bounds |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| The vertical position changes and the right edge stays visible | The shared Scrollbar example is at the bottom-right corner | I scroll upward | The vertical position changes and the right edge stays visible |
| The content stays at its initial position | The Short data set fits a viewport on one axis | I try to scroll along that axis | The content stays at its initial position |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 74-scroll
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
