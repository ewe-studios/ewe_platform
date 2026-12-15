# Popup — Keep a popup in bounds visual reference check

**Capture coverage** shared

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

Use the frames below for this example within a shared panel.

- [light/52-popover.jpg](../../../../design/explorer-review/reference/light/52-popover.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Keep a popup in bounds | the popup uses a leading corner | I reverse the reading direction away from the boundary | the leading corner moves from left to right |
| The window has no space below the anchor | the window has no space below the anchor | I request placement below it | the panel adjusts without hiding its commands |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Keep a popup in bounds | the window has limited space on one side | I open the Boundary example beside the window edge | the panel adjusts its position and its commands remain reachable |
| The anchor touches the right edge | the anchor touches the right edge | I request placement at the clipped corner | the adjusted panel keeps its commands inside the window |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 93-popup
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
