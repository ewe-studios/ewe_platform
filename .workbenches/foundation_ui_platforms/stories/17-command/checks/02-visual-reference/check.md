# Command visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/19-command-page2.jpg](../../../../design/explorer-review/reference/light/19-command-page2.jpg)
- [light/19-command.jpg](../../../../design/explorer-review/reference/light/19-command.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Focus Calendar | the command list shows Calendar and disabled Calculator | I focus Calendar | Calendar shows visible focus and Calculator shows the disabled treatment |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Confirm Calendar | the inline command example shows Calendar as a result | I confirm Calendar | the gallery shows section 0, row 0 under Last confirmed |

Use the gallery acceptance checks for these examples.

- Inline
- Dialog
- Quick actions
- Scrollable
- Variable-height rows
- Search panel
- Last confirmed

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 17-command
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
