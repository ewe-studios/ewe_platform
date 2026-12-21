# Sheet — Close a side panel visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/64-sheet.jpg](../../../../design/explorer-review/reference/light/64-sheet.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Close a side panel | the sheet uses the logical end edge | I switch the end placement from left-to-right to right-to-left text | the panel moves from the right edge to the left edge |
| The settings sheet is closed | the settings sheet is closed | I reverse the reading direction | no sheet or backdrop appears |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Close a side panel | Right Sheet... has opened the form | I choose Cancel | the opener regains focus after each close |
| A sheet blocks backdrop dismissal | a sheet blocks backdrop dismissal | I press the backdrop with overlay dismissal disabled | the sheet remains open |

Compare [all three sections and Options](../04-acceptance/visuals.md). Only the closed gallery has an image.

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 87-sheet
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
