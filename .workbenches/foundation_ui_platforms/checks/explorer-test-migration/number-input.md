# NumberInput test migration

[Story 31](../../stories/31-number-input/STORY.md) covers quantity changes within the allowed range.
The [shared specification][spec] names each checked action beside its expected result.
The [desktop test target][registrations] registers these cases in each mode.
The [renderer tests][renderer] check the accessibility tree and field geometry.
The original checks are pinned to revision `d4cd335ff`.

| Original evidence | Action and expected result | Replacement |
| --- | --- | --- |
| [Open and observe][helpers] | Open Components and NumberInput. Each draft read returns the exact text and checks for surface errors. | `open_detail` opens the route. `observe_draft` reads the surface error immediately after the draft. |
| [Step and clear][helpers] | Activate a named step with Enter and redraw. Read the new draft. Focus the field and use Backspace for each character when clearing. Check the empty draft. | The desktop driver replays the input actions. The [shared specification][spec] checks action results, drafts, and surface errors. |
| [Default][default] | Read 1. Click the center of Decrease and read 0. Activate Decrease and read −1. Clear the field. Type and commit 42, then press x. Read 42x. Activate Increase and read 43. Verify Range stays at 10 and Quantity at 8. | `SIGNED` (5 cases per mode) |
| [Disabled][disabled] | Read 100. Before each focus attempt, measure the center of its target. Check that focus and invocation fail for the field and both step controls. Click each center, press 7, and redraw. Read 100 after each set of actions. | `DISABLED` (9 cases per mode) |
| [Suffix][suffix] | Read an empty draft. Type and commit 2x5. Read 25. Activate Info and read nonempty help. Read 25 again. Increase to 26. Clear the field. Increase to 1 and decrease to 0. Check that Decrease rejects Enter. | `SUFFIX` (7 cases per mode) |
| [Range][range] | Read 10. Check that Increase rejects Enter. Decrease to 9 and increase to 10. Clear the field, then type and commit 0. Check that Decrease rejects Enter. Increase to 1. Type and commit another 1. Read 11. Check that both steps reject Enter. Focus the field and press Backspace. Increase to 2. | `RANGE` (10 cases per mode) |
| [Number format][format] | Read 1234.56. Increase to 1334.56 and decrease to 1234.56. Clear the field. Type and commit 99.999. Read 99.99. Decrease to 0.00. Check that Decrease rejects Enter. Increase to 100.00. | `FORMATTED` (7 cases per mode) |
| [Number format][format] | Open the detail panel. Read the 1234.56 draft, confirm no surface error, and find 1,234.56 in the accessibility tree. | `formatted_field_exposes_the_grouped_decimal_in_the_accessibility_tree` |
| [Custom style][custom] | Read 0.9. Increase to 1.0 and to 1.5. Decrease to 1.0 and to 0.9. Activate Reset. Read 0.9 for Custom and 1 for Default. | `CUSTOM` (5 cases per mode) |
| [Quantity][quantity] | Open Components, search for numberinput, and activate the preview Increase. Read 9 in preview and after opening NumberInput. Resize to 1320 × 1000 and 640 × 760. Increase to 10. Activate Back. Read 10 in preview and check that focus returns to NumberInput. Reopen NumberInput, activate Reset, and read 8. | `QUANTITY` (6 cases per mode). The desktop driver applies both sizes before the detail increment. |
| [Quantity][quantity] | Repeat the same preview search and increment. Confirm 9 in preview and detail with no surface error. At both sizes find the decrease, input, and increase bounds for Default, Disabled, Suffix, Range, Number format, and Custom. The decrease ends before or at the input start. The increase starts at or after the input end. The increase right edge stays within the window width. | `preview_detail_keeps_six_number_fields_within_the_window` |
| [Earlier Quantity limit][earlier] | Activate Increase twice and click it once more. Confirm the named value stays at 10. | The separate [settings forms check][forms] retains this case. |

[The shared route and observer][infra] use the same simulated desktop setup in both modes.
Local mode runs the application actions on the host.
In-process Server mode uses signed view state and a service within the test process.
The desktop acceptance target registers 49 cases per mode.
The cases verify their starting values during setup.
The two renderer tests run both modes for each check.

## Verification

