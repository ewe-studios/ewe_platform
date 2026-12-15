# GroupBox visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/32-groupbox.jpg](../../../../design/explorer-review/reference/light/32-groupbox.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Only the outlined fixture has a visible outline and both keep their headings | Default and Outlined groups contain the same controls | I render both groups | Only the outlined fixture has a visible outline and both keep their headings |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Product updates changes and its neighbor choices stay as they are | The Default example shows Email notifications | I toggle Product updates | Product updates changes and its neighbor choices stay as they are |
| Dark alone shows the selected state | The Outlined example offers Light, Dark and System | I choose Dark | Dark alone shows the selected state |

Use the gallery acceptance checks for these examples.

- Default
- Filled
- Outlined
- Without Title
- Custom Style

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 57-group-box
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
