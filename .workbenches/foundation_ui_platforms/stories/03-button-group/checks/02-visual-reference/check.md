# Button Group visual reference check

**Capture coverage** shared

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

Use the frames below for this example within a shared panel.

- [dark/10-button.jpg](../../../../design/explorer-review/reference/dark/10-button.jpg)
- [light/10-button-page2.jpg](../../../../design/explorer-review/reference/light/10-button-page2.jpg)
- [light/10-button.jpg](../../../../design/explorer-review/reference/light/10-button.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Inspect its outside and inside edges | a horizontal Button Group contains three adjacent buttons | I inspect its outside and inside edges | only the outside ends have rounded corners |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Activate Three in the vertical group | the Button panel shows horizontal and vertical groups | I activate Three in the vertical group | only the vertical Three control emits its action |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 03-button-group
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
