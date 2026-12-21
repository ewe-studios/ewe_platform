# Highlighter — Read code without changing it visual reference check

**Capture coverage** shared

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

Use the frames below for this example within a shared panel.

- [light/28-editor.jpg](../../../../design/explorer-review/reference/light/28-editor.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Read code without changing it | a Rust line contains a variable declaration | I compare the keyword with a neighboring variable | the keyword has its own style and the variable keeps its spelling |
| Language support is off | language support is off | I display the source as plain text | no old keyword color remains |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Read code without changing it | I edited a Rust keyword in the editor | I copy the edited line | the marked range follows the edit and the copy matches the updated line |
| Language support is off after the first copy | language support is off after the first copy | I copy the line again | the source remains identical without language styling |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 96-highlighter
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
