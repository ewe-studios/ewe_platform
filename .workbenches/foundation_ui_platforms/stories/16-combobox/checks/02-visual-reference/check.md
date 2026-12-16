# Combobox visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/18-combobox-page2.jpg](../../../../design/explorer-review/reference/light/18-combobox-page2.jpg)
- [light/18-combobox.jpg](../../../../design/explorer-review/reference/light/18-combobox.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Move focus to a visible result | the framework chooser contains a selected chip and an open list | I move focus to a visible result | the chip remains readable and the result has a visible focus treatment |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Attempt a third selection | the sample permits at most two frameworks and already shows two chips | I attempt a third selection | two chips remain selected |

Use the gallery acceptance checks for these examples.

- Default
- Multiple
- Groups
- Disabled items
- Icons
- Check icon
- Footer
- Custom trigger
- Badges
- Maximum selections
- Pinned items
- Rich items
- Overflow
- Count
- Values

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 16-combobox
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.

[Section measurements and rejection criteria](../04-acceptance/visuals.md)
