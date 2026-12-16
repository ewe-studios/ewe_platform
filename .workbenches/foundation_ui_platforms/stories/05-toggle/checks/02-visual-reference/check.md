# Toggle visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/80-toggle.jpg](../../../../design/explorer-review/reference/light/80-toggle.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Press Space on Favorite | the Favorite star is clear | I press Space on Favorite | the star shows its pressed treatment and focus remains visible |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Clear Preview and open the detail panel | the gallery is showing Preview pressed | I clear Preview and open the detail panel | Preview reads clear in the detail panel |

Use the gallery acceptance checks for these examples.

- Default
- Variants
- Group
- Single selection
- Size

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 05-toggle
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.

Use the [measured Kit sections](../04-acceptance/visuals.md) for the light Medium comparison.
Size is a toolbar menu above Default. It is not a fifth section.
