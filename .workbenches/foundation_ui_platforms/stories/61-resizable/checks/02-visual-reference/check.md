# Resizable visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/57-resizable.jpg](../../../../design/explorer-review/reference/light/57-resizable.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| The left pane grows and the right pane shrinks | Two horizontal panes share a divider | I drag the divider to the right | The left pane grows and the right pane shrinks |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| The left pane returns to 200 pixels | The Programmatic Resize example has a 100 pixel left pane | I choose “Reset left → 200” | The left pane returns to 200 pixels |
| The right pane measures 80 pixels | The Programmatic Resize example has a right pane | I choose “Compact right → 80” | The right pane measures 80 pixels |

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
