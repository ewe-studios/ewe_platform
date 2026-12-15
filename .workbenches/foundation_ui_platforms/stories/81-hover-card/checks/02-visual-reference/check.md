# HoverCard — Read a long preview visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/33-hovercard.jpg](../../../../design/explorer-review/reference/light/33-hovercard.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Read a long preview | the long documentation card is open | I scroll the long card to its final line | the last line is visible and the page keeps its position |
| The card is scrolled to its last line | the card is scrolled to its last line | I dismiss the card | the parent page retains its original scroll position |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Read a long preview | Hover for documentation opened a card above the page | I scroll inside the card | I can read the remaining documentation without moving the parent page |
| The slow trigger is idle | the slow trigger is idle | I leave a slow trigger before its opening delay expires | no card appears after the delay |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 81-hover-card
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
