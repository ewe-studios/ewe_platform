# Shell — Compare live and paused prices visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/63-shell-visual-only-page2.jpg](../../../../design/explorer-review/reference/light/63-shell-visual-only-page2.jpg)
- [light/63-shell-visual-only.jpg](../../../../design/explorer-review/reference/light/63-shell-visual-only.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| B3 — I compare the two boards | the two quote boards are visible | I compare the two boards | both align prices under Last and changes under Change |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| B4 — I pause one board while quotes change | both desktop boards receive live prices | I pause one board while quotes change | its prices stay fixed while the other board updates |
| B5 — I resume the paused board | one board is paused | I resume the paused board | it shows current quotes again |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 108-shell
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.

[Compare each section and both scroll positions](../04-acceptance/visuals.md).
