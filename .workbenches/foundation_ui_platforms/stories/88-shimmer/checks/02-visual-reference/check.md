# Shimmer — Replay a single sweep visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/65-shimmer.jpg](../../../../design/explorer-review/reference/light/65-shimmer.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Keep line breaks when motion stops | the animated label wraps across two lines | I enable reduced motion on a wrapping label | the highlight stops and the text keeps its line breaks |
| The label spans two lines | the label spans two lines | I disable animation | the text does not collapse onto a single line |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Replay a single sweep | the first sweep has stopped | I choose Replay in Play once | the highlight crosses the same label exactly once |
| The reader requests reduced motion | the reader requests reduced motion | I request replay with reduced motion enabled | the label stays visible without movement |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 88-shimmer
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.

Use the [measured anchors and source dimensions](../04-acceptance/visuals.md). The light capture ends after Play once.
