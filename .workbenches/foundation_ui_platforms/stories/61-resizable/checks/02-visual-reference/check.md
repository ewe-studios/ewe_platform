# Resizable visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/57-resizable.jpg](../../../../design/explorer-review/reference/light/57-resizable.jpg)

Use the [visual measurements](../04-acceptance/visuals.md). Only the first two sections have a light reference. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| The left pane grows and the right pane shrinks | Left 2 starts at 200 pixels | Drag 70 pixels right | Left 2 reaches 270 and Right (Grow) loses 70 |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| The left pane returns to 200 pixels | Choose Compact left first | I choose “Reset left → 200” | The left pane returns to 200 pixels |
| The right pane measures 80 pixels | Right starts at 200 pixels | I choose “Compact right → 80” | The right pane measures 80 pixels |

Use the gallery acceptance checks for these examples.

- Nested Panels
- Growing Panel
- Flex Behavior
- Programmatic Resize

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 61-resizable
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
