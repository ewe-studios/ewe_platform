# AvatarGroup — Identify people in a limited group visual reference check

**Capture coverage** shared

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

Use the frames below for this example within a shared panel.

- [light/06-avatar.jpg](../../../../design/explorer-review/reference/light/06-avatar.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| B3 — I reverse the reading direction | the group has overlapping portraits | I reverse the reading direction | the first portrait moves to the new start edge and overlaps the second |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| B4 — I compare the six and eleven portrait groups | the Avatar panel shows two groups | I compare the six and eleven portrait groups | the first shows three portraits and the second shows five with an ellipsis |
| B5 — I inspect a group exactly at its limit | the indicator is enabled and the group is full | I inspect a group exactly at its limit | no overflow symbol appears |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 119-avatar-group
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
