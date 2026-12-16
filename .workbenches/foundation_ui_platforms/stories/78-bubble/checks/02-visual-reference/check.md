# Bubble — React to a single reply visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/09-bubble-page2.jpg](../../../../design/explorer-review/reference/light/09-bubble-page2.jpg)
- [light/09-bubble.jpg](../../../../design/explorer-review/reference/light/09-bubble.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| React to a single reply | the reaction sits at the logical end | I switch to right-to-left text | the reaction moves to the left edge of the same reply |
| The reaction has moved after a direction change | the reaction has moved after a direction change | I restore the original direction | the reaction returns to its original side without changing its count |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| React to a single reply | Like this message has focus after one Tab from Back to components | I press Space | the counts stay at 👍 2 and ✨ 1 without a selection change |
| The reaction starts unselected | Back to components has focus | I press Tab once | Like this message has focus. Both counts and selection stay unchanged. |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 78-bubble
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
