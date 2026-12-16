# RevealTabFocus visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/58-reveal-tab-focus.jpg](../../../../design/explorer-review/reference/light/58-reveal-tab-focus.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Field 8 appears with focus inside both scroll areas | Field 9 has focus and the inner viewport clips Field 8 above it | I press Shift+Tab | Field 8 appears with focus inside both scroll areas |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Field 9 receives focus and appears in the inner viewport | Field 10 has focus inside Nested scroll areas | I press Shift+Tab | Field 9 receives focus and appears in the inner viewport |
| Focus reaches Field 11 and the outer viewport exposes it | Field 10 has focus and Field 11 is below the outer viewport | I press Tab | Focus reaches Field 11 and the outer viewport exposes it |

Use the gallery acceptance checks for these examples.

- [Nested scroll areas](../04-acceptance/visuals.md#nested-scroll-areas)

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 62-reveal-tab-focus
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
