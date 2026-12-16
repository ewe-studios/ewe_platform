# EditorDiff visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/27-editor-diff.jpg](../../../../design/explorer-review/reference/light/27-editor-diff.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Preserve source when changing gutters | the original and modified panes display a change | I change the gutter layout | only the Original number column moves and the source lines stay aligned |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Compare synchronized scrolling | the Editor Diff panes show the same start position with mirrored gutters | I scroll Original | Modified follows and the original and modified contents are intact |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 34-editor-diff
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.

Use the [measured sections](../04-acceptance/visuals.md) for the opening state.
Compare the four gutter arrangements and each changed row. Record missing dark or interactive references separately.