The macOS baseline passes all seven original tests in 101.43 seconds with exit code 0.
Each original runs both delivery modes.
The combined target discovers 1,220 tests and passes all 107 focused tests in 281.14 seconds.
Those tests include 49 Local acceptance cases, 49 in-process Server cases, two renderer tests, and seven originals.
The combined run exits with code 0.

The controlled run detects 110 faults in 324.88 seconds.
Each fault group exits with code 101 and reports the expected assertion.
For the 98 named acceptance cases, change the final observed value after the Given steps and action.
Keep the earlier observations in each case at their actual values.

| Controlled observation | Result |
| --- | --- |
| Invert the action result or restored focus, or append a character to the read draft. | All 98 named cases fail at the final assertion. |
| Replace 1,234.56 with 1234.56 in the accessibility tree. | The grouped decimal assertion fails in both modes. |
| Move the decrease edge into the input. | The decrease-to-input separation assertion fails in both modes. |
| Move the increase start into the input. | The input-to-increase separation assertion fails in both modes. |
| Move the increase edge beyond the window. | The window containment assertion fails in both modes. |
| Insert a surface error after a draft read in the acceptance driver or the renderer. | Four checks fail at the surface error assertion. |

The five modified files match their original checksums after fault removal.
After retirement, the target discovers 1,213 tests.
The only removed test names are the seven original NumberInput review cases.
All 100 replacements pass again in 308.14 seconds with exit code 0.
The separate settings forms quantity limit test passes in 17.79 seconds with exit code 0.
Rust formatting, local and revision-pinned file links, and the Story 31 coverage check pass.

Use the configured Mac Cargo storage from the assigned worktree.
The verification uses four processes and one test thread in each process.
Build the runner with this command.

```sh
cargo test -j 2 --locked -p component_explorer --test desktop_headless \
  --features desktop-headless-acceptance --no-run
```

From the Component Explorer package directory, use the executable path from Cargo.
Use `--list` to inspect test names.
Pass `--exact --test-threads=1` and the names from the `number_input::` and `number_input_integration::` modules.

Live signed Server, native hardware, browser, Apple mobile, Android, and Kit visual checks require separate results.
These checks do not measure speech output or count emitted effects.

[spec]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/number_input/spec.rs
[registrations]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/number_input/desktop.rs
[renderer]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/number_input_simulated_desktop.rs
[infra]: ../../../../backends/foundation_ui/examples/component_explorer/tests/infra/simulated_number_input.rs
[forms]: https://github.com/ewe-studios/ewe_platform/blob/12d238200323b7b569bfe385b9c09db2506a372f/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs
[helpers]: https://github.com/ewe-studios/ewe_platform/blob/d4cd335ffd412747878bfd1991cfa0a132297d45/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/number_input_review.rs#L7-L32
[default]: https://github.com/ewe-studios/ewe_platform/blob/d4cd335ffd412747878bfd1991cfa0a132297d45/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/number_input_review.rs#L34-L57
[disabled]: https://github.com/ewe-studios/ewe_platform/blob/d4cd335ffd412747878bfd1991cfa0a132297d45/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/number_input_review.rs#L59-L79
[suffix]: https://github.com/ewe-studios/ewe_platform/blob/d4cd335ffd412747878bfd1991cfa0a132297d45/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/number_input_review.rs#L81-L100
[range]: https://github.com/ewe-studios/ewe_platform/blob/d4cd335ffd412747878bfd1991cfa0a132297d45/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/number_input_review.rs#L102-L123
[format]: https://github.com/ewe-studios/ewe_platform/blob/d4cd335ffd412747878bfd1991cfa0a132297d45/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/number_input_review.rs#L125-L144
[custom]: https://github.com/ewe-studios/ewe_platform/blob/d4cd335ffd412747878bfd1991cfa0a132297d45/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/number_input_review.rs#L146-L164
[quantity]: https://github.com/ewe-studios/ewe_platform/blob/d4cd335ffd412747878bfd1991cfa0a132297d45/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/number_input_review.rs#L166-L199
[earlier]: https://github.com/ewe-studios/ewe_platform/blob/d4cd335ffd412747878bfd1991cfa0a132297d45/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L389-L401

The [Settings and Forms migration](settings-forms.md) maps the current quantity workflow cases.
