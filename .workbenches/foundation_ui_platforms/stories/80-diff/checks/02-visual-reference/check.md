# Diff — Find the next change visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/24-diff.jpg](../../../../design/explorer-review/reference/light/24-diff.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Find the next change | the second change is current in Unified | I switch from Unified to Split | the marked lines still identify the second change in the same file |
| The file contains no changes | the file contains no changes | I switch from Split to Unified | no change marker appears in the gutter |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Find the next change | I selected lines after jumping to the second change | I copy the selection | the copied text matches those source lines without gutter numbers |
| The first file has changes | the first file has changes | I load an unchanged file | Previous change and Next change are both disabled |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 80-diff
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
