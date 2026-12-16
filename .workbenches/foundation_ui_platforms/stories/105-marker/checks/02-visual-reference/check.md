# Marker — Read a delivery status visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/44-marker.jpg](../../../../design/explorer-review/reference/light/44-marker.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| B3 — I compare Earlier messages and Unread messages | both notices appear in Variants | I compare Earlier messages and Unread messages | a separator marks the first and a border marks the second |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| B4 — I inspect the failed delivery notice | the Alignment section contains a delivery failure | I inspect the failed delivery notice | Retry appears beside the failure text |
| B5 — I inspect Delivered | the Alignment section is open | I inspect Delivered | the status sits at the trailing edge |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 105-marker
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.

[Section measurements and limits](../../checks/04-acceptance/visuals.md)

Run all 13 [gallery cases](../../checks/04-acceptance/gallery.feature) in both modes.
Compare ten sections and 34 rows. Keep Retry with the failed send only.
The Status failure has no action. Neither button has a Kit callback.
The loading examples appear together. Exclude Project files, Start loading and reset controls from detail.
