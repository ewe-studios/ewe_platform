# Dock visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/25-dock.jpg](../../../../design/explorer-review/reference/light/25-dock.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| The content retracts and the bottom tab strip stays available | The bottom dock contains Terminal and Problems | I collapse the bottom dock | The content retracts and the bottom tab strip stays available |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Preview returns to its saved position | The saved dock layout has Preview beside Editor and Preview has moved | I choose Restore layout | Preview returns to its saved position |
| Restore layout is disabled | I have not saved a layout in the current gallery session | I inspect Restore layout | Restore layout is disabled |

Use the gallery acceptance checks for these examples.

- Sample panes
- Panel arrangement
- Layout toolbar
- Explorer
- Search
- Outline
- Editor
- Preview
- Terminal
- Problems
- Save layout
- Restore layout
- Automatic panel style
- Tab bar style
- Layout lock
- Tab close buttons
- Collapsed bottom bar
- Divider lines
- Dock visibility

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 55-dock
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.

Use the [section measurements](../04-acceptance/visuals.md) for every group and the toolbar.
Verify the title, exact description, disabled Restore layout and five group menus before interaction.
