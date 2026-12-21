# Dialog — Cancel a form without losing work visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [dark/23-dialog-open.jpg](../../../../design/explorer-review/reference/dark/23-dialog-open.jpg)
- [dark/23-dialog.jpg](../../../../design/explorer-review/reference/dark/23-dialog.jpg)
- [light/23-dialog-page2.jpg](../../../../design/explorer-review/reference/light/23-dialog-page2.jpg)
- [light/23-dialog.jpg](../../../../design/explorer-review/reference/light/23-dialog.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Cancel a form without losing work | the form has more content than fits | I scroll to the bottom of the dialog | the final content and the Cancel and Confirm buttons are reachable |
| The dialog has no title | the dialog has no title | I open Dialog without Title | the body appears without a blank heading |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Cancel a form without losing work | Open Other Dialog placed a second dialog above the first | I press Escape | only Other Dialog closes and the first dialog remains |
| The form blocks Escape | the form blocks Escape | I press Escape with keyboard dismissal disabled | the form stays open and Cancel remains available |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 79-dialog
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.

Use the [measured section positions](../04-acceptance/visuals.md) for each image. Check the separate list of missing states.
