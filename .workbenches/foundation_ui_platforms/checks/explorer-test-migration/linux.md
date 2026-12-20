# Explorer simulated desktop on Linux

Dark Tower runs x86-64 Linux. The test uses Rust nightly from 20 September 2026 and the `uat` profile.

The source fixture uses `git archive` at `d1a18d521aa145b61e02753055bfdf7fa74fdaaa` and the clean Mac test tree.
The 256-bit Secure Hash Algorithm (SHA-256) calculates a checksum for each file.
All 231 test file paths and checksums match between the restored Mac checkout and the Linux fixture.

## Commands

Build on Dark Tower in the source fixture. The fixture links `target` to `~/Dev/ewe_platform/target`.

```bash
~/.cargo/bin/rustup run nightly-2026-09-20 cargo test \
  --locked --profile uat -j 4 -p component_explorer \
  --test desktop_headless --features desktop-headless-acceptance --no-run
```

Use the executable path that Cargo prints. Run each component in a separate process with one test thread.
Set `component` to `stepper`, `toggle`, `radio`, `checkbox`, `tabs`, or `slider`.

```bash
filters=("${component}::" "${component}_integration::" "${component}_review::")
"$binary" "${filters[@]}" --list
"$binary" "${filters[@]}" --test-threads=1
```

## Initial discovery and results

| Component | Local | In-process Server | Renderer | Original | Total | Passed | Failed |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Stepper | 29 | 29 | 2 | 2 | 62 | 62 | 0 |
| Toggle | 38 | 38 | 1 | 3 | 80 | 80 | 0 |
| Radio | 26 | 26 | 2 | 5 | 59 | 59 | 0 |
| Checkbox | 35 | 35 | 3 | 6 | 79 | 79 | 0 |
| Tabs | 121 | 121 | 5 | 10 | 257 | 256 | 1 |
| Slider | 49 | 49 | 4 | 6 | 108 | 80 | 28 |
| Total | 298 | 298 | 17 | 32 | 645 | 616 | 29 |

The first build rejects Mac metadata files in the test archive. The build passes after removal of those files from the fixture.

- Slider passes 80 cases. All 28 failures occur in the setup step that reads whether the channels are locked.
- The Slider setup observes `Some(false)` and expects `Some(true)`. This affects 14 scenarios per delivery mode.
- The six original Slider cases and four Slider renderer cases pass.
- The Tabs keyboard selection renderer test observes `Some(false)` and expects `Some(true)` for the underline style.
- All 32 original tests pass.

Tabs uses the 121 in-process Server results from the first process and all 136 results from the second process.
The first process stops after all 121 Server cases pass. The second process runs this command.

```bash
"$binary" 'tabs::desktop::desktop_local::' 'tabs_integration::' 'tabs_review::' --test-threads=1
```

## Revised discovery and selected rerun

The revised fixture uses the same base revision and the updated Mac test tree. All 231 archived test files match on Linux.
The revised archive SHA-256 is `fb5e8d0f57f50bed2d983ef75ea5740a61c1a149a9fa3f1b0c05289e9955adb2`.
Run the same build command with `-j 3`. Use `"$binary" --list` to discover the complete harness.

| Component | Local | In-process Server | Renderer | Original | Revised cases selected |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stepper | 29 | 29 | 2 | 2 | 60 |
| Toggle | 39 | 39 | 1 | 3 | 4 |
| Radio | 30 | 30 | 2 | 5 | 62 |
| Checkbox | 47 | 47 | 3 | 6 | 97 |
| Tabs | 121 | 121 | 5 | 10 | 59 |
| Slider | 53 | 53 | 4 | 6 | 110 |
| Total | 319 | 319 | 17 | 32 | 392 |

All 392 selected cases pass. The selected cases include 28 Slider cases that failed in the initial run.

Run the following filter calls with `--list` to check selection. Run them with `--test-threads=1` to execute the cases.
Use one process per filter call. At most four revised processes run at the same time.

```bash
for component in stepper radio checkbox; do
  "$binary" "${component}::" "${component}_integration::" --test-threads=1
done
"$binary" 'slider::desktop::desktop_local::' 'slider_integration::' --test-threads=1
"$binary" 'slider::desktop::desktop_in_process_server::' --test-threads=1

toggle_cases=()
tabs_cases=()
tabs_spec=backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/tabs/spec.rs
mapfile -t tabs_scenarios < <(
  sed -n '/add_appends_and_selects_tab_three/,/reset_removes_added_tab_and_selects_tab_zero/p;
          /left_to_right_drag_to_self_keeps_order/,/close_others_keeps_only_the_invoked_tab/p' \
    "$tabs_spec" | awk '/=>/ {print $1}'
)
for mode in desktop_local desktop_in_process_server; do
  for scenario in space_on_month space_on_month_after_spacious; do
    toggle_cases+=("toggle::desktop::$mode::$scenario")
  done
  for scenario in "${tabs_scenarios[@]}"; do
    tabs_cases+=("tabs::desktop::$mode::$scenario")
  done
done
tabs_cases+=(
  tabs_integration::tabs_rows_expose_tab_list_and_keyboard_selection
  tabs_integration::tabs_more_restores_mail_in_the_accessibility_tree
  tabs_integration::tabs_dynamic_scroll_keeps_each_tab_on_the_same_line
)
"$binary" "${toggle_cases[@]}" --exact --test-threads=1
"$binary" "${tabs_cases[@]}" --exact --test-threads=1
```

