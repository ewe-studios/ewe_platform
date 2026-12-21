# Editor visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/28-editor.jpg](../../../../design/explorer-review/reference/light/28-editor.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Show resized editor text | a focused editor contains three lines | I apply a larger font size | the text grows and the three lines retain their characters |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Undo after a font change | the Editor example contains one text edit and uses a larger font | I undo the text edit | the original source returns and the editor can continue accepting input |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 33-editor
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.

## Compare the light Code view

Use the original 1141 by 1399 pixel image. Measure from its upper left corner.

- The heading starts at x 271. The description sits above the divider at y 135.
- Code starts at x 271, Decorations at 322 and Completions at 416. Only Code has a dark underline.
- Count both endpoints. Options spans x 1056–1124 and y 158–181. The editor spans x 271–1124 and y 200–1353.
- The first row has a pale background. Numbers end near x 302. Source starts near x 325.
- Rows advance 20 pixels. The second import wraps before v_flex without a second number. Line 56 is the last visible line.
- Compare blue keywords, purple types, red 72, green strings and vertical indentation guides.

## Compare states outside the image

Use [the Kit source](../../research/01-source.md) and [the interaction cases](../../features/03-story.md#scenarios).
Check the Decorations gutter gap at half the root font size. Numbers use three quarters of that size.
Use muted text for inactive numbers and foreground text for the active number.
Check the heading warning background at 20 percent opacity. Compare each range, icon, tint and scrollbar mark before and after editing.
Record these results separately. The Code image provides no evidence for other tabs, open menus or dark mode.
