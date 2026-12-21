# Message — Mirror the outgoing row visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [dark/45-message.jpg](../../../../design/explorer-review/reference/dark/45-message.jpg)
- [light/45-message-page2.jpg](../../../../design/explorer-review/reference/light/45-message-page2.jpg)
- [light/45-message.jpg](../../../../design/explorer-review/reference/light/45-message.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Mirror the outgoing row | the second message is aligned at End | I reverse the reading direction | its avatar and actions move with its text to the left |
| Two messages have distinct actions | two messages have distinct actions | I reverse the reading direction | neither action moves to the other message |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| B3 — I inspect its footer | Actions shows “The response could not be sent.” | I inspect its footer | Failed to send and Retry appear together below that response |
| B4 — I inspect the file | Attachment shows the sales dashboard reply | I inspect the file | The reply shows sales-dashboard.pdf, “PDF · 2.4 MB” and Open |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 82-message
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.

Use the [section measurements](../04-acceptance/visuals.md) for all nine sections.
The captured gallery does not demonstrate direction changes or a file transfer.
