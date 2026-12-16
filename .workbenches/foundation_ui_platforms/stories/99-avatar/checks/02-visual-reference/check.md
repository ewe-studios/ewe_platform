# Avatar — Recognize a person without a portrait visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/06-avatar.jpg](../../../../design/explorer-review/reference/light/06-avatar.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| B3 — I compare the custom shape and custom style | the custom portraits use explicit sizes | I compare the custom shape and custom style | both portraits measure 100 pixels and only the custom style has a three-pixel border |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| B4 — I compare the three fallback examples | the Avatar panel has a Fallback section | I compare the three fallback examples | I see JL, a user symbol and a building symbol |
| B5 — I compare Image with Fallback | Both sections are visible | I compare Jason Lee in both sections | Image shows his portrait. Fallback shows JL. |
| B6 — I compare both groups | Medium is active | I read each row from its start | Three portraits appear above five. Only the lower row ends with a separate ellipsis. |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 99-avatar
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
