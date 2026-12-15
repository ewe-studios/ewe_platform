# Spinner — Recognize an ongoing task visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/70-spinner.jpg](../../../../design/explorer-review/reference/light/70-spinner.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Recognize an ongoing task | the task is already busy | I replace the default spinning icon with LoaderCircle | the circular icon rotates and the same task name remains |
| A task is already busy | a task is already busy | I change the rotation speed | the status name stays unchanged |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Recognize an ongoing task | both icon examples represent the same task | I compare both icon examples during loading | the symbols differ and both expose the same loading status |
| The task has already announced its start | the task has already announced its start | the animation repeats without a task change | no additional start announcement occurs |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 90-spinner
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
