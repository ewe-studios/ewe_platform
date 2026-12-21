# Kbd visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/38-kbd.jpg](../../../../design/explorer-review/reference/light/38-kbd.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Inspect their boundaries | the outlined Enter hint appears beside the plain Enter hint | I inspect their boundaries | only the outlined hint has a border |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Read the minus, plus and Escape hints in order | the gallery shows the default keyboard hints | I read the minus, plus and Escape hints in order | each hint displays its own key and reading them emits no command |

Use the [measured light reference](../04-acceptance/visuals.md) for each group.

- Default
- Outlined
- Label

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 18-kbd
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
