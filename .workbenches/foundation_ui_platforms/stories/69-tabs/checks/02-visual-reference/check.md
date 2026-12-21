# Tabs visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/75-tabs-page2.jpg](../../../../design/explorer-review/reference/light/75-tabs-page2.jpg)
- [light/75-tabs.jpg](../../../../design/explorer-review/reference/light/75-tabs.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| The underline moves to Documents | An underline tab row displays Account and Documents | I select Documents | The underline moves to Documents |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| The selected indicator moves to Documents | Account is selected in the Tabs example | I activate Documents | The selected indicator moves to Documents |
| One tab appears after the existing tabs | The Dynamic Tabs section has several tabs | I choose Add Tab | One tab appears after the existing tabs |

Use the gallery acceptance checks for these examples.

- Tabs
- Underline Tabs
- Pill Tabs
- Outline Tabs
- Segmented Tabs
- Folder Tabs
- Dynamic Tabs
- Filling Space

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 69-tabs
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.

Use the [measured section checks](../04-acceptance/visuals.md) for both light images. No dark reference exists.
