# Checkbox visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [dark/14-checkbox.jpg](../../../../design/explorer-review/reference/dark/14-checkbox.jpg)
- [light/14-checkbox.jpg](../../../../design/explorer-review/reference/light/14-checkbox.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Inspect the All files indicator | only one file is selected | I inspect the All files indicator | it shows a mixed mark distinct from the check mark |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Focus Product updates and press Space | Product updates is clear and Remember this device is checked | I focus Product updates and press Space | Product updates becomes checked with one action and Remember this device remains checked |

Use the gallery acceptance checks for these examples.

- Default
- Without label
- Indeterminate
- Disabled
- Labels
- Size controls
- Reset

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 07-checkbox
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.

Use the [per-section image anchors and negative checks](../04-acceptance/visuals.md).
Compare all twelve indicators and the one Size menu. Check the three filenames in order.
