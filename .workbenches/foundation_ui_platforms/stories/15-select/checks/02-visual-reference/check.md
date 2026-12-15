# Select visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/60-select-page2.jpg](../../../../design/explorer-review/reference/light/60-select-page2.jpg)
- [light/60-select.jpg](../../../../design/explorer-review/reference/light/60-select.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Move focus to English without confirming | Language is open with French selected | I move focus to English without confirming | the focused row and selected row have distinct indicators |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Confirm a different language | the Language example is open with a current choice | I confirm a different language | the popup closes and the trigger shows the confirmed choice |

Use the gallery acceptance checks for these examples.

- Search and clear
- Menu width
- Disabled
- Title prefix
- Menu height
- Search
- Empty
- Custom appearance
- Values
- Unmatched query

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 15-select
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
