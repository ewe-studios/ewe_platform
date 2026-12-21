# Tooltip — Remove a hint with its control visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/82-tooltip.jpg](../../../../design/explorer-review/reference/light/82-tooltip.jpg)

Compare all [nine light sections](../04-acceptance/visuals.md). Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Remove a hint with its control | the Info control has a shortcut | I focus Info | the hint stays separate from the Info control name |
| The Search button has no shortcut binding | the Search button has no shortcut binding | I show its hint | the hint contains no shortcut from Info |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Remove a hint with its control | the tip on Remove me is visible | I remove its trigger | the tip disappears and the next control can receive focus |
| I remove the trigger before its delay expires | I remove the trigger before its delay expires | the removed trigger reaches its delayed opening time | no orphan hint appears |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 91-tooltip
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
