# Notification — Distinguish task notices visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/48-notification-page2.jpg](../../../../design/explorer-review/reference/light/48-notification-page2.jpg)
- [light/48-notification.jpg](../../../../design/explorer-review/reference/light/48-notification.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Distinguish task notices | Connection unstable and Request failed are visible | I compare the two titles | the warning and error have distinct icons next to their titles |
| One task already has a visible notice | one task already has a visible notice | I repeat its key | no second card for that key appears |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Distinguish task notices | A Notification and B Notification each appear once in Keyed | I choose A Notification again | two notices appear with separate task labels |
| Manual close | Click vs Close and Show are active | Choose Dismiss All twice | Only Lifecycle remains |

Compare [all eleven sections](../04-acceptance/visuals.md). Check menu and notice states by interaction.

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 84-notification
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
