# Rating visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/56-rating.jpg](../../../../design/explorer-review/reference/light/56-rating.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Inspect each star | the editable rating is four of five | I inspect each star | four stars show the selected treatment and the fifth shows the clear treatment |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Click its fourth star | the read-only example displays two stars | I click its fourth star | the example still displays two stars |

Use the gallery acceptance checks for these examples.

- Default
- Disabled
- Color

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 12-rating
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
