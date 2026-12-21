# MessageScroller — Read earlier replies during a stream visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/46-messagescroller-page2.jpg](../../../../design/explorer-review/reference/light/46-messagescroller-page2.jpg)
- [light/46-messagescroller.jpg](../../../../design/explorer-review/reference/light/46-messagescroller.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Read earlier replies during a stream | the last reply is growing | I scroll away from the latest reply during a stream | the jump button appears without covering the current text |
| The conversation has no messages | the conversation has no messages | I inspect the empty view | no jump target points to a missing message |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| B3 — I choose the down arrow in Streaming responses | I read earlier text while the response grows | I choose the down arrow in Streaming responses | The newest text comes into view and the view follows the growing reply |
| B4 — I choose Message 9 | Jumping to messages shows the first entry | I choose Message 9 | The ninth entry appears without moving the view in Streaming responses |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 83-message-scroller
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.

[Measured positions and missing views](../04-acceptance/visuals.md) distinguish visible evidence from source dimensions.
