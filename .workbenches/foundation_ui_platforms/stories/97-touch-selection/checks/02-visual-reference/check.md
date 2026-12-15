# TouchSelection — Adjust text selection by touch visual reference check

**Capture coverage** unavailable

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

No Kit capture shows this example. Use the feature checks to record the missing comparison.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Adjust text selection by touch | both handles bound a two-word selection | I scroll the leading end outside the visible area | only the trailing handle remains visible and the selected range stays intact |
| One end lies outside the visible area | one end lies outside the visible area | I inspect the edge of the field | no extra handle appears at that edge |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Adjust text selection by touch | I selected two words in the input by touch | I choose Copy | the clipboard receives the final two words once |
| I select two words by touch | I select two words by touch | I scroll one handle out of view without dragging it | the range does not shrink |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 97-touch-selection
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
