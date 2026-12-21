# Pagination visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/51-pagination.jpg](../../../../design/explorer-review/reference/light/51-pagination.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Inspect the numbered controls | page three is current in a five-page strip | I inspect the numbered controls | the theme marks page three as current |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Return to page one | the Visible Pages example has page two selected | I activate Previous | page one becomes current again and Previous shows disabled |

Use the gallery acceptance checks for these examples.

- Default
- Visible Pages
- Compact Style
- Disabled

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 14-pagination
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.

Compare [each measured section](../04-acceptance/visuals.md). Record the missing dark reference separately.
