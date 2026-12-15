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
| Read earlier replies during a stream | Stream response is running while I read Message 9 | I choose Latest | the view follows the growing response at the end |
| I am reading message nine during a stream | I am reading message nine during a stream | another part arrives before I choose Latest | the view stays on message nine |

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
