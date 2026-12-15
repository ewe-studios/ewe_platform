# Message — Retry a file on the intended message visual reference check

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
| Retry a file on the intended message | the second message is aligned at End | I reverse the reading direction | its avatar and actions move with its text to the left |
| Two messages have distinct actions | two messages have distinct actions | I reverse the reading direction | neither action moves to the other message |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Retry a file on the intended message | Retry has keyboard focus on the failed attachment | I press Enter | one retry starts and the unsent draft stays unchanged |
| Focus is on the retry command | focus is on the retry command | I move past Retry without activating it | no retry starts and both messages remain |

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
