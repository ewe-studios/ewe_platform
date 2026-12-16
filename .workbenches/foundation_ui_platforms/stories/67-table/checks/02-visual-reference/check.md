# Table visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/74-table.jpg](../../../../design/explorer-review/reference/light/74-table.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Styled component

Open the [styled component feature](../../features/02-styled-component.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| The amount remains aligned with other amounts and the border encloses the cells | An invoice has a right-aligned amount and a payment method with an explicit line break | I display INV004 in the bordered table | The amount remains aligned with other amounts and the border encloses the cells |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Both show Credit Card and $250.00. Only Bordered labels the Method column | Default shows seven invoices and Bordered repeats the first six | I compare INV001 in both sections | Both show Credit Card and $250.00. Only Bordered labels the Method column |
| The footer displays $2,250.00 at the right edge | The Default section lists seven invoices | I inspect the footer | The footer displays $2,250.00 at the right edge |

Use the gallery acceptance checks for these examples.

- Default
- Bordered

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 67-table
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.

Use [the measured section anchors](../04-acceptance/visuals.md). Record the Default width discrepancy separately.
