# Alert — Dismiss a banner visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [dark/03-alert.jpg](../../../../design/explorer-review/reference/dark/03-alert.jpg)
- [light/03-alert-page2.jpg](../../../../design/explorer-review/reference/light/03-alert-page2.jpg)
- [light/03-alert.jpg](../../../../design/explorer-review/reference/light/03-alert.jpg)

Use the [section measurements](../04-acceptance/visuals.md). Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Dismiss a banner | the overlap and payment notices are visible | I compare a calendar alert with the payment error | the calendar icon accompanies the overlap title and the error keeps its own message |
| The update notice has no close action | the update notice has no close action | I inspect its controls | no close button appears for that notice |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Dismiss a banner | the reporting and desktop update banners appear together | I close the read-only reporting banner | the reporting banner disappears and the desktop update notice remains |
| Maintenance | reporting has closed | I close Scheduled maintenance | the maintenance card and four banners remain |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 75-alert
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
