# Root — Keep keyboard focus in the active window visual reference check

**Capture coverage** shared

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

Use the frames below for this example within a shared panel.

- [dark/23-dialog-open.jpg](../../../../design/explorer-review/reference/dark/23-dialog-open.jpg)
- [light/23-dialog-page2.jpg](../../../../design/explorer-review/reference/light/23-dialog-page2.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| B3 — I move focus inside the dialog | a dialog has two keyboard stops | I move focus inside the dialog | the focus indicator follows the active dialog control |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| B4 — I change language with a dialog open in one of two windows | the first window has an open dialog | I change language with a dialog open in one of two windows | the dialog remains in its original window |
| B5 — I dismiss that dialog | the dialog remains open after the language change | I dismiss that dialog | its trigger receives focus in the same window |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 118-root
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
