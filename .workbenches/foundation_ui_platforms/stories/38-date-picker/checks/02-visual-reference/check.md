# DatePicker visual reference check

**Capture coverage** dedicated

[Capture manifest](references.tsv) · [Kit source evidence](../../research/01-source.md) · [Check instructions](../../../../checks/visual-reference/check.md)

- [light/21-datepicker-page2.jpg](../../../../design/explorer-review/reference/light/21-datepicker-page2.jpg)
- [light/21-datepicker.jpg](../../../../design/explorer-review/reference/light/21-datepicker.jpg)

Compare the same example and theme. Record which visible details agree and which differ.

## Foundation application fixture

Use the [styled component feature](../../features/02-styled-component.md) for the footer state.
Run the [Foundation confirmation cases](../04-acceptance/confirmation.feature) separately. Runtime proof is pending.
The Kit captures show the gallery. Record a separate observation of the Foundation calendar footer.

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Show incomplete selection | The draft contains only 29 February 2028 | Inspect the calendar footer | The calendar marks the first date and Confirm is unavailable |
| Confirm a corrected range | The draft contains 29 February and 3 March 2028 | Activate Confirm | The picker closes and the field shows both dates |

## Gallery

Open the [gallery feature](../../features/03-story.md).

| Example | Set up | Do | Check |
| --- | --- | --- | --- |
| Accept the second endpoint | the Empty range draft starts on 29 February 2028 | I choose 3 March 2028 | the picker closes and the field displays both dates |

## Record the result

Record the example, theme, capture filename, and visible result. Mark any missing visual reference.
Run the feature steps for changes that need interaction. A still image shows only the state at capture time.
The file check confirms the references and their digests. Record the product comparison separately.

## Run check 02

Trigger: after-feature. Run from the workbench directory with Python 3 and the Kit reference files.

```sh
python3 -B checks/visual-reference/check.py --story 38-date-picker
```

Expect zero problems and exit code 0. A failed check means the reference record needs correction.
Record the output, image names and review result separately. A missing image leaves the visual comparison open.
