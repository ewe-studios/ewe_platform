# AlertDialog — Keep control of a destructive choice visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/04-alertdialog.jpg](../../../../design/explorer-review/reference/light/04-alertdialog.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Keep control of a destructive choice | the discard confirmation is open | I inspect the Discard Draft footer | Discard uses the danger style and Cancel has an outline |
| The confirmation has no title | the confirmation has no title | I open Continue without Title | the body remains readable without an empty heading |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Keep control of a destructive choice | Discard Draft is open over my unsaved text | I choose Cancel | the prompt closes without a discard action |
| I open Close During Sync while synchronization continues | I open Close During Sync while synchronization continues | I choose Close while the action is blocked | Sync in progress stays open without closing the dialog |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 76-alert-dialog
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.

## Reference comparison

[Section measurements and open states](../04-acceptance/visuals.md)

Compare all ten sections in Local and signed Server modes. Use fresh state for each of the 40 tests.
The light image shows seven full groups and part of Keyboard. Use source evidence for the remaining states.
