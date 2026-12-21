# Icon — Identify a command by its symbol visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/34-icon.jpg](../../../../design/explorer-review/reference/light/34-icon.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| B3 — I compare the search symbol with its colored copy | the search shape appears in two colors | I compare the search symbol with its colored copy | the same shape appears in two colors |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| B4 — I inspect Search and Searching | the gallery shows the inline search example | I inspect Search and Searching | Search shows a magnifying glass and Searching shows a rotating open circle |
| B5 — I inspect Custom Size | the Icon panel is open | I inspect Custom Size | I see 10 centered inside a small outlined square |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 103-icon
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.

Use the [six measured frames](../04-acceptance/visuals.md) for the light gallery. Inspect the full page before comparing individual controls.
