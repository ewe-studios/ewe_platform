# Popover — Close a temporary form visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/52-popover.jpg](../../../../design/explorer-review/reference/light/52-popover.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Close a temporary form | a trigger sits near the window edge | I open a popover near the window boundary | the body and dismissal control stay within reach |
| The window has little space below the trigger | the window has little space below the trigger | I open the anchored panel | the bottom controls remain reachable without clipping |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Close a temporary form | Popup Form contains an unsaved edit | I press Escape | the form closes without submitting and Popup Form regains focus |
| A form opens above another control | a form opens above another control | I move focus outside before the form closes | the outside control keeps focus |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 85-popover
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.

Use the [section measurements and manual checks](../04-acceptance/visuals.md) for all [19 scenarios](../../features/03-story.md#scenarios). Compare both delivery modes.
