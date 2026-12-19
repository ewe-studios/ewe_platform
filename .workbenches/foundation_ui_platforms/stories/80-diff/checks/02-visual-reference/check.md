# Diff — Find the next change visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/24-diff.jpg](../../../../design/explorer-review/reference/light/24-diff.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Compare the opening view

Follow the [section measurements](../04-acceptance/visuals.md) at the original image size.
Compare the toolbar, file heading, change rows, warning and review separately.
Reject missing, extra or displaced controls.

## Check the other states

Use the [84 cases](../../features/03-story.md#scenarios) in both delivery modes.
Select Source file from Options and Example. Check both disabled arrows and the absence of old marks.
Compare the two columns in Split. Verify that copying lines 21 and 22 preserves indentation.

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

[Styled component](../../features/02-styled-component.md) · [Gallery acceptance](../../features/03-story.md)
