# Dropdown Button visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/26-dropdownbutton.jpg](../../../../design/explorer-review/reference/light/26-dropdownbutton.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Focus its trigger with the keyboard | the Export split button is visible | I focus its trigger with the keyboard | the primary label and the arrow remain visually distinct |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Dismiss the Export alternatives | the Export alternatives are open | I press Escape | the alternatives close and the last action display stays unchanged |

Use the gallery acceptance checks for these examples.

- Basic split
- Inner button options
- Inherited styling

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 04-dropdown-button
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.

Use the [section measurements and manual checks](../04-acceptance/visuals.md) for each comparison.
