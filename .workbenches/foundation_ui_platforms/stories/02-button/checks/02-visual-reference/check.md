# Button visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [dark/10-button.jpg](../../../../design/explorer-review/reference/dark/10-button.jpg)
- [light/10-button-page2.jpg](../../../../design/explorer-review/reference/light/10-button-page2.jpg)
- [light/10-button.jpg](../../../../design/explorer-review/reference/light/10-button.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Hold the pointer down on Press me | the shadowed Press me example has focus | I hold the pointer down on Press me | the shadow disappears until I release the pointer |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Try a second activation while Save loads | the save sample shows a loading indicator after the first activation | I attempt a second activation while Save loads | the gallery records one accepted Save action and shows its completion |

Use the gallery acceptance checks for these examples.

- Pressed style
- Variants
- Icons
- Progress
- Outline
- Dropdown
- Horizontal group
- Vertical group
- Selection group
- Icon-only
- Custom size
- Custom color

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 02-button
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
