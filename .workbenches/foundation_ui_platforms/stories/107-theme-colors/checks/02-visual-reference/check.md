# ThemeColors — Preview colors before applying a theme visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/78-theme-colors-visual-only-page2.jpg](../../../../design/explorer-review/reference/light/78-theme-colors-visual-only-page2.jpg)
- [light/78-theme-colors-visual-only-page3.jpg](../../../../design/explorer-review/reference/light/78-theme-colors-visual-only-page3.jpg)
- [light/78-theme-colors-visual-only-page4.jpg](../../../../design/explorer-review/reference/light/78-theme-colors-visual-only-page4.jpg)
- [light/78-theme-colors-visual-only.jpg](../../../../design/explorer-review/reference/light/78-theme-colors-visual-only.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| B3 — I compare the dark preview with the window | the active window uses a light theme | I compare the dark preview with the window | the samples use dark colors while the surrounding window stays light |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| B4 — I choose Set Theme for the preview | I preview a theme different from the active one | I choose Set Theme for the preview | the surrounding window adopts the selected colors |
| B5 — I reopen the theme list | I have applied the preview | I reopen the theme list | the selected theme carries the active mark |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 107-theme-colors
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.

[Section anchors, dimensions, states and rejection checks](../04-acceptance/visuals.md)
