# Progress — Read upload progress visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/53-progress.jpg](../../../../design/explorer-review/reference/light/53-progress.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Read upload progress | both indicators represent one upload | I inspect both indicators at 60 percent | both fills and both accessible values indicate 60 percent |
| The upload has no numeric estimate | the upload has no numeric estimate | I inspect both shapes | neither shape announces zero percent |

## Gallery

Open the [gallery feature](../../features/03-story.md).
Check [all fourteen cases](../../features/03-story.md#scenarios) against the [measured sections](../04-acceptance/visuals.md).
The following table highlights two interactions.

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| B3 — I press Play | Loading is off and Value shows 75% | I press Play | Both indicators restart at zero and advance in two percentage point steps to 100% |
| B4 — I enable Loading | The two indicators show 25% | I enable Loading | Both indicators animate and the status labels read “Calculating…” and “Preparing analysis…” |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 86-progress
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
