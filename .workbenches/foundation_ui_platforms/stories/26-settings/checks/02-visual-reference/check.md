# Settings visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [dark/62-settings.jpg](../../../../design/explorer-review/reference/dark/62-settings.jpg)
- [light/62-settings-page2.jpg](../../../../design/explorer-review/reference/light/62-settings-page2.jpg)
- [light/62-settings.jpg](../../../../design/explorer-review/reference/light/62-settings.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Inspect its setting page | the reveal command highlights Auto Update and keeps keyboard focus | I inspect its setting page | the row label and value control remain visible inside the tinted row |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Activate Search "update" | the Settings panel offers Search "update" | I activate Search "update" | the search field shows update and the visible matches include the Auto Update row |

Use the gallery acceptance checks for these examples.

- Page and group routes
- Toolbar commands
- Nested groups
- Appearance
- Font
- Other
- Updates
- Links
- About content
- Open General › Font
- Reveal Line Height
- Reveal Auto Update
- Search "update"

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 26-settings
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.

[Measured section anchors and source-only states](../04-acceptance/visuals.md)
