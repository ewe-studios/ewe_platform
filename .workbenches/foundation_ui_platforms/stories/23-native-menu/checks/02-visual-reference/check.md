# Native Menu visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/47-nativemenu.jpg](../../../../design/explorer-review/reference/light/47-nativemenu.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Inspect both states | a supported host shows a native menu with checked and disabled items | I inspect both states | the host marks the checked item and dims the disabled one |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Clear Word Wrap in Open Menu | the Native Menu panel is open on a supported host | I clear Word Wrap in Open Menu | the next builder menu shows Word Wrap clear |

Use the [measured visual checks](../04-acceptance/visuals.md) for these examples.

- Builder API
- Menu Items
- Dropdown

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 23-native-menu
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
