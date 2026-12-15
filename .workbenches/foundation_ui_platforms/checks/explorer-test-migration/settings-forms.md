# Settings and forms Explorer checks

[Issue 2510](https://github.com/ewe-studios/ewe_platform/issues/2510) tracks the move.
The [headless inventory](headless.md#settings_forms) links the component stories and their features.
The [Explorer plan](../../plans/component-explorer.md#one-scenario-per-user-outcome) defines the test boundaries.

The [shared scenarios][spec] use a fresh fixture for each named trigger.
Each scenario repeats its earlier inputs in Given and checks the preceding observations.
The [desktop registration][registration] runs each example in Local and in-process Server modes.
The [driver][driver] sends the original pointer and keyboard inputs.
The default desktop window is 1320 × 900 pixels. The source uses the default English locale.
The [desktop integration tests][integration] cover renderer geometry, rendered accessibility and the six routes visited in one session.

## Assertion map

The table covers 33 original tests, 68 direct assertion sites and 40 calls to the text assertion helper.
The [original helpers](https://github.com/ewe-studios/ewe_platform/blob/904ffd9fd7b867c274ebd856471d63e918d8d560/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L83-L111) check successful route entry, activation, pointer targets and exact text.
The [replacement steps][steps] check each named keyboard input and pointer target.
Text entry keeps the original focus, character keys and Enter through the shared desktop helper.

| Original test | Acceptance observations | Desktop integration evidence |
| --- | --- | --- |
| [InputGroup select all](https://github.com/ewe-studios/ewe_platform/blob/904ffd9fd7b867c274ebd856471d63e918d8d560/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L9-L41) | [select all][select-all]. Search `inputgroup` and open detail with `Initial text`. Enter on Select all focuses the field. Typing `x` replaces the draft. Clicking the locked search leaves `Searches: 0`. Back shows `x` in preview. |  |
| [Stock command search](https://github.com/ewe-studios/ewe_platform/blob/904ffd9fd7b867c274ebd856471d63e918d8d560/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L44-L79) | [command][command]. Search `command`. Focus the stock chooser and press Down. The query takes focus. Search `zzz` for `No stocks found`. Escape restores focus to the chooser. | [Stock results][stock-render] checks the original and empty result heights at 320 pixels. |
| [Button](https://github.com/ewe-studios/ewe_platform/blob/904ffd9fd7b867c274ebd856471d63e918d8d560/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L114-L132) | [busy][busy]. Enter on Save shows the original in-progress message. A pointer click on busy Save leaves `Accepted activations: 1`. Enter on Finish shows `No save is in progress.`. |  |
| [Checkbox](https://github.com/ewe-studios/ewe_platform/blob/904ffd9fd7b867c274ebd856471d63e918d8d560/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L135-L145) | [files][files]. Click Notes for `Selected 1 of 2`. Click All files for `Selected 2 of 2`. Enter on Reset for `Selected 0 of 2`. |  |
| [Switch](https://github.com/ewe-studios/ewe_platform/blob/904ffd9fd7b867c274ebd856471d63e918d8d560/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L148-L159) | [switch][switch]. Click the enabled switch. Click the locked switch. The accepted count stays `Accepted changes: 1`. |  |
| [Radio](https://github.com/ewe-studios/ewe_platform/blob/904ffd9fd7b867c274ebd856471d63e918d8d560/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L162-L169) | [express][express]. Select Express with Enter. A pointer click on locked Pickup keeps Express checked. |  |
| [Settings](https://github.com/ewe-studios/ewe_platform/blob/904ffd9fd7b867c274ebd856471d63e918d8d560/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L172-L188) | [settings][settings]. Click Auto Update for `Auto Update on`. Enter on Reset for `Auto Update off`. |  |
| [Slider](https://github.com/ewe-studios/ewe_platform/blob/904ffd9fd7b867c274ebd856471d63e918d8d560/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L191-L207) | [slider][slider]. Focus the logarithmic slider and press Right. The displayed whole number exceeds ten. |  |
| [Toggle](https://github.com/ewe-studios/ewe_platform/blob/904ffd9fd7b867c274ebd856471d63e918d8d560/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L210-L221) | [toggle][toggle]. Click Day and read `Day`. Click Week, Bold and Italic in order. The period stays `Week` and formatting reads `Bold, Italic`. |  |
| [Toolbar](https://github.com/ewe-studios/ewe_platform/blob/904ffd9fd7b867c274ebd856471d63e918d8d560/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L224-L238) | [toolbar][toolbar]. Click Bold for `Bold on`. Focus the Font button and press Down. Enter on Serif sets the font value `serif`. |  |
| [Combobox](https://github.com/ewe-studios/ewe_platform/blob/904ffd9fd7b867c274ebd856471d63e918d8d560/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L241-L251) | [food][food]. Open Food and enter `bro`. Broccoli appears and Carrot is absent. Clicking Broccoli leaves the original field without a committed value. | [Food results][food-render] checks that Broccoli has bounds and Carrot has none. |
| [Select](https://github.com/ewe-studios/ewe_platform/blob/904ffd9fd7b867c274ebd856471d63e918d8d560/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L254-L262) | [fruit][fruit]. Open Fruit and enter `pear`. Enter on Pear sets the field value `pear`. |  |
| [Dropdown Button](https://github.com/ewe-studios/ewe_platform/blob/904ffd9fd7b867c274ebd856471d63e918d8d560/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L265-L275) | [export][export]. Enter on primary Export reads `Default export`. Open the alternate menu and More. Enter on Report reads `Report exported`. |  |
| [Menu](https://github.com/ewe-studios/ewe_platform/blob/904ffd9fd7b867c274ebd856471d63e918d8d560/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L278-L285) | [menu][menu]. Open Menu. Enter on Search reads `Search opened`. |  |
| [Native Menu](https://github.com/ewe-studios/ewe_platform/blob/904ffd9fd7b867c274ebd856471d63e918d8d560/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L288-L298) | [native menu][native-menu]. Open Native Menu and More. Click the locked item for `No command yet`. Enter on Report reads `Report exported`. |  |
| [Keyboard hints](https://github.com/ewe-studios/ewe_platform/blob/904ffd9fd7b867c274ebd856471d63e918d8d560/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L301-L314) | [kbd][kbd]. Open Kbd through Components. Read endings `+` and `-`. Accept Escape or Esc without case sensitivity, or the exact `⎋` symbol. |  |
| [Date Picker](https://github.com/ewe-studios/ewe_platform/blob/904ffd9fd7b867c274ebd856471d63e918d8d560/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L317-L327) | [date][date]. Open Range and press Enter on 29 February 2028. Confirm refuses focus. Press Enter on 3 March and Confirm. Read `2028-02-29 – 2028-03-03`. |  |
| [Color Picker](https://github.com/ewe-studios/ewe_platform/blob/904ffd9fd7b867c274ebd856471d63e918d8d560/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L330-L345) | [color][color]. Hover red and keep `#2457c5`. Click red and commit `#a32439`. |  |
| [Form](https://github.com/ewe-studios/ewe_platform/blob/904ffd9fd7b867c274ebd856471d63e918d8d560/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L348-L363) | [form][form]. Type `ada` and press Enter in Email. Use Enter to change label display. Keep `ada`, `Platform engineer` and `1995-05-10`. |  |
| [Input](https://github.com/ewe-studios/ewe_platform/blob/904ffd9fd7b867c274ebd856471d63e918d8d560/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L366-L373) | [phone][phone]. Type `4155550198` and press Enter. Read `4155550198` and `(415)-555-0198` from separate readouts. |  |
| [Number Input](https://github.com/ewe-studios/ewe_platform/blob/904ffd9fd7b867c274ebd856471d63e918d8d560/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L376-L387) | [number][number]. Use Enter twice on Increase quantity. Click the same control. The quantity field reads `10`. |  |
| [One-time password input](https://github.com/ewe-studios/ewe_platform/blob/904ffd9fd7b867c274ebd856471d63e918d8d560/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L390-L399) | [otp][otp]. Type `123456` and press Enter. The count reads `6`. Click the locked field and press `7`. The count still reads `6`. |  |
| [Questionnaire](https://github.com/ewe-studios/ewe_platform/blob/904ffd9fd7b867c274ebd856471d63e918d8d560/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L402-L418) | [questionnaire][questionnaire]. Open the error example for `Enter more detail`. Focus Reason. Type `x`, press Enter, then activate Submit with Enter. The result contains `email` and `x`. |  |
| [Rating](https://github.com/ewe-studios/ewe_platform/blob/904ffd9fd7b867c274ebd856471d63e918d8d560/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L421-L429) | [rating][rating]. Select editable star four with Enter. Click locked star five. Editable star four and locked star three stay checked. |  |
| [Speech](https://github.com/ewe-studios/ewe_platform/blob/904ffd9fd7b867c274ebd856471d63e918d8d560/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L432-L439) | [speech][speech]. Start and cancel the sample with Enter. No transcript is shown. | The simulated desktop driver reads the absence of rendered transcript bounds. |
| [Stepper](https://github.com/ewe-studios/ewe_platform/blob/904ffd9fd7b867c274ebd856471d63e918d8d560/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L442-L449) | [stepper][stepper]. Press Enter on the second step. Press Enter to change axis. The second step stays checked. |  |
| [Textarea](https://github.com/ewe-studios/ewe_platform/blob/904ffd9fd7b867c274ebd856471d63e918d8d560/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L452-L465) | [textarea][textarea]. Enter Notes `a` then Chat `b`. The Chat count reads `1`. Return to the catalog and reopen Textarea with Enter. Notes retains `a\n`. |  |
| [Time Field](https://github.com/ewe-studios/ewe_platform/blob/904ffd9fd7b867c274ebd856471d63e918d8d560/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L468-L481) | [time][time]. Focus appointment seconds and press Up for `01`. Focus Reset, click locked seconds and press Up. Locked seconds read `00`. Appointment seconds still read `01`. |  |
| [Preference and quantity workflows](https://github.com/ewe-studios/ewe_platform/blob/904ffd9fd7b867c274ebd856471d63e918d8d560/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L484-L540) | [preferences][preferences]. Editable accepts one click. Locked-off and locked-on accept zero. [Quantity cases][quantity] retain all three invalid edits, unchanged customer name, receipt `Order quantity: 1250` and count `Accepted orders: 1`. | [Six routes][routes] visits all cases and returns to the same catalog after each result. |
| [Catalog section tabs](https://github.com/ewe-studios/ewe_platform/blob/904ffd9fd7b867c274ebd856471d63e918d8d560/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L543-L565) | [section tabs][section-tabs]. Right focuses Stories and leaves Components open. Enter opens Stories. Left focuses Components and leaves Stories open. Enter opens Components. |  |
| [Checkbox related story](https://github.com/ewe-studios/ewe_platform/blob/904ffd9fd7b867c274ebd856471d63e918d8d560/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L568-L607) | [related][related]. Search `check` and click Checkbox, then Notes. Visit related Product updates and accept one change. Return to one selected file, with Notes checked and Photos clear. Back restores `check` and focus on Checkbox. | [Mixed checkbox][mixed-render] reads accessible `All files` with role `CheckBox`. macOS reads numeric value 2. Other hosts read `Mixed`. |
| [Readable details at both widths](https://github.com/ewe-studios/ewe_platform/blob/904ffd9fd7b867c274ebd856471d63e918d8d560/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L610-L638) |  | [Field sizes][fields-render] measures Form Email, Customer name and Order quantity at 1320 × 1000. Widths are 280–400 pixels and heights are at least 44. At 390 × 740, Customer name is at least 250 pixels and fits by the right edge. |
| [Independent catalog categories](https://github.com/ewe-studios/ewe_platform/blob/904ffd9fd7b867c274ebd856471d63e918d8d560/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L641-L656) | [categories][categories]. Choose Settings in Components and Forms in Stories. Quantity appears and Product updates is absent. Returning to each section keeps its category. | The simulated desktop driver reads route visibility from rendered bounds. |

The quantity range and correction routes each reject `2001` with `Quantity must be between 1 and 2000.`
The trailing-text route rejects `15x` with `Quantity must contain a whole number.`
Each route reads the customer value before the first edit and compares it after the rejected entry.
It erases the exact number of invalid characters before entering `1250`.

### Comparison with existing scenarios

- Reuse [Save starts and reports progress][button-start] for independent coverage of the initial Enter request.
  Its [driver opens the same detail][button-open] in both modes and reads the same status.
  The original starting height differs. The two new busy Save cases repeat the status check at the original height.
  The current busy test repeats Enter. Its Finish test uses the pointer. These new cases keep the original pointer retry and keyboard Finish.
- The [Date Picker range][date-overlap] uses a pointer for 29 February and checks that Confirm is unavailable.
  Keep Enter for that date and check the result of focusing Confirm.
- The [Rating navigation][rating-overlap] uses a pointer on editable star five before testing the locked fifth star.
  Keep keyboard selection of star four and check both rating groups after the locked click.
- The [Select confirmation][select-overlap] checks the visible Pear title and closed list.
  Keep character keys, Enter on the query, Enter on Pear and the exact committed field value.
- The [Slider speed example][slider-overlap] checks multiplier text.
  Keep the whole-number readout for the logarithmic adjustment.
- The [Stepper axis case][stepper-overlap] selects step three before returning to step two.
  Keep the startup sequence that activates the second step before changing axis.
- The [native form tests][native-forms] use different validation inputs and correction values.
  Keep all six simulated stories and their exact input sequences.

## Controlled wrong observations

Keep the original inputs. Change one captured result before the assertion.
Run the affected scenario in both delivery modes. Check the failure names the intended observation.

| Observation | Temporary change |
| --- | --- |
| Focus | Report that the query did not take focus. Report success when the partial range tries to focus Confirm. |
| Text | Change one accepted count, validation message, selected period or order receipt. |
| Value | Report a committed Broccoli value. Report Pear as a different value. Change one preserved form draft or the customer name. |
| Selection | Clear Express, editable star four, locked star three, or the second step in the result. |
| Visibility | Show Carrot or a transcript. Hide Broccoli or the quantity case. |
| Key hint | Remove the plus or minus ending. Replace the Escape hint with another key. |
| Numeric threshold | Return `10` for the logarithmic result. |
| Questionnaire | Remove `email` or `x` from the result in separate probes. |
| Stock geometry | Report the initial height as 319 pixels. Keep the initial height and report a different empty height in a separate probe. |
| Food geometry | Remove the Broccoli bounds or include Carrot bounds after filtering. |
| Workflow order | Change one route result after a previous story returns to the catalog. |
| Mixed checkbox | Change the accessible role or report numeric 1 on macOS. Report a value other than `Mixed` on the other hosts. |
| Field geometry | Move the narrow Customer name past the right edge. Probe wide width and target height in separate runs. |

## Verification

The Mac test build uses the default profile and the assigned Cargo storage.

```sh
export CARGO_HOME=/Volumes/MacSSD/worktrees/foundation_ui/cache
cargo test --locked -j 2 -p component_explorer --test desktop_headless --features desktop-headless-acceptance --no-run
```

| Run | Result | Elapsed test seconds |
| --- | --- | --- |
| Before retirement | All 48 originals and 624 replacements pass. Discovery lists 3,528 tests. | 1702.52 |
| Changed observations | All 664 executions fail at the intended assertion. | 1867.27 |
| After retirement | Discovery lists 3,480 tests and drops only the 48 originals. The 624-case rerun is in progress. | In progress |

The runner selects exact names. Each process runs one test at a time.
The controlled observations and final run use up to eight test processes.
Each integration test uses both modes. The fault probe changes one captured result for one mode per execution.
Six initial probes selected an incorrect observation index. The corrected probes fail at all six intended text assertions.
The runner saves the fault binary and restores each temporary source edit byte for byte.
The final build and run use the restored sources.
Scoped Rust formatting, Git whitespace and all 118 story coverage checks pass.

This family passes 33 original tests, 70 Local cases, 70 in-process Server cases and five integration tests.
The changed observations produce 162 expected failures.
The mixed checkbox replay checks the accepted count, selected files and returned search and focus in one session.

Live signed Server, physical input, browser, Apple mobile, Android and Kit visual comparison remain open.
The accessible state check reads the renderer tree. Live screen reader output remains open.

## Historical references

Read the [headless inventory](headless.md#settings_forms) for the original Settings and Forms checks.
The [Settings and Forms check](../explorer-settings-forms/check.md) uses the current registration filters.
The Calendar and Date Picker records keep their pinned source revisions.

[spec]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/settings_forms/spec.rs
[registration]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/settings_forms/desktop.rs
[steps]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/settings_forms/dsl.rs
[driver]: ../../../../backends/foundation_ui/examples/component_explorer/tests/infra/simulated_settings_forms.rs
[integration]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/settings_forms_simulated_desktop.rs
[select-all]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/settings_forms/spec.rs#L53
[command]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/settings_forms/spec.rs#L73
[busy]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/settings_forms/spec.rs#L89
[files]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/settings_forms/spec.rs#L101
[switch]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/settings_forms/spec.rs#L113
[express]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/settings_forms/spec.rs#L122
[settings]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/settings_forms/spec.rs#L129
[slider]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/settings_forms/spec.rs#L138
[toggle]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/settings_forms/spec.rs#L145
[toolbar]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/settings_forms/spec.rs#L155
[food]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/settings_forms/spec.rs#L166
[fruit]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/settings_forms/spec.rs#L176
[export]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/settings_forms/spec.rs#L184
[menu]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/settings_forms/spec.rs#L195
[native-menu]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/settings_forms/spec.rs#L202
[kbd]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/settings_forms/spec.rs#L213
[date]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/settings_forms/spec.rs#L220
[color]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/settings_forms/spec.rs#L232
[form]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/settings_forms/spec.rs#L241
[phone]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/settings_forms/spec.rs#L250
[number]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/settings_forms/spec.rs#L256
[otp]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/settings_forms/spec.rs#L264
[questionnaire]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/settings_forms/spec.rs#L274
[rating]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/settings_forms/spec.rs#L286
[speech]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/settings_forms/spec.rs#L293
[stepper]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/settings_forms/spec.rs#L300
[textarea]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/settings_forms/spec.rs#L307
[time]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/settings_forms/spec.rs#L318
[preferences]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/settings_forms/spec.rs#L330
[quantity]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/settings_forms/spec.rs#L348
[section-tabs]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/settings_forms/spec.rs#L381
[related]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/settings_forms/spec.rs#L398
[categories]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/settings_forms/spec.rs#L416
[stock-render]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/settings_forms_simulated_desktop.rs#L20
[food-render]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/settings_forms_simulated_desktop.rs#L42
[routes]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/settings_forms_simulated_desktop.rs#L55
[mixed-render]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/settings_forms_simulated_desktop.rs#L95
[fields-render]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/settings_forms_simulated_desktop.rs#L141
[button-start]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/button/spec.rs#L45
[button-open]: ../../../../backends/foundation_ui/examples/component_explorer/tests/infra/simulated_button.rs#L11
[date-overlap]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/date_picker/spec.rs#L49
[rating-overlap]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/rating/navigation/spec.rs#L29
[select-overlap]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/select/dsl.rs#L51
[slider-overlap]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/slider/dsl.rs#L122
[stepper-overlap]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/stepper/spec.rs#L31
[native-forms]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/desktop/forms.rs#L22
