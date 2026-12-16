# Calendar visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [dark/11-calendar.jpg](../../../../design/explorer-review/reference/dark/11-calendar.jpg)
- [light/11-calendar.jpg](../../../../design/explorer-review/reference/light/11-calendar.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Show the accepted date in its month | Single month shows December 2026 and today is 16 December | I select 15 December | only 15 December uses the selected style and 16 December keeps the today marker |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Navigate the three-month calendar | the Multiple months example starts at December 2026 and clips February 2027 | I scroll horizontally to February 2027 | February 2027 fits inside the viewport and the other examples keep their positions |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 37-calendar
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.

Use the [section measurements](../04-acceptance/visuals.md) for both images.
