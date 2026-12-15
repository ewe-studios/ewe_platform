# Empty — Recover from an empty search visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/29-empty.jpg](../../../../design/explorer-review/reference/light/29-empty.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Recover from an empty search | the search returns no projects | I inspect the empty search in a narrow view | No projects found and Clear search remain readable together |
| The empty view contains a long message | the empty view contains a long message | I narrow the layout | the message does not cover Clear search |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Recover from an empty search | No projects found appears for my query | I choose Clear search after a search with no matches | the query clears and the example returns to its reset state |
| The search has no results | the search has no results | I try Next with no matching rows | no previous project opens |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 92-empty
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
