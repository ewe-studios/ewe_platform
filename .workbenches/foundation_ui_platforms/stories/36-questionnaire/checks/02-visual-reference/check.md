# Questionnaire visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/54-questionnaire-page2.jpg](../../../../design/explorer-review/reference/light/54-questionnaire-page2.jpg)
- [light/54-questionnaire.jpg](../../../../design/explorer-review/reference/light/54-questionnaire.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Attach an error to its question | a server error targets the workspace question | I view that question | both workspace choices have red borders and the error appears below Team |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Correct a submitted answer | Personal has the workspace error and Complete flow has Question prompts selected | I activate Fix and submit again | the workspace submits Team after the error clears and Complete flow keeps Question prompts |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 36-questionnaire
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