## Controlled checks

The run uses temporary scripts to apply one controlled error per case in a separate fixture.
The resulting 231 test files match the Mac fault archive with SHA-256
`9a39e2f78853383fea9050e488877191d4e69bed9800f6eea0e84d14eaa0a43c`.
The expected label file has SHA-256 `67720dc798beaef406d59525d0ff5923a39efa322d85ad9124955097fef5a8a9`.

To repeat the run, copy the revised test tree and use the fault recipes in each migration record.
Change one observation after the action. Keep the setup and the other observations for that case.

| Component | Examples of controlled errors |
| --- | --- |
| [Stepper](stepper.md) | Change the current, disabled or selected flag. Give the renderer an incorrect position or marker size. |
| [Toggle](toggle.md) | Change the pressed value, summary or selected size. Use the previous Preview height after a size change. |
| [Radio](radio.md) | Remove the observed focus or accessible name. Give the renderer an incorrect indicator diameter. |
| [Checkbox](checkbox.md) | Change the value or accessible state. Remove a link request or change its destination. |
| [Tabs](tabs.md) | Change selection, visibility, focus or order. Give the renderer a wrong label, width comparison or alignment. |
| [Slider](slider.md) | Change the thumb readout, focus result or label. Give the renderer an incorrect track dimension or role. |

Build with the same revised build command. Compare the full clean and fault test discovery lists.
Use each component's acceptance and integration prefixes to select the exact test names in each process.
Use separate processes for Tabs Local and Tabs in-process Server with renderer checks.
Run at most five processes at once.

```bash
"$binary" --exact --test-threads=1 "${selected[@]}"
```

Each process must exit with status 101. Each selected case must fail and print its expected assertion label.

| Component | Failures at the intended assertion |
| --- | ---: |
| Stepper | 60 of 60 |
| Toggle | 79 of 79 |
| Radio | 62 of 62 |
| Checkbox | 97 of 97 |
| Tabs | 247 of 247 |
| Slider | 110 of 110 |
| Total | 655 of 655 |

The linker initially cannot open its output path in the shared target. The same build command succeeds on retry.

## Final Tabs renderer check

Overlay only `integration/panels/tabs_simulated_desktop.rs` on the revised test tree.
The file has SHA-256 `f077a368f2b0c1069c07b82531c82ec6947a88d32c1dbcbf803254ab24020e0b`.
The case now clicks the first tab after each row and checks that the tab becomes selected.

Build with the same command and use `-j 2`. Repeat the build after you apply the renderer fault.
In the controlled run, replace the `accessible_selection(&host, &label)` call with the following code.

```rust
if row == "underline" {
    accessible_selection(&host, &format!("Wrong {label}"));
} else {
    accessible_selection(&host, &label);
}
```

```bash
"$binary" --exact tabs_integration::tabs_rows_expose_tab_list_and_keyboard_selection --test-threads=1
```

The clean case passes. The controlled case exits with status 101 and prints `Announce the selected Wrong Profile tab`.

The run removes its temporary source fixtures, scripts and local archives after verification. The Linux logs and checksum manifests remain.

## Linux Alert verification on 20 December 2026

The isolated Kiri container uses X11 and a virtual display. The test keeps the normal application window and the original time limits.

1. Open the local or signed Explorer application.
2. Type Alert in the component search field.
3. Open the visible Alert button in the sidebar.
4. Read the first sections. Scroll to Banner and Custom icon.
5. Check the five banner colors. Dismiss the reporting message.
6. Verify that the desktop update stays visible and the reporting message stays closed.

[Story 75](../../stories/75-alert/features/03-story.md) requires scrolling.
The original driver reads visible controls at one scroll position. The reporting message starts below that view.
The new driver uses the position of the Size control to compare measurements across views.
The browser footer checks remain separate.

| Check | Result |
| --- | --- |
| Open the four sections | Local and signed Server pass |
| Compare the five banner strips | Local and signed Server pass |
| Dismiss only reporting and keep it closed | Local and signed Server pass |
| Read bounds and text, select a window and recover from a failed lookup | Four inspection tests pass |

The six Alert cases take 131.88 seconds. The four inspection cases take 14.47 seconds.
This run excludes Wayland and the other 120 desktop cases. It does not test duplicate names.
