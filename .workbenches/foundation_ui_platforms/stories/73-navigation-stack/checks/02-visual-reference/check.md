# NavigationStack visual reference check

**Capture coverage** unavailable

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

No Kit capture shows this example. Use the feature checks to record the missing comparison.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Photos is the only visible page | A page transition is active from Notes to Photos | I inspect the view after the transition completes | Photos is the only visible page |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| The root stays current | The Kit base showcase has returned to its root page | I invoke Back | The root stays current |
| The same pushed page becomes current again | The base showcase has a page in forward history | I invoke Forward | The same pushed page becomes current again |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 73-navigation-stack
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
