# Breadcrumb visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/08-breadcrumb.jpg](../../../../design/explorer-review/reference/light/08-breadcrumb.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Separators appear between segments and Projects appears last | Projects is the current segment after Documents | I render the breadcrumb at its normal width | Separators appear between segments and Projects appears last |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| The example displays “Selected: Documents” | The Interactive example shows Home, Documents, Projects and Current | I activate Documents | The example displays “Selected: Documents” |
| No selected-message appears and Projects stays current | The Default trail reads Home, Documents and Projects | I activate its plain Documents crumb | No selected-message appears and Projects stays current |

Use the gallery acceptance checks for these examples.

- Default
- Interactive

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 53-breadcrumb
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
