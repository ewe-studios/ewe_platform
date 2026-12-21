# Menu visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/43-menu.jpg](../../../../design/explorer-review/reference/light/43-menu.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Inspect the open menu | enabled actions appear beside the disabled Delete Permanently row | I inspect the open menu | the disabled row is visually distinct and cannot take activation |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Choose Rename | the menu sample has an enabled Rename row | I choose Rename | the action display identifies Rename and the menu closes |

Use the gallery acceptance checks for these examples.

- Popup Menu
- Context Menu
- Scrollable

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 19-menu
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.

The light image shows the closed state only. Compare the two outlined buttons in each pair.
Check the three centered dashed regions and their spacing against the [gallery check](../04-acceptance/check.md).
Open states and the dark theme need separate evidence.
