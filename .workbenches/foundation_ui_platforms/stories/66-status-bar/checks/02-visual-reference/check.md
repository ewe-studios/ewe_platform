# StatusBar visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/71-statusbar.jpg](../../../../design/explorer-review/reference/light/71-statusbar.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| The main branch and UTF-8 appear in their assigned regions | Editor has a branch at the start and encoding at the end | I render the status bar | The main branch and UTF-8 appear in their assigned regions |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| The editor values remain readable and the alignment example keeps distinct regions | Editor displays Ln 12, Col 34 and Rust | I inspect the Editor and Alignment examples | The editor values remain readable and the alignment example keeps distinct regions |
| A notification reads “Go to Line/Column” | The Editor status bar displays Ln 12, Col 34 | I activate Ln 12, Col 34 | A notification reads “Go to Line/Column” |

Use the gallery acceptance checks for these examples.

- Editor
- Application
- Alignment

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 66-status-bar
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.

Check [all seven strips](../04-acceptance/visuals.md) and [all 19 scenarios](../../features/03-story.md#scenarios).
