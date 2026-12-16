# Sidebar visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/66-sidebar.jpg](../../../../design/explorer-review/reference/light/66-sidebar.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| The collapsed icon rail appears on the right | The open sidebar is on the right in Icon mode | I collapse it | The collapsed icon rail appears on the right |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| The breadcrumb shows the chosen parent and child | The Offcanvas sidebar is open and a nested item is visible | I choose a nested item | The breadcrumb shows the chosen parent and child |
| The same primary destination is selected after reopening | The sidebar is collapsed with Icon selected | I open it with the toggle | The same primary destination is selected after reopening |

Use the gallery acceptance checks for these examples.

- Sidebar options
- Navigation content
- Icon mode
- Offcanvas mode
- Fixed mode
- Right side
- Click to open
- Dynamic children
- Primary items
- Nested items
- Generated child selection
- Nested switch
- New project

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 65-sidebar
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.

Use the [section measurements](../04-acceptance/visuals.md). The one image shows expanded left navigation only.
