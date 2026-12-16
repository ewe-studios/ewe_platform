# Skeleton — Inspect the loading profile visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/67-skeleton.jpg](../../../../design/explorer-review/reference/light/67-skeleton.jpg)

Use the [measured gallery layout](../04-acceptance/visuals.md). Only the light loading state has image evidence. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Inspect the loading profile | the profile is still loading | I inspect the loading profile in the text example | a round shape precedes a full line and a shorter line |
| The profile has loaded | the profile has loaded | I inspect the final card | no loading shape remains beside the profile |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| B3 — I compare the two stacked Text bars | Text shows a round placeholder | I compare the two stacked Text bars | The first bar fills its column and the second spans two thirds |
| B4 — I inspect the loading shapes | Card is visible | I inspect the loading shapes | A 200-by-180-pixel media block sits above two 200-pixel bars |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 89-skeleton
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
