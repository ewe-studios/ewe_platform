# Welcome — Read the introduction visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/01-introduction-page2.jpg](../../../../design/explorer-review/reference/light/01-introduction-page2.jpg)
- [light/01-introduction.jpg](../../../../design/explorer-review/reference/light/01-introduction.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| B3 — I select a paragraph and scroll | the introduction fills more than one screen | I select a paragraph and scroll | the text remains selectable in the formatted document |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| B4 — I open Introduction | the gallery lists Introduction | I open Introduction | the panel title reads Introduction |
| B5 — I scroll down the introduction | the introduction extends beyond the visible area | I scroll down the introduction | I can select a new passage without opening another panel |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 98-welcome
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
