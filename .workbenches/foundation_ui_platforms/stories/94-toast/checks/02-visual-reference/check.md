# Toast — Pause a temporary notice visual reference check

**Capture coverage** shared

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

Use the frames below for this example within a shared panel.

- [light/48-notification-page2.jpg](../../../../design/explorer-review/reference/light/48-notification-page2.jpg)
- [light/48-notification.jpg](../../../../design/explorer-review/reference/light/48-notification.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Pause a temporary notice | a notice has time left before expiry | I pause the visible stack | the current notice stays readable in its original position |
| A notice remains paused beyond its original delay | a notice remains paused beyond its original delay | I inspect the stack | its text remains visible without a duplicate |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Pause a temporary notice | a keyed notice has remained visible while paused beyond its delay | I resume the stack | the notice expires after its remaining time |
| I pause a notice before it expires | I pause a notice before it expires | the expiry time passes while the stack stays paused | the notice does not disappear |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 94-toast
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
