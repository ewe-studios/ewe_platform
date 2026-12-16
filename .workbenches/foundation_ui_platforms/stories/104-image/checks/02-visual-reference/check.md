# Image — Remote illustration visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/35-image.jpg](../../../../design/explorer-review/reference/light/35-image.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| B3 — I inspect the loaded remote illustration | the remote illustration loads | I inspect the loaded remote illustration | the illustration sits centered inside a rounded frame with a border |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| B4 — I inspect the artwork | The remote illustration has loaded | I inspect the artwork | A blue Python square appears left of a gold Rust circle with construction lines |
| B5 — I inspect the frame | The 480 by 180 pixel frame is visible | I inspect the frame | The centered illustration measures 96 pixels high and retains its proportions |

Use the [measured comparison](../04-acceptance/visuals.md) for both modes and all five gallery cases.

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 104-image
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
