# GroupBox visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/32-groupbox.jpg](../../../../design/explorer-review/reference/light/32-groupbox.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component and gallery

Compare the [five section measurements](../04-acceptance/visuals.md) with the [styled component](../../features/02-styled-component.md).
Run the [12 gallery cases](../../features/03-story.md#scenarios) against the [story](../../features/03-story.md).
The light capture stops before the last border. Record the dark comparison as open.

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 57-group-box
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
