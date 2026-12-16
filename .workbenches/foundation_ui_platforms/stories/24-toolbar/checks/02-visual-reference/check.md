# Toolbar visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/81-toolbar.jpg](../../../../design/explorer-review/reference/light/81-toolbar.jpg)

Use [the section measurements](../04-acceptance/visuals.md). Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Inspect the row | the toolbar shows Document, History and Formatting groups | I inspect the row | three vertical lines separate the groups and font picker without visible group names |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Choose a market with Bold pressed | Bold is pressed and the Market list is open | I choose Hong Kong | Bold stays pressed and the Market trigger shows Hong Kong |

Use the gallery acceptance checks for these examples.

- Default
- Mixed controls

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 24-toolbar
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
