# Form visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [dark/30-form.jpg](../../../../design/explorer-review/reference/dark/30-form.jpg)
- [light/30-form.jpg](../../../../design/explorer-review/reference/light/30-form.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Retain names when moving labels | the form shows Email above its control | I enable horizontal labels | Email moves beside the control and still names it |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Reflow without discarding drafts | the Form example has horizontal labels and edited Email and Bio drafts | I change the column count | the drafts remain and the Email label still names the same control |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 35-form
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.

Use [the measured layout](../04-acceptance/visuals.md) for every row. Record each manual observation separately.
