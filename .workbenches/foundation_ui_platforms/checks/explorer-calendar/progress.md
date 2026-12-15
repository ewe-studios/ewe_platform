# Explorer Calendar acceptance

The approved [Explorer task brief](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/plans/01-outcome-explorer.md) adds three reference examples to Calendar.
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

## Selector baseline result

The localized selector build passes seven macOS tests with zero ignored in `calendar-variants-final-headless.log`.
The new tests cover both Local and signed Server outcomes.
The three new examples and four earlier Calendar and DatePicker checks pass.
The broader desktop headless run passes 63 tests with zero ignored in `calendar-variants-headless-regression.log`.
That run uses the binary from before the label translations.
The four example labels have French, Japanese, and Arabic translations.
The selector build uses English month headings in those locales.

## Reference comparison at the selector baseline

Review the [upstream Calendar capture](../../design/explorer-review/baseline/reference/02-calendar.jpg).
It shows all three labeled examples down one page. The month grids are centered, about 248 points wide, with 32-point day spacing and plain day numbers.
The disabled example uses muted dates. The three-month example shares previous and next arrows.
The selector build shows one example at a time and uses the gallery day buttons.
This comparison informs the inline layout below.
The Explorer verification uses a simulated desktop. It adds no visible window.

## Panel audit still open

The reference control also has previous and next month navigation and separate month and year selection views.
The current examples test the fixed calendar view described in the task brief.
Review those controls against the [reference navigation](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/calendar.rs#L731-L839) in the panel-level audit.

## Inline layout

The owner approves the [inline layout](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/plans/01-outcome-explorer.md#desktop-component-details).
The acceptance test first fails at the missing Single month heading in `calendar-inline-red.log`.
The Calendar page now shows the three reference sections above the two-month travel example.
Each section has a heading, an explanation, and a reset for its dates.
The month headings and date labels now use French, Japanese, and Arabic translations.
The three-month row scrolls sideways. The detail viewport scrolls vertically.
The reference month and year navigation remains open under [issue 2435](https://github.com/ewe-studios/ewe_platform/issues/2435).

The muted dates have contrast ratios of 4.72 to 1 on the light surface and 6.76 to 1 on the dark surface.

The focused joint test measures the four inline sections at both window sizes.
The first month is 248 points wide. Its day columns advance by 32 points.
The final axis test passes in both delivery modes in `detail-shell/desktop-shell-calendar-axis.log`.
A vertical wheel moves the page and keeps the horizontal position.
A horizontal wheel reveals April and keeps the page position. A pointer click selects the date.
The [nested wheel fix](https://github.com/ewe-studios/ewe_platform/issues/2444) uses an axis-only style on both viewports.
The [final macOS regression](../desktop-detail-shell/progress.md#verification) passes 67 headless and 44 integration tests.

## Compact desktop capture

The [detail shell pixel diagnostic](../desktop-detail-shell/progress.md#rendered-evidence) shows the compact heading and the selected Calendar rail entry.
The initial, scrolled, and end images follow the same page through all four examples.
The capture opens no native window.

- [Initial view](../../design/explorer-review/foundation/1320x1000-light/components/Calendar.png)
- [Three months and disabled dates](../../design/explorer-review/foundation/1320x1000-light/components/Calendar-scrolled.png)
- [Final travel example](../../design/explorer-review/foundation/1320x1000-light/components/Calendar-end.png)


## Month navigation and preview follow-up

Started on 15 December 2026 from master revision `be398a401`.
The new desktop checks exercise the travel card and month arrows in Local and signed Server modes.

- Choose March 3 in the card and confirm it in detail.
- Choose March 5 in the travel detail and confirm that it appears on return to the card.
- Select February 29 in Single month. Browse to January and back. Confirm that February 29 remains selected.

The navigation reference uses one arrow pair for the three-month view.
The single-month views also have month and year selectors.
The [approved continuation brief](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/plans/01-outcome-explorer.md#continue-the-reference-examples-after-the-desktop-corrections) records the scope.
The first combined build stopped during storage maintenance.
The managed cache build after maintenance completed on macOS on 15 December.
The 16-case Calendar, Button and Input baseline had 2 passes and 14 failures.

All four Calendar tests reproduced their intended gaps:

| Check | First failure |
| --- | --- |
| Selected date after browsing | The keyboard cannot activate `calendar-single-previous`. |
| Month and year pickers | The keyboard cannot open `calendar-single-month`. |
| Independent month navigation | The keyboard cannot activate `calendar-multiple-next`. |
| Travel date in the returned card | The card has no selected March 5 after the user selects it in detail. |

The full baseline log is `calendar-button-input-managed-red-retry.log` in the assigned test evidence.
The current source adds named navigation and updates the travel card from the selected date.
The managed combined run checks the changes. The new rows stay open until the tests and captures pass.

The first combined verification passed ten Calendar cases.
The picker case selected January but lost focus because the Back control kept an earlier focus marker.
The next run passed all 11 Calendar tests in both modes.
It checks selection of leap day, return focus after month and year selection, and the 2029 day count.

The passing run is `reference-followup-managed-verification.log` in the assigned test evidence.
It also verifies independent dates, both scroll axes, narrow pointer input, and the existing panel outcome.
Wide and narrow rendered evidence for the new controls remains pending.
