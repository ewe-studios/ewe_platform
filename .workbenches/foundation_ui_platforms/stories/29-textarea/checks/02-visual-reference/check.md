# Textarea visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/77-textarea-page2.jpg](../../../../design/explorer-review/reference/light/77-textarea-page2.jpg)
- [light/77-textarea.jpg](../../../../design/explorer-review/reference/light/77-textarea.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Keep wrapped text readable | a narrow textarea holds a long sentence | I turn wrapping on | the sentence continues on the next display line and its value stays intact |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Compare editing and submission | the Textarea and Submit on Enter examples hold separate drafts | I press Enter in each example | ordinary editing inserts a newline and the chat emits one submission |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 29-textarea
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.

Compare all [section anchors and states](../04-acceptance/visuals.md) in both delivery modes.
