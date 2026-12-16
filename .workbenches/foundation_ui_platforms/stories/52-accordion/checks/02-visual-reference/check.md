# Accordion visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/02-accordion.jpg](../../../../design/explorer-review/reference/light/02-accordion.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| The border and icons distinguish the header from its answer | Bordered mode shows one open item with an icon | I render its closed neighbor | The border and icons distinguish the header from its answer |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Only the animation answer remains visible in Default. Account Settings stays open | The Default section is in single mode with “Is it accessible?” open | I open “Is it animated?” | Only the animation answer remains visible in Default. Account Settings stays open |
| Its panel stays hidden and the expanded items stay open | The Disabled item header is visible and closed | I activate Disabled item | Its panel stays hidden and the expanded items stay open |

Use the gallery acceptance checks for these examples.

- Default
- Custom style

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 52-accordion
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.

Use the [section measurements and negative checks](../04-acceptance/visuals.md) for the light comparison.
No dark Accordion capture is available.
