# LayoutDirection visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/40-layout-direction.jpg](../../../../design/explorer-review/reference/light/40-layout-direction.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Start padding moves to the right and the chevron points left | Logical start padding and a forward chevron follow the current direction | I change from left-to-right to right-to-left | Start padding moves to the right and the chevron points left |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| The example places the Arabic form controls in right-to-left order | The Arabic Form example is visible below Direction | I switch the Direction example to right-to-left | The example places the Arabic form controls in right-to-left order |
| The option stays checked after the change | The Arabic Form Remember option is checked | I switch direction | The option stays checked after the change |

Use the gallery acceptance checks for these examples.

- Direction
- Arabic Form

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 58-layout-direction
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.

Use the [section measurements](../04-acceptance/visuals.md) for the light image.
The reference set has no dark or right-to-left capture.
