# Radio visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/55-radio.jpg](../../../../design/explorer-review/reference/light/55-radio.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Inspect it beside an unchecked option | the Standard radio has focus and is checked | I inspect it beside an unchecked option | Standard shows both a contrasting Check inside a filled circle and a visible focus indicator |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Activate Store pickup | the delivery sample is open | I activate Store pickup | the current delivery selection stays selected |

Use the gallery acceptance checks for these examples.

- Delivery
- Billing cycle

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 08-radio
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.

Use the [section anchors and rejection criteria](../04-acceptance/visuals.md).
The light image shows the initial selection. Verify focus separately with keyboard input.
