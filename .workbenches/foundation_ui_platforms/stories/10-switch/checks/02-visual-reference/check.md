# Switch visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [dark/73-switch.jpg](../../../../design/explorer-review/reference/dark/73-switch.jpg)
- [light/73-switch.jpg](../../../../design/explorer-review/reference/light/73-switch.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Compare their tracks and thumb positions | an on switch and an off switch are visible | I compare their tracks and thumb positions | their thumb positions distinguish on from off |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Try the disabled switch label | Airplane mode is disabled and on | I click its label | Airplane mode stays on and emits no change |

Use the [visual measurements](../04-acceptance/visuals.md) for these examples.

- Default
- Long labels
- Disabled
- Color
- Panel options

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 10-switch
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
