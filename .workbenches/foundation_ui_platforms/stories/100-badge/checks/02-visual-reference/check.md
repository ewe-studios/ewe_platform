# Badge — Read the unread count visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/07-badge.jpg](../../../../design/explorer-review/reference/light/07-badge.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| B3 — I compare a count of 3 with 103 under a limit of 99 | the count limit is 99 | I compare a count of 3 with 103 under a limit of 99 | I see 3 and 99+ on the respective badges |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| B4 — I open the Dot example | the Badge panel shows unread messages | I open the Dot example | the dot contains no number |
| B5 — I compare the Color examples | the Badge panel is open | I compare the Color examples | I see a blue count of 3 and a green dot |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 100-badge
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
