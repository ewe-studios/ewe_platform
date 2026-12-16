# GridLayout visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/31-gridlayout.jpg](../../../../design/explorer-review/reference/light/31-gridlayout.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| All seven tiles fill one column in reading order without resize grips | Dashboard shows seven tiles across twelve columns | I switch One column on | All seven tiles fill one column in reading order without resize grips |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| The original card bounds return | The editable Dashboard contains a card that has moved | I choose Reset layout | The original card bounds return |
| The Dashboard cards occupy separate rows in one column | The Dashboard example has more than one card across | I enable One column | The Dashboard cards occupy separate rows in one column |

Use the gallery acceptance checks for these examples.

- Dashboard
- Drag Handle

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 56-grid-layout
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.

Use the [measured section comparison](../04-acceptance/visuals.md) for the default light state.
Check all seven Dashboard cards and four Drag Handle cards. Record missing states separately.
