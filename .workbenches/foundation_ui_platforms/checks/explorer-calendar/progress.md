# Explorer Calendar acceptance

The approved [Explorer task brief](../../stories/04-navigate/plans/01-outcome-explorer.md) adds three reference examples to Calendar.
The [reference checklist](../explorer-coverage/03-forms.md) links each example to the source.

| Example | Desktop acceptance |
| --- | --- |
| Single month | Show February. Select with arrow and Enter, then with the pointer. Reset clears selection. |
| Multiple months | Show February through April in one horizontal track. Scroll to April and select one date. Preserve each example's selection. |
| Disabled dates | Block Sunday, Wednesday, and Saturday in two consecutive weeks. Reject blocked pointer input and skip blocked dates with arrow keys. |
| Existing two-month view | Keep date alignment, narrow vertical scrolling, selection, and focus return. |
| Existing DatePicker | Keep cross-month range selection and its blocked date. |

Run the Calendar group in the desktop headless test target on macOS.

```sh
cargo test --locked --offline --profile uat -p component_explorer \
  --features desktop-headless-acceptance --test desktop_headless -- calendar_ date_picker
```

The headless cases exercise Local actions and signed Server actions.

## Baseline

The macOS baseline rejects each new selector at its first named activation.
The prior macOS binary passes all four Calendar and DatePicker regression tests.
Logs are in the external `local-inventory` evidence directory.

- `calendar-single-red.log`
- `calendar-other-variants-red.log`
- `calendar-existing-binary-regression.log`

## Focused result

The final localized source passes seven macOS tests with zero ignored in `calendar-variants-final-headless.log`.
The new tests cover both Local and signed Server outcomes.
The three new examples and four earlier Calendar and DatePicker checks pass.
The broader desktop headless run passes 63 tests with zero ignored in `calendar-variants-headless-regression.log`.
That run uses the binary from before the label translations.
The four example labels have French, Japanese, and Arabic translations.
The February, March, and April 2028 headings use the English fallback in those locales.

## Reference comparison

Review the upstream capture at `/Volumes/MacMaster/ewe-artefacts/ui-component-coverage/gpui-kit-design-review/02-calendar.jpg`.
It shows all three labeled examples down one page. The month grids are centered, about 248 points wide, with 32-point day spacing and plain day numbers.
The disabled example uses muted dates. The three-month example shares previous and next arrows.
Explorer shows one example at a time through a selector and uses the approved gallery day buttons.
This remains an open design gap under [issue 2435](https://github.com/ewe-studios/ewe_platform/issues/2435).
The Explorer verification uses a simulated desktop. It adds no visible window.

## Panel audit still open

The reference control also has previous and next month navigation and separate month and year selection views.
The current examples test the fixed calendar view described in the task brief.
Review those controls against the [reference navigation](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/time/calendar.rs#L731-L830) in the panel-level audit.
