# Check the Alert and Tag acceptance corrections

[Issue 2495](https://github.com/ewe-studios/ewe_platform/issues/2495) tracks these corrections.
The [Alert scenarios](../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/alert/spec.rs) use fourteen cases per mode.
The [Tag scenarios](../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/tag/spec.rs) use eight cases per mode.

## Expected observations

| Case | Starting state | One action | Result |
| --- | --- | --- | --- |
| `dismiss_the_reporting_banner_once` | The reporting banner is visible and its dismissal count is zero. | Dismiss the reporting banner. | The banner and its control disappear. The visible count is one. |
| `keep_the_other_banners_after_dismissal` | Five banners are visible and the reporting dismissal count is zero. | Dismiss the reporting banner. | The other four banners remain. The visible count is one. |
| `return_to_medium_alerts` | The initial Medium spacing is recorded. Small spacing is less than that value. | Choose Medium. | The measured spacing equals the initial Medium value. |
| `the_color_examples_name_each_color_except_gray` | The component catalog is open. | Open Tag. | The complete list has the expected eighteen labels in display order. |

The Tag observer collects all visible text elements with the `tag-color-` identifier prefix.
The panel must expose every color tag with this prefix. The assertion compares the complete collection in order of its bounds.
Tag checks also read the text and bounds of the named rows. Fill, border, and corner radius require separate visual evidence.
The existing Alert reset case still checks that the restored banner can be dismissed.

## Mac checks without desktop input

Use the configured Cargo (Rust package manager) cache and target links in the assigned worktree.

```sh
CARGO_HOME=/Volumes/MacSSD/worktrees/foundation_ui/cache \
  cargo check --locked -p component_explorer --features desktop-acceptance --test controls_spec
```

The combined type check exits with code zero on macOS. Cargo reports 17 minutes and 10 seconds, including the shared lock wait.
The checks for Rust formatting and patch whitespace pass.

Six temporary Rust tests use the same assertions as the scenarios. They run without an Explorer process.
For a controlled rerun, copy each control's `dsl.rs` and `protocol.rs` into a temporary test crate in the worktree.
Add test functions in each copied domain steps module so the functions can set its recorded observations.
Use a driver that fails on any call. The tests supply observations directly.
Compile the temporary crate with `rustc --edition 2021 --test check.rs -o check` and run `./check`.
Use `check_no_dismissals`, `then_the_banners_return_to_the_initial_spacing`, and `then_i_see_the_eighteen_color_names_in_order` for the assertions below.

| Assertion | Controlled observation | Result |
| --- | --- | --- |
| Alert count and spacing | Count zero. Spacing starts at 40, changes to 20 and returns to 40. | Accepted |
| Alert count | The count starts at one. | Rejected by the dismissal baseline assertion |
| Alert spacing | Spacing starts at 40, changes to 20 and returns to 30. | Rejected by the Medium spacing assertion |
| Tag ordered labels | All eighteen labels in the expected order. | Accepted |
| Tag ordered labels | The expected list with Gray added at the end. | Rejected by the complete list assertion |
| Tag ordered labels | The first two labels change order. | Rejected by the complete list assertion |

## Linux isolated desktop checks

Use an approved isolated X11 display on Dark Tower. Start in the assigned worktree on that host.
Run each exact scenario in Local and signed Server mode.

```sh
failures=0
for mode in desktop_local desktop_signed_server; do
  for scenario in dismiss_the_reporting_banner_once \
    keep_the_other_banners_after_dismissal return_to_medium_alerts; do
    bash ci/run-desktop-linux.sh x11 cargo test --locked --profile uat \
      -p component_explorer --features desktop-acceptance --test controls_spec \
      "controls::alert::desktop::$mode::$scenario" -- --exact --test-threads=1 || failures=$((failures + 1))
  done
  bash ci/run-desktop-linux.sh x11 cargo test --locked --profile uat \
    -p component_explorer --features desktop-acceptance --test controls_spec \
    "controls::tag::desktop::$mode::the_color_examples_name_each_color_except_gray" \
    -- --exact --test-threads=1 || failures=$((failures + 1))
done
test "$failures" -eq 0
```

Expect one test in each command. Record the host, delivery mode and result for each test.
The current Explorer source has a single Alert warning and one Tag example with a style toggle.
The expanded panel outcomes and native observation results remain open.
[Issue 2435](https://github.com/ewe-studios/ewe_platform/issues/2435) tracks missing reference coverage.
[Issue 2498](https://github.com/ewe-studios/ewe_platform/issues/2498) tracks the desktop route transition failure.

### Dark Tower X11 results

The desktop worker ran the following exact cases in Local and signed Server modes.
Both modes reached each selected panel.
The worker used a private runtime directory and `ci/run-desktop-linux.sh x11`.
The runner used `cargo test --profile uat -p component_explorer --features desktop-acceptance --test controls_spec`.
The test runner used `--test-threads=1 --nocapture` with seven scenario filters.

| Test | Local | Signed Server |
| --- | --- | --- |
| `a_second_dismissal_is_unavailable` | Timed out before dismissal. The reporting message was missing. | Timed out before dismissal. The reporting message was missing. |
| `the_color_examples_name_each_color_except_gray` | The observer returned an empty list. The assertion expected eighteen labels. | The observer returned an empty list. The assertion expected eighteen labels. |

Alert failed while waiting for `alert-reporting-message`. The initial count and size changes remain unverified on Linux.
The Tag result confirms the list assertion ran on the native host in both modes.
The desktop worker saved the results on Dark Tower at `~/EweStore/foundation_ui/desktop-observer.6pmhP3/integrated-cases.log`.
See lines 161 to 173 and 292 to 317.
