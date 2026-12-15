# Attachment — Remove a failed upload safely visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [dark/05-attachment.jpg](../../../../design/explorer-review/reference/dark/05-attachment.jpg)
- [light/05-attachment-page2.jpg](../../../../design/explorer-review/reference/light/05-attachment-page2.jpg)
- [light/05-attachment.jpg](../../../../design/explorer-review/reference/light/05-attachment.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Remove a failed upload safely | an upload failed next to an active upload | I compare the failed tile with an upload at 62 percent | the failed tile offers Retry and the active tile shows 62 percent |
| The image exceeds the size limit | the image exceeds the size limit | I inspect its controls | Remove remains available without a network retry command |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Remove a failed upload safely | photo.png is retrying in Composer after a network error | I remove it before completion | the file leaves the draft and the text stays editable |
| I remove the file during retry | I remove the file during retry | the removed file reports success late | the file stays absent and no success announcement occurs |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 77-attachment
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
