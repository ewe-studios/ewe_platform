# LiveRegion visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/42-liveregion.jpg](../../../../design/explorer-review/reference/light/42-liveregion.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Expose urgent status with its priority | the failed-save message appears | I inspect the status region | it exposes Could not save: disk full as an assertive update |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Compare save and failure announcements | the Assertive example has keyboard focus on Fail Save | I activate Fail Save | the error announces once with assertive priority and focus stays on Fail Save |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 51-live-region
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.

Use the [measured initial view](../04-acceptance/visuals.md) for the two frames and their text.
Use the [action checks](../04-acceptance/check.md) for speech and recovery.
