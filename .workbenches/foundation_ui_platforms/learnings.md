# Findings

## Wave M2 Parity, Mobile PropId.DRAWING, and Visuals Suite on 28 December 2026 (11:23 +01:00)

- **Mobile `PropId.DRAWING` columnar decoding**: Decoding `PropId.DRAWING` in both iOS (`Columnar.swift`, `NodeStore.swift`, `Operations.swift`) and Android (`Columns.kt`, `FrameApplier.kt`, `SubscriptionFrames.kt`) lets mobile clients render portable drawing commands from the shared wire protocol.
- **Dedicated `tests/visuals/` suite with ignored `.scans/`**: Keeping golden references under `tests/visuals/references/` and ignoring `**/.scans/` in `.gitignore` separates versioned baselines from local comparison runs.
- **Aligning `"Sync in progress"` tests across suites**: Updating `tests/integration/panels/overlays.rs` and `tests/acceptance/workflows/owned_outcomes/spec.rs` keeps integration and workflow assertions synchronized with the closeable `"Sync in progress"` alert dialog.

## Wave M1 Web, iOS, and Android Parity and Sync Dialog Close on 28 December 2026 (09:39 +01:00)

- **Horizontal `Attachment` strip (`axis="horizontal"`)**: Setting `axis="horizontal"` on the `Attachment` scroll container in `attachment_gallery.rs` keeps attachment chips scrolling horizontally across Web, iOS, Android, and Desktop (`110/110` pass).
- **`"Sync in progress"` dialog dismissal**: Ensuring the `"Sync in progress"` alert dialog wires its close action in `alert_dialog_examples.rs` passes all `86/86` `AlertDialog` checks without leaving a stuck modal.
- **Wave `M1` parity verification across all three non-desktop platforms**: Running `testServerWaveM1ParityAudit` (`70/70` iOS), `:core` (`25/25`) and `:ui` (`19/19`) on Android, and `web_visual` on Web verifies shared theme tokens and controls across all platforms.

## Cross-Platform Galleries, Mobile Theme Switchers, and Interaction Parity on 28 December 2026 (08:31 +01:00)

- **Unlocking desktop-gated galleries across all four platforms**: Removing desktop-only gates in `button.rs`, `checkbox.rs`, `collections.rs`, `messages.rs`, `overlays.rs`, `navigation_samples.rs`, and `settings_samples.rs` exposes the full Component Explorer (`Explorer`) galleries on Web, iOS, Android, and Desktop from one shared server.
- **Native and `GPUIKit` mobile theme switchers**: Adding `Apple iOS`/`GPUIKit` switching on iOS and `Material`/`GPUIKit` switching on Android lets reviewers compare native platform chrome against `GPUIKit` tokens live on the same `77`-action wire tree.
- **Systemic mobile overlay and alert interactions**: Wiring `AlertDialog`, `Alert`, compact menus, and `SearchInput` in `EweUI` (iOS) and `ewe.ui.compose` (Android) removes dead taps across all `77` Explorer actions.

## iOS Reconnect, Full-Width SearchInput, and Mobile Accordion Polish on 28 December 2026 (07:11 +01:00)

- **iOS server reconnect and full-width `SearchInput`**: Handling reconnect state in `App.swift` and `ServerScreen.swift` keeps live iOS sessions attached across restarts, while `Screen.swift` and `Theme.swift` give `SearchInput` full horizontal width and clean `Accordion` padding.
- **Android `Accordion` padding, icons, and toolbar**: Aligning `Accordion` row padding, icon bounds, and toolbar layout in `EweScreen.kt` removes cramped spacing on Android.

## Mobile Button Content, Accordion, Icons, and Android Scroll Fixes on 28 December 2026 (07:01 +01:00)

- **Mobile `.button-with-content`, `Accordion`, icon, and scroll fixes**: Updating `EweScreen.kt` on Android and `Screen.swift`, `Theme.swift`, and `ControlViews.swift` on iOS resolves button content wrapping, `Accordion` alignment, icon rendering, select behavior, and Android scroll handling.
- **Panel-gating audit for future mobile full-gallery parity**: Seven panel groups still gate desktop-only gallery content and need mobile full-gallery parity follow-up: `Button`, `Checkbox`, `Collections`, `Messages`, `Overlays`, `Settings`, and Web `Collapsible`.

## Web Light Mode, Attachment Gallery, and Mobile A-Z Explorer Polish on 28 December 2026 (06:44 +01:00)

- **Consistent mobile A-Z catalog sorting and back navigation**: Sorting mobile catalog items alphabetically in `catalog.rs` and wiring platform-native back chrome (`< Components` on iOS, single `←` `TopAppBar` on Android) aligns mobile Explorer navigation with each operating system.
- **Button wrapping and proportions on mobile**: Constraining button label wrapping and horizontal alignment in `ContainerViews.swift`, `Theme.swift`, and `EweScreen.kt` keeps compact mobile action bars readable without clipping.
- **Web Light mode and `Attachment` visual parity**: Aligning Light mode Cascading Style Sheets (`CSS`) tokens in `web/theme_css.rs`, `web/shell.css`, and `web/explorer.css` alongside `panels/messages.rs` keeps `web_visual` Light and Dark captures consistent.

## Linux X11 Desktop CI Pass and Remaining Catalog and Chart Fixes on 28 December 2026 (06:08 +01:00)

- **Phone-width header overflow in `.gallery-tools`**: At `390px` viewport width, `.gallery-tools` overflows the Web shell header unless `web/shell.css` constrains and wraps toolbar items cleanly.
- **Linux X11 desktop and mobile Continuous Integration (`CI`) baseline**: `Desktop tests (Linux x11)` (`132/132` `controls_spec`, `15/15` `foundation_ui_native`, `desktop_acceptance`), `ewe_mobile_ios`, and `Native UI packages / android-examples` all pass on Pull Request (`PR`) `#3041`.
- **Chart caption floor in headless desktop tests**: Aligning the caption floor check at `chart/dsl/captions.rs:233` closes the final failure in `Desktop headless tests`.

## Linux Desktop CI Fixes, Theme Path Resolution, and Chart Parity on 28 December 2026 (04:27 +01:00)

- **Resolve shared theme paths via `CARGO_MANIFEST_DIR` ancestors**: Hard-coded relative paths in `component_explorer/application/build.rs` fail when builds run outside the expected working directory. Walking `CARGO_MANIFEST_DIR` ancestors keeps `native-theme.json` discovery reliable.
- **Bind `AccessibleAction::Click` on desktop buttons**: Accessibility drivers dispatch `AccessibleAction::Click` directly to focusable buttons. Register `.on_a11y_action(AccessibleAction::Click, ...)` alongside `.on_click(...)` in `desktop/host/button.rs` for submit, addon, and tap handlers.
- **Per-character Select search and viewport checks on Linux desktop**: Typing search strings one character at a time and skipping off-window query clicks prevents dropped input and timeouts in `select/infra/drivers/desktop.rs`.

## Web, iOS, Android Explorer Parity and Linux CI Fixes on 28 December 2026 (02:30 +01:00)

- **Headless Scalable Vector Graphics (`SVG`) and image caching (`4.26x` speedup)**: Caching decoded assets in `SyncImageCache` and `read_svg_bytes` under `backends/foundation_ui_native/src/desktop/host/` cuts headless desktop test runtime by `4.26x`.
- **Linux Continuous Integration (`CI`) timeout and test parity**: Setting `timeout-minutes: 90` on `desktop-headless-linux` and `desktop-linux` prevents premature aborts. Updating `server_sessions.rs` for `MOBILE_VOCABULARY_VERSION = 17` and aligning Avatar, Badge, Attachment, Alert, Tooltip, and Select drivers restores `100%` passing suites (`109/109`, `196/196`, `74/74`).
- **Cross-platform Component Explorer (`Explorer`) parity**: Mounting `gallery-shell` on `MountSurface::Web` and aligning iOS SwiftUI (`EweUI`) and Android Jetpack Compose (`EweHost`, `EweScreen`, `EweTheme`) keeps Explorer shell navigation and styling consistent across platforms.

## Mobile Vocabulary Version 17 and Full Web Acceptance on 28 December 2026 (00:06 +01:00)

- **MacOS `wasm-ld` bypasses `rust-lld` System Integrity Protection (`SIP`) failure**: Rebuilding the standalone WebAssembly (`WASM`) bundle (`web/dist/`) on macOS with `CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_LINKER=/opt/homebrew/bin/wasm-ld` avoids the `@rpath/libLLVM.dylib` failure in `rust-lld`. This rebuild closes `browser::media::web_build_includes_each_shared_media_file` and brings `acceptance -- browser:: interrupt::` to `38 / 38` passing (`web_visual` `5 / 5`).
- **Mobile vocabulary version sync (`MOBILE_VOCABULARY_VERSION = 17`)**: Raising `MOBILE_VOCABULARY_VERSION` from `15` to `17` in `backends/foundation_ui_wire/src/vocab/version.rs` aligns wire negotiation with `NodeKind` `28..36` and `PropId::SLIDER_SCALE`. `foundation_ui_wire` passes `109 / 109` tests and strict Clippy with `0` warnings.

## Web, iOS, and Android Wave P0, P1, and P2 Parity on 27 December 2026 (23:53 +01:00)

- **Web Cascading Style Sheets (`CSS`) generation and Explorer click parity**: Generating `CSS` from `NATIVE_THEME_JSON` at build time produces `2,857` classes (`1,401` `kit-*` classes) for Chromium visual checks. Web hosts emit `"click"` events, so `27` Component Explorer (`Explorer`) panel handlers must match both `"click"` and `"tap"`.
- **Web distribution (`web/dist/`) linker boundary**: Rebuilding `web/dist/` on macOS fails without Linux `rust-lld`. Run `web/dist/` rebuilds on Linux to close the remaining `1` of `38` `acceptance -- browser:: interrupt::` check.
- **iOS wire version and `SheetDraft` state**: Syncing Swift FlatBuffers to `eweWireVocabularyVersion = 18` and fixing `SheetDraft` in `ContainerViews.swift` passes `57/57` Swift Package Manager (`SwiftPM`) tests and `69/69` `iPhone 18 Pro` simulator tests. Live native-core sessions still require bumping `MOBILE_VOCABULARY_VERSION` (`15` to `18`) and rebuilding `EweCoreFFI.xcframework`.
- **Android Material 3 sliders, borders, and native library**: Wiring `SliderState` and `RangeSliderState` removes Compose warnings. `Modifier.eweBorder` enables per-edge and dashed borders on Android 15 Android Virtual Device (`AVD`) `ewe_inspect_avd`. The `3` Vulkan native-library tests require cross-compiling `libfoundation_ui_native.so` (`arm64-v8a`).

## Desktop GPUI Phase Closeout on 27 December 2026 (22:34 +01:00)

- **Build-time theme compilation (`CompiledNativeTheme`)**: Compiling theme rules in `foundation_theme_build` with `CalcOp` and `ThemeEvalContext` achieves `4.8` nanosecond (`ns`) lookups verified by Criterion benchmarks.
- **Profile optimization and parallel Continuous Integration (`CI`)**: Applying `uat` optimization across six crates cuts test runtime by `50%` to `62%`. Splitting `desktop-headless-linux` and `desktop-linux` (`x11` and `wayland`) keeps `CI` runs parallel.
- **Idle Central Processing Unit (`CPU`) vs Resident Set Size (`RSS`) (`#2971`)**: Gating idle redraw work drops desktop idle `CPU` from `99%` to `0.14%`. Gallery virtualization remains separate to lower `RSS` memory use.
- **Permanent control-alignment guards**: Fixing layout alignment in `button.rs` and `text_input.rs` and locking four regression tests in `desktop_control_alignment_tests` prevents drift across galleries.
- **Native macOS integrations and owner exceptions**: True macOS `NSMenu` (`NativeMenu`), macOS overlay `Scrollbar`, `NativePicker`, System Notifications (`Picker`), and `60` Frames Per Second (`FPS`) `Speech` waveforms require platform-native host hooks. `Avatar` and `Badge` portrait rendering uses an owner-approved exception.
- **Cross-platform handoff**: With Desktop GPUI complete, the next phase targets Web (WebAssembly (`WASM`) and browser), iOS (`mobile/ios`), and Android (`mobile/android`) through Wave `P0`, Wave `P1`, and Wave `P2`.

## Wave 10 Native Renderer Fixes and Golden Audit on 26 December 2026 (06:40 +01:00)

- **OpenType `tabular-nums` (`tnum`) via GPUI `FontFeatures` (`style.rs`)**: Passing `FontFeatureTag::expect_valid(*b"tnum")` with value `1` aligns fixed-width numerals across `38-date-picker` (`0.994` Structural Similarity Index Measure (`SSIM`), `1.0%` Pixel Difference Percentage (`DiffPct`)) and `37-calendar` (`2.9%` Light, `3.0%` Dark).
- **Sub-pixel checkbox offset without row growth (`checkbox.rs`)**: Applying `.top(px(1.))` after `.mt(px((line - side) * 0.5))` aligns the checkbox square with the text baseline without expanding row height.
- **Horizontal no-wrap clipping in `Textarea` (`text_input.rs`)**: Using `min_w_full()`, `whitespace_nowrap()`, `overflow_x_scroll()`, and `restrict_scroll_to_axis()` on `textarea-no-wrap` stops unwanted wrapping and reduces `29-textarea` from `7.6%` to `6.8%` `DiffPct`.
- **Post-Wave-10 visual progress (`golden-audit-wave10.md`)**: `48 / 83` Light stories now sit under `3.0%` `DiffPct` with zero strict-pass regressions and zero Dark regressions. `52-accordion` (`6.5%` to `2.3%`), `86-progress` (`3.3%` to `1.9%`), `08-radio` (`2.5%` to `1.7%`), `10-switch` (`5.9%` to `5.0%`), and `59-list` (`5.9%` to `5.2%`) improve alongside `37-calendar`.

## Wave 9 Closed-Loop Visual Polish and Renderer Limits on 26 December 2026 (06:18 +01:00)

- **Closed-loop visual polish gains**: Closed-loop iteration improves `14-pagination` (`1.2%` to `1.0%`) and `17-command` (`1.2%` to `1.1%`, `0.994` Structural Similarity Index Measure (`SSIM`)). It also improves `47-label` (`0.989` to `0.992` `SSIM`), `82-message` Dark (`1.4%` to `1.3%`, `0.995` `SSIM`), and `15-select`. All `9` checked passing captures stay passing with zero regressions.
- **Native renderer anti-aliasing and font limits**: Stories between `1.0%` and `1.3%` Pixel Difference Percentage (`DiffPct`) (`0.992` to `0.997` `SSIM`) hit five renderer limits. Those limits block the final `0.1%` to `0.3%` difference. CoreText and Joint Photographic Experts Group (`JPEG`) compression create a sub-pixel Anti-Aliasing (`AA`) floor across glyph edges. The renderer also lacks OpenType `tabular-nums` feature support for fixed-width numerals.
- **Checkbox, vector, and image resampling limits**: `07-checkbox` shows a `1`-pixel (`1px`) vertical baseline offset in the native renderer. Scalable Vector Graphics (`SVG`) rasterization for `sdk.svg` diverges slightly from the golden output. Avatar downscale resampling also adds small edge differences against the reference image.

## Wave 8 Visual Parity, Explorer Integration Fixes, and Golden Audit on 26 December 2026 (05:40 +01:00)

- **Closed-loop heatmap iteration (`EWE_VISUAL_FILTER`)**: Single-pass blind theme edits stall around `1.0%` to `2.0%` Pixel Difference Percentage (`DiffPct`). Run closed-loop `EWE_VISUAL_FILTER` iterations against live heatmaps to cross below `1.00%` reliably.
- **Named control replacement in `visuals.rs`**: Replacing only individual button attributes omits newly enabled `ewe:on:tap` handlers on `visual-previous`. Replace the `visual-controls` container with `replace_named` when enabled states change.
- **Unique nested calendar identifiers in `date_picker.rs`**: Reusing the outer field identifier on the inner calendar causes duplicate element names during `birthday_selects_year_2000_day`. Suffix the inner calendar with `{name}-calendar-picker`.

## Wave 7 Visual Parity and Golden Audit on 26 December 2026 (04:38 +01:00)

- **Shorthand specificity ordering in `desktop/style.rs`**: Unsorted map iteration in `apply` lets shorthand `padding`, `margin`, `border-width`, and `border-radius` overwrite axis and directional overrides. Sorting properties by `property_specificity` (`0` base, `1` responsive, `2` axis, `3` directional) keeps specific overrides active.
- **Panel-specific theme classes isolate fixes**: Using dedicated classes such as `sheet-options-trigger` and `popover-default-body` instead of shared classes prevents regressions on `12-rating`. `12-rating` recovers from `2.5%` to `0.6%` Pixel Difference Percentage (`DiffPct`) and `0.997` Structural Similarity Index Measure (`SSIM`).
- **Remaining theme regressions after Wave 7 (`golden-audit-wave7.md`)**: Shared class edits in `native-theme.json` raise `DiffPct` on `107-theme-colors` (`+12.0` Percentage Points (`pp`)), `106-tag` (`+2.4 pp`), `60-virtual-list` (`+1.1 pp`), and `85-popover` (`+0.7 pp`). Isolate those classes in the next wave.

## Wave 6 Visual Parity and Golden Audit on 26 December 2026 (04:00 +01:00)

- **Shared class regressions**: Edits to shared classes (`kit-alert-trigger`, `input-gallery-*`, and `accordion-*`) cause regressions across unrelated stories. `12-rating` increases from `0.6%` to `2.5%` Pixel Difference Percentage (`DiffPct`). `15-select`, `52-accordion`, `57-group-box`, and `102-chart` also regress. Wave 7 isolates those changes with panel-specific classes in `native-theme.json`.
- **Unchecked desktop `Switch` and `Toggle` `SVG` icons**: Updating `switch_visuals` in `backends/foundation_ui_native/src/desktop/host.rs` aligns inactive tracks to `#e5e5e5` and `#262626`. Allowing `IMAGE` and `DRAWING_SURFACE` children under `NodeKind::TOGGLE_BUTTON` in `backends/foundation_ui_native/src/desktop/view.rs` enables `render_toggle` to paint Scalable Vector Graphics (`SVG`) icons in `05-toggle`.
- **Dialog strict pass in Light and Dark (`#2986`)**: Theme and overlay spacing updates bring `79-dialog` to `0.992` Structural Similarity Index Measure (`SSIM`) (`< 1.00%` `DiffPct`) in Light and `0.993` `SSIM` (`0.9%` `DiffPct`) in Dark.

## Wave 5 Visual Parity and Golden Audit on 26 December 2026 (03:35 +01:00)

- **Toggle icon slot (`Toggle::with_icon`)**: `Toggle` in `backends/foundation_ui/src/components/choices.rs` needs an optional Scalable Vector Graphics (`SVG`) icon child so icon-only toggles match GPUI Kit (`gpui-kit`) without text fallbacks.
- **Explicit spinner `SVG` in `Attachment`**: `AttachmentIcons::from_root` requires an explicit `/explorer-media/loader.svg` spinner path in `attachment_gallery.rs` so loading attachments render the animated vector glyph.
- **Neutral `Slider` and `Marker` theme colors**: Hard-coded blue slider tracks and blue marker separators inflate Pixel Difference Percentage (`DiffPct`). Read `accent-color`, `kit-slider-neutral`, `border-color`, and `marker-line` styles in `slider.rs` and `decorations.rs` to match neutral `gpui-kit` palettes.
- **Vector fold chevrons in `Editor` and `EditorDiff`**: Text arrow glyphs shift metrics across fonts. Paint vector `fold_chevron` paths in `code_editor.rs` and `comparison.rs` for stable fold gutter alignment.
- **Matched `Switch` off-state tracks**: Align `SwitchView` inactive track fills in `backends/foundation_ui/src/gpui/switch.rs` with neutral light (`#E5E5E5`) and dark (`#262626`) token values.

## Wave 4 Visual Parity and Golden Audit on 26 December 2026 (03:05 +01:00)

- **Skip removed `Welcome` story in `load_targets`**: Pull request `#3040` removes `Welcome` from the Component Explorer (`Explorer`) sidebar. Skip `98-welcome` inside `load_targets` in `desktop_visual_compare.rs` so unfiltered visual runs complete all `83` stories without rejecting `gallery-side-Welcome`.
- **Align `CalendarToday` to the golden reference date**: `desktop_visual_compare.rs` must store `2026-12-15` in `CalendarToday` so calendar and date-picker captures match the golden GPUI Kit (`gpui-kit`) baseline.
- **Render context menus as popups in `theme_colors_gallery.rs`**: Calling `.render(true)` renders context menus inline inside the tree layout. Use `.render_popup()` and `ctx.platform()` so `107-theme-colors` keeps clean tree spacing and drops Pixel Difference Percentage (`DiffPct`) from `18.6%` to `6.3%`.
- **Full `gpui-kit` layout parity for `86-progress`**: Matching the GPUI Kit (`gpui-kit`) upload toolbar menus, separators, and spacing in `overlays.rs` lowers `86-progress` `DiffPct` from `56.3%` to `4.4%`.
- **Check both Structural Similarity Index Measure (`SSIM`) and `DiffPct` (`90-spinner`, `23-native-menu`)**: Tightening spinner sizing and native menu spacing lifts `90-spinner` to `0.992` `SSIM` (`0.8%` `DiffPct`) and `23-native-menu` to `0.993` `SSIM` (`0.8%` `DiffPct`).

## Wave 3 Visual Polish, Explorer Tests, and Continuous Integration Unblockers on 26 December 2026 (02:24 +01:00)

- **Pure white stage and compact borders (`W3-A`, `W3-B`, `b52513bb`)**: Removing stage tint and adding unchecked checkbox borders and 4-pixel badge dots lowers pixel difference below `1.0%` on four more stories.
- **Explorer test parity (`W3-C`)**: Stacked sidebar navigation and updated story panels require matching updates across 30 `component_explorer` integration and acceptance test files.
- **Nested lockfiles and mobile fixture parity (`ec6d507c`)**: Workspace dependency updates require syncing all 31 nested `Cargo.lock` files so `foundation_ci -- check-lockfiles` passes `46 / 46`. Native presentation schema changes also require updated `.bin` and `.expected.json` fixtures in both `mobile/android/` and `mobile/ios/`.

## Wave 2 Parity, Telemetry, and Continuous Integration Fixes on 25 December 2026 (23:22 +01:00)

- **Separate `rusqlite` feature in `foundation_db`**: Running `--all-features` on `foundation_db` mixes `rusqlite` and `turso` SQLite symbols. Add `separate-features = ["rusqlite"]` under `[packages.foundation_db]` in `ci/packages.toml` so CI tests each backend cleanly.
- **Avoid `js-wasmbindgen` on native CI profiles**: Enabling `wasm-fetch`, `wasm-bindgen-http`, or `js-foundation-wasm` together with native tests turns `foundation_nostd::CondVar` into a native spin loop. Keep native `runs` and `clippy-runs` separate from WebAssembly (`WASM`) event loop features in `ci/packages.toml`.
- **Windows OpenSSL and browser JSON-RPC timing**: GitHub Windows runners lack `OPENSSL_DIR` and `vcpkg`, so `foundation_http` `windows-runs` must omit `ssl-openssl`. On Windows, `foundation_browser` `RpcEngineConfig` needs a `5ms` `read_timeout` because the transport drains queued commands between socket reads.
- **Chromium background timer throttling in `browser_turso`**: Background browser tabs throttle idle cursor timers under default headless flags. Pass `--disable-background-timer-throttling`, `--disable-renderer-backgrounding`, and `--disable-backgrounding-occluded-windows` in `chromium_config`.
- **UI Todo browser test synchronization (`ui_todo`)**: Wait for both `#open-count` and the updated delete button count before querying the second row, and wait for `window.lastGameTick` to match `window.gameTestTime` before asserting canvas visibility.
- **Monotonic clock injection in telemetry (`#3003`, `#3039`)**: Use `foundation_context::MonotonicClock` behind an injectable `MetricsClock` trait in `backends/foundation_ui_native/src/desktop/telemetry.rs` so `test_check_time_sources.py` passes `10/10`.

## Wave 0, Wave 1, Font Pipeline, Native Notifications, Sidebar, and Continuous Integration Fixes on 25 December 2026 (22:26 +01:00)

- **Sidebar theme class merge (`#3040`)**: Separate theme patch files such as `w0-e-sidebar.json` do not load at runtime until merged into `native-theme.json`. Merge patch classes directly into `native-theme.json` and remove the temporary patch directory before verification.
- **Dual hover listener panic**: Attaching two `on_hover` listeners to one GPUI `div` panics during render (`77-attachment`). Combine hover state in a single listener inside `backends/foundation_ui_native/src/desktop/host/interactive.rs`.
- **Stage canvas tint in migrated stories**: Migrated Kit stories (`79-dialog`, `85-popover`, `31-number-input`, `38-date-picker`, `28-input`) keep high Pixel Difference Percentage (`DiffPct`) when the outer stage background stays tinted instead of pure white `#FFFFFF`.
- **Optional `gpui::PlatformTextSystem` (`#3026`)**: Keep platform text system hooks optional behind clean traits so deterministic headless tests run without system font side effects.
- **Native operating system (`OS`) notifications (`#3006`)**: Keep `SystemOnly` permission and delivery behind injectable traits so unit tests verify all states without OS dialogs.
- **Continuous Integration (`CI`) crate separation**: Moving browser-specific acceptance tests from `foundation_inspect` into `foundation_browser` removes circular or heavy browser dependencies during `foundation_inspect` CI runs.

## Monthly lines and areas on 21 December 2026

The old gallery drew three weekdays for seven different metrics. The input file already contained the twelve months.
A scale that starts at the lowest sample exaggerates small differences. Start the monthly scales at zero.
December grows from 41,000 to 61,500. Compute the 50% change before rounding the amounts for display.
The full year grows from 424,500 to 582,300. Keep the annual 37.2% separate from the monthly reading.

## Chart prices on 21 December 2026, issue #2804

The price chart needs 312 observed points but 391 positions. Use 311 intervals from the 390 available intervals.
Move the area baseline to 146.725. Keep the guide values in their original units.
The last daily chart changes the label interval. Changing the plot margin also moves the wicks.
Issue #2850 prevents a rectangle from entering the pie check when the path has no sweep.
The first tooltip showed no price before this fix.
Compare wick centers as fractions of the plot width. The raw distances depend on panel width.

## Chart pointer correction on 21 December 2026

A tooltip does not imply a circular sector. Require a nonzero arc before using a sector for pointer input.

## Chart solid bars on 21 December 2026

The signed visits example belongs to the preview. Card 11 uses the same five categories as the regional ring.
Compare exact values in the guide and compact labels separately. A rounded value cannot verify the underlying quantity.

## Check the source of each image

The Badge results link to desktop observations. Counting each observation as a Kit reference produces incorrect errors.
Use the owning story and the resolved file path to identify desktop evidence.
Check the eleven Alert Dialog reference images against their recorded dimensions and file contents.

## Explorer media inputs on 21 December 2026, issue #2818

Issue #2849. The desktop list alone does not publish browser resources. Compare the staged bytes against the active source list.


Cargo can reuse a build program that contains the media names from a different source directory.
The older export then requested `trending-down.svg` from Chart. Its list did not include this image.
A compiled directory name hid the fault. Cargo succeeded but read the previous export.
A newer cached program can still run before Cargo reads a revised build script with an older timestamp.
The new script path separates this program from the previous one.
Read the list when the build program runs. Track the list and the shell working directory.
Compare every source path and byte after switching directories. A successful build alone cannot prove the match.

## Collapsible desktop on 21 December 2026

The old gallery count stopped at closing Profile. The next scenario also restores it with the child folder open.
The preview and the detail use different controls. Address Workspace through the preview before opening the order example.
A card can exist outside the viewport. Reveal the control and check its center before sending pointer input.

## DescriptionList action steps on 21 December 2026

Finding a later action can conceal an earlier result with no action.
Check each scenario from start to finish. Require an action after setup and before each group of results.
Read the file preview in a separate action. Opening the detail replaces the preview.

## DescriptionList on 21 December 2026

A file preview can pass ordering checks while the detail shows the wrong content. Open the visible card and check both views.
Use platform text metrics for the [measured layout](stories/50-description-list/checks/04-acceptance/visuals.md). The Repository label sits below the Category label.
The theme can specify the correct color while the host still paints blue. Check the rendered underline and the destination separately.
Measure geometry in the driver. Keep expected positions and tolerances in the outcome steps.

## Checkbox desktop on 21 December 2026

Issue #2849. The branch adds one icon. Its browser registration and the four shared entries have separate patches.


Issue #2843 includes the signed example. Reading the first selection is a separate action after setup.
Check every phase in order. A later setup step can hide a new action and its result.

The mock font wrapped the help text and added 15 points to the final frame.
The platform text system reproduced the expected 180 points.
Check the Settings return in the preview because the gallery uses a different file group.
Keep signed actions and catalog selectors in drivers. Compare the saved values in separate steps.

## Clipboard desktop on 21 December 2026

Issue #2849. The branch adds one icon. Its browser registration and the four shared entries have separate patches.


Issue #2843 exposed twelve out-of-order examples. Checking only the names of the steps missed seven absent phases and five misplaced steps.

A property refresh cannot add a notification child. Mount the notice first, then refresh its visibility and text.
The clipboard reader combined an empty text entry and a missing entry. Read the typed string to distinguish these results.
Count copy requests separately from writes. The rejecting fixture sends one request and writes nothing.
Issue 2841 separates empty text from a missing clipboard entry.
Issue 2842 concerns accessibility snapshots. Each snapshot uses a new clock.
Transfer the remaining notification time to that clock. Never restart the timer on the active display.
The application preview and gallery use separate value providers. Preserve spaces and accents in both.

## Chart geometry review on 21 December 2026

A visible node can lack a tracked scroll handle. Send wheel input and verify the target center before activation.
A helper inside a Then step can change the view. Inspect calls through helpers and compare saved observations only.

## Chart preview and Visitors on 21 December 2026

Check the painted baseline separately from the data. The first two Visitors readings alone cannot verify the rendering of all 91 dates.
The Carousel preview and detail use different controls. Exercise the preview before opening the detail.

## Carousel driver review on 21 December 2026

An attempt to focus a control can change the result of a later check. Read its enabled state directly.
Check focus before and after each observation. Read the active padding instead of estimating the width of text.

## Shared menu evidence on 22 December 2026

The Edit popup does not move focus between application menus.
Use the application menu bar to check File and Edit. Check the language and appearance selections separately.
The Kit image shows closed triggers. Compare the open menus with their source and the feature examples.

## Toolbar Group on 22 December 2026

A test that keeps Inter selected cannot detect a reset to Inter.
Select Georgia before changing Underline. Check both the selected font and the appearance of each formatting control.
Check group membership separately from the position of a divider.

## Application menu destination on 22 December 2026

Kit connects Open... and Open Website to one action. Its menu definition gives no destination.
Check the visible Components page after each command. A shared action name alone cannot prove navigation.

## Component plan review on 21 December 2026

Earlier plan text still reports pauses after the owner approves the component audit. Check dated decisions against each plan.
The Avatar comparison checks local and server output. Matching output alone does not prove a match with the Kit image.

### Preserve the column positions in Table

The Default header has four labels for five columns. Counting labels would put Amount above the payment method.
Advance by each cell span and reject any row that does not cover all five columns.
Both variants need the existing `static-table` class for the desktop table role.

## Carousel desktop on 20 December 2026

The three-image preview has different controls from the six gallery groups. Keep its workflow tests separate.
The Controlled example starts at slide 2. Only Looping wraps.

The slide keeps its release position while the server processes the action. Check its position before and after the response.

The description wraps when it shares a line with Back. Give it the width of the heading to keep the first frame at 243 points.

The headless checks use a different input path. The live wheel driver dispatched an event while it still held the surface.

Read the wheel position first. Release the surface before event dispatch because a handler can update the same surface. Use the selected button color for the current page.

The Kit captures cut off Multiple items and Controlled. Compare only the visible parts. Test the remaining behavior in both modes.

A passing test can bypass a visible action. Inspect the scenario body for calls to the driver between named steps. Check each generated case.

In the browser language case, a direct capture sits between two named checks. A module name cannot show this defect. Inspect each action inside the scenario.

A multiline call can cross the step boundary. The Notification scenario reaches the driver through the notices field. Inspect the receiver before classifying a call.

## Chart reference review on 21 December 2026

A check that compares a tooltip with its earlier value can miss incorrect text. Compare the first observation with the approved value. Check pointer exit separately.

Count the examples in each outline. Chart has 96 gallery examples per mode. The earlier summary lists 28. Registration counts alone cannot show which outcomes the tests cover.

## Combobox desktop on 21 December 2026

A visible trigger can still open the popup at the wrong height. Compare the first and last frames. Check reduced motion separately.
Keep the food filter in the gallery preview. The detail contains the full picker examples.

## Calendar desktop on 20 December 2026

Kit uses the host date. Supply 16 December 2026 for the reference checks. The travel preview uses a separate date.

The accessibility report omits the disabled flag. Inspect the rendered day control to check the actual state.
When February 28 is unavailable, move focus back to the last available day of February.

A named scroll region can move horizontally without a visible scrollbar. Save its horizontal offset before replacing its contents.

Native views use the host time zone. WebAssembly uses Coordinated Universal Time unless the host supplies CalendarToday.

The 39 examples run in both modes. The 11 integration checks and two signed session checks cover separate outcomes.

## Button icons on 21 December 2026

The fixed-width test font adds a line to the Icons example. Use platform fonts for reference geometry.
Read the result of each input from the previous step. A focus request changes the view during a check.

## Workspace recovery on 21 December 2026

The twelve archived images show the opening views. A selection count alone cannot show whether the menu lists Notes once.
Check the [missing observations](checks/workspace-recovery/plans/01-outcome.md) before using the recovered examples as acceptance evidence.

## Button desktop on 20 December 2026

The section count alone misses layout and behavior differences. Check the menus, joined borders and loading symbols separately.
The local icon tests differ from the published tests. Verify the compiled test list before closing issue 2643.

The renderer paints three edges separately on the middle button. Inspect the visible strips to check each joined border.
The progress track uses the theme color with 20 percent opacity.

Padding on Link and Text adds one 48-point row in Icons and 13 points in Outline. Keep both controls at their natural size.
A 20 percent fill at 80 percent opacity gives a visible 16 percent fill.

The draft loads artwork before it opens the simulated desktop. Its original compilation error did not recur.
The simulated font puts the first Icons control at x288. Kit shows x307. Check both themes on the live Mac.

### Distinguish the split button from the preview

The preview opens a nested Export menu. The detail shows three split controls.
Check each main action separately from its menu trigger. Verify both halves during hover and dismissal.

### Check both routes to Export

The combined gallery keeps the application preview and the split controls on separate routes.
Verify both preview outcomes and open and dismiss the detail menu after combining the two pages.

## Shared sidebar on 21 December 2026

Subtracting a fixed 255 from the frame position hides a one-point error. Measure the viewport origin and frame separately.

## Bubble desktop on 20 December 2026

The editable preview changes its reaction count. Kit keeps both gallery counts fixed.
Check the disclosure after closing the failure details. Both controls must keep separate state.

A whole scroll row can exceed the window. Measure the focused button and include both borders when the host scrolls.
A hover group must preserve the absolute position of its indicator. Check press and release separately to catch duplicate actions.

The file tile measures 190 by 60 points. Limit the filename to its 112-point column to keep the text inside the tile.

The guide check observes one browser request. It cannot confirm a visible browser window.

## Combobox popup and input on 21 December 2026

Moving the trigger changes the anchor after a flip. Apply the gap to the popup offset and measure both opening directions.

## Breadcrumb desktop on 20 December 2026

The description wraps when it shares a row with Back. The extra line moves both frames down 21 points.
Give the description its own row. Allow wrapping when the window narrows.
Open the detail from the actual card to check return focus. Direct mounting omits the previous focus target.

The published test rejects Current and requires Reset. Kit permits Current in Interactive.
The native host marks the current page. The debug tree omits that attribute. The tests check the roles and labels.
Default has no links. Interactive starts without a report. A selection changes the report and keeps the path.

## Badge desktop on 20 December 2026

Kit draws an outer marker after the lower symbol. Four combinations hide part of the lower symbol.
Move the upper marker only when its bottom edge crosses the top of the lower symbol.
The first count moves up ten points at XSmall and two at Small.
The third count moves up four points at XSmall. The last dot moves up six at Large.
All Medium offsets stay unchanged.

The renderer splits a rounded marker into strips. Check their combined coverage and reject gaps.
At Large, the sun and portrait share the same bounds. Check the front outline.
The Avatar detail exposes Size. The editable preview owns the failed portrait action.

The editable Inbox changes the unread count. The six fixed examples use one Size menu.
Kit supplies only one light Medium image. The other sizes require the source measurements.

## Avatar acceptance on 21 December 2026

A registered action can open Avatar while the card stays hidden. Select Visuals and click the visible gallery link. Check the destination title.

## Avatar desktop on 20 December 2026

The full catalogue places Remove outside the viewport. Select Visuals before the pointer test.
The invalid portrait fixture triggers a decoder error by design. The test checks the initials and restores the portrait.

The Avatar gallery limits each section to 512 pixels. The Kit reference shows 854 pixels at a window width of 1141 pixels.
The existing checks cover borders and corners. The headless test reads both shadow layers from the rendered scene.
The menu has eight pixels of padding and a one-pixel border. Its items start nine pixels from the edge.

## Attachment behavior on 20 December 2026

The Gallery keeps eight fixed Composer examples. Retry shows one notification. Remove shows none.
The scroll overlay needs the width of its parent. A wider overlay moves the first file outside the visible row.
The pointer can land on a tooltip target after horizontal scrolling. Move it to the heading before checking the hidden state.
The Base workflow changes a real draft. Removal during retry must prevent a late result from restoring the file.
The Composer row must scroll horizontally. Reducing chip widths to show every example would hide this behavior.

## AlertDialog evidence on 20 December 2026

The full Kit page shows seven groups and part of Keyboard. Separate captures show all ten open prompts.
Each prompt measures 448 logical pixels across. The Update footer has a gray row inside a white margin.
The permission message uses three lines. The 22.5 pixel line height and eight-pixel header gap reproduce the Kit height.
The overlay and footer checks measure filled areas and individual border strips.
The local drafts group four focus transitions in one test.
Use a new prompt for each transition. Check its starting focus before sending the key.

## Alert measurements on 20 December 2026

Measure the clear space between banner edges separately from the distance between two lines of text.
Vertical padding changes that text distance. The clear space stays at eight pixels.
The native acceptance driver reads the controls. The simulated driver also measures frame bounds.
At 390 points, long titles need an ellipsis. Wrap the membership line separately to keep it inside the card.
The native app embeds its theme. A theme change requires a desktop rebuild.

## Accordion behavior on 20 December 2026

The first group opens one answer at a time. The second group keeps unrelated answers open.
Check the settled layout with reduced motion. Test animation separately with a controlled clock.
Opening the size menu with Enter must focus the selected item before an arrow key moves focus.

## Kit coverage on 20 December 2026

The review includes 33 rows that cite local test drafts. Confirm published tests before reporting coverage.
A reference image establishes the expected appearance only. Compare the running example and record its state.
The previous Accordion test checks three rows. It cannot prove that two groups keep separate answers open.

## Browser test selection on 20 December 2026

Rust skips each test with an ignore attribute even when Chrome is available.
The Explorer harness starts its own local server and uses a separate browser profile for each test.
Local mode also needs a web build. Prepare the normal application and the overlap fixture before the suite.
The server joins its thread during cleanup. Move this operation off the executor so pending requests can finish.
The browser tests retain their executor. The native overlap checks need a separate process.
Open Stories before choosing the concurrent list. The initial catalog hides that entry.
Build the browser runtime from the same sources as Explorer. The older builder lacks the portable drawing operation.
The Settings catalog uses “Product updates”. The Settings page uses “Change product updates”.

## Android bindings and strict Clippy checks

The accessibility service returns 1505 nodes in 75 milliseconds. Filter the snapshot by window and role before reading individual control names.
Preserve duplicate checks. A successful scroll request does not prove movement. The Alert driver measures displacement after wheel input.

The first discovery pass can return an empty tree before the view is ready. Test recovery after a failed lookup.
A successful native window lookup does not establish that the application exposes its controls.

The ten local Tabs registrations each use a fresh browser session. The published grouped test checks the same outcomes in one session.
The grouped test checks focus after every pointer action.

The renderer draws a square center and clipped edges for a rounded portrait. Measure the full painted face and inspect each visible edge.
The gallery uses a separate ellipsis. The shared component can show a numeric count when its caller requests one.

Compare the same tracing cases on the original and changed sources. The same 18 cases fail on both builds.
The local tracing probe reports an input or output error. A passing compiler check cannot prove runtime support.

A watcher record can start at an unaligned address. Read the header only when the full record fits.
Reject an incomplete name before advancing the buffer. Reject negative file offsets before conversion.

The browser validates the frame before it attaches the document. At that time the document has no window.
Use the host window for observation. Send viewport events only for a compatible browser surface.
Leave space for the complete card footer when the browser scrolls to an action on a narrow screen.

The field must ignore an older reply during editing. This change alone preserves the text but leaves incorrect results.
Send the newest pending query after the previous response updates the action state.

The mount example needs a Linux platform condition as well as a feature condition. Its setup does not mount a file system.
Issue #2711 tracks the missing example operation.

A single insert for all file chunks can exceed the database parameter limit. A failed insert after deletion can lose data.
The writer now updates chunks and file metadata in one transaction. Each statement uses a fixed number of parameters.

Some draft tests exist only in the local checkout. The component review identifies them without links to unpublished files.
A shared example can need a sequence of actions. History needs undo and redo checks. Touch selection needs input on a touch surface.

A seek before the start of the file can wrap to a large positive offset. Check signed addition before updating the position.
Test the cursor and file content after the error.

The older file watcher receives incompatible path types from notify 9. The new search package uses the compatible watcher.
The updated host parser allows one git2 version. The search adapter preserves the existing case and time budget behavior.

The compiler checks whether the storage operation can move between threads. This check exceeds the default depth in the key store tests.
The test crate now matches the depth of the related tests. Production settings stay the same.

The hosted jobs report formatting separately from build and lint failures. Check each package from the same revision as the proposed changes.

The update to syn 3 mixes incompatible syntax types in foundation_macros. The workspace uses syn 2.0.119 again.
Issue #2702 tracks the migration prerequisites. The Select test reaches the compiler limit through nested asynchronous operations.
The protocol now uses the same return type for both observation methods.

Web Authentication uses the issuer domain for the relying party identifier and keeps the full origin for validation.
The rejection tests must initialize their own runtime. The acceptance profile optimizes only Argon2. This preserves password settings and test deadlines.
The Kit examples use 15 pixels of left padding and 16 pixels of right padding. Equal padding adds one pixel to each frame.

The native checkbox and switch bypassed the shared tooltip trigger. Bind hover events when the host builds each control.
Check keyboard focus and pointer actions separately. A successful click does not prove correct placement.

Authentication declares 19 features. Some features enable others. The old planner runs 47,600 combinations for each step.
A separate feature can return through a default feature or another alias. Check all dependencies before building the combined group.

A hidden browser tab can suspend animation callbacks. Check readiness from the test host.
The software graphics test needs the same adapter for the renderer and the canvas.
The stream offset needs decimal digits in both fields. The earlier parser checks only the byte position.
A concurrent test can take a port between selection and use. Keep the listener open.

The offline response can arrive between the pointer press and release.
Replacing the entire gallery then removes the target of the click. Update only the named status and notification elements.

The retry timer needs the clock that the task context provides. Store the context with the deadline.
The peer certificate test needs a selected provider even when the package disables its default features.

The sandbox removes its temporary container before it publishes the tag. Wait for the tag before verification.
The browser needs an explicit lifetime only in its Mac constructor.
The spin mutex remains usable after a panic. The standard mutex reports a poisoned lock.
The Hetzner deployment operations require the generated client. Enable the client with the deployment tests.

Cargo workspace data can exceed the size of one compiler message.
Read the report in chunks. Check the command result before using the parsed data.
The Todo test must create the parent directory before it requests a temporary directory.

The web example has a separate lockfile. Changes to Explorer dependencies can require updates in both lockfiles.
Run the Firecracker preparation step before the nested lockfile check.

Git can skip patch paths inside a nested source copy. The first Explorer test run used the earlier renderer.
Compare the source files with the staged files before testing. Rebuild the test binary with the verified sources.

The input formatter uses two class helpers only when the components feature is active.
Apply the same feature condition to these helpers. The default build alone misses this problem.
The browser behavior check compares the manifest with the runtime. Both must include the inline reveal action.

The Android generator finds the first mismatch in DrawingCommand.kt.
Regenerate all nine files before you check the result.
On this Mac, the template compiler cannot resolve the registry link for uniffi_bindgen.
A local compiler wrapper resolves the package path. The project keeps its configured Cargo storage.
The drawing serializer writes each mark before its commands. Both writes need the same error handling.
The desktop editor shares the text layout with pointer and keyboard controls.
Keep that layout when you split the row renderer into smaller functions.
The native code keeps two local lint expectations. One converts a display position to the precision of the display.
The other keeps the asynchronous greeting interface that the platforms share.

## Read-only Find and Decorations

The [Decorations reference](design/explorer-review/reference/states/kit-editor-decorations.png) measures 1600 by 1200 pixels.
At this size, text starts at 350 and the first line has its center at 219.
The marks start at 279 and 1569. The right mark follows the edge of the field.
At 953 points, the description uses two lines. Its height changes from 21 to 42 points.
The field moves down 21 points. The text stays 19 points below the top of the field.
The first line therefore has its center at 240. Keep the description visible.
The renderer draws a frame with four edges. Check each edge and its position.
Compare the icon centers in points. The Mac capture uses two pixels per point.
The search tests check the actual painted colors and the count for each filter.

## Compare the editor with the reference

A final line break creates an empty entry when the comparison splits text at every newline.
The numbered source has 64 lines. Check the last number and the four changes separately.
The first Editor run measures a width of 400 points. The reference width is 854 points.
The detail view applies the ordinary field width limit to the code surface.
Give each editor the available space and keep the toolbar outside the scrolling source.
A drag to the end of 72 can select only 7 when the pointer position falls inside the last digit.
Use the nearer edge of the character. Verify the selection and the position of the caret after typing.
The signed field update changes the value in place. The Options control keeps its original signed action.

## Desktop width and page layout

The [prototype](design/gallery/desktop-review-proposal.html) defines the navigation. The Kit captures show the component examples.
The native desktop host originally shares one width threshold between navigation and grid layout.
A 728-point window hides the sidebar and wordmark. A detail view also replaces the card grid.
Use a separate navigation threshold. Check the actual window width and route before comparing the result.

## Button focus and activation

The Button example shows Info in the second icon position. Loading changes the symbol and blocks activation.
The [keyboard requirements](stories/02-button/features/03-story.md#pointer-and-keyboard-checks-that-still-need-live-evidence) keep Loading in the tab order.
Only Disabled prevents a new focus request. A permanent spinner cannot represent all three states.
The desktop host normally uses a tap handler to identify a button that accepts focus.

## Related story checks

The updated list example starts in French. The product updates example starts in English.
One shared document carries the French label Bouton into the next case.
Open a new document per panel. Check the same panel title before and after the related story.
A correct route does not establish whether that story demonstrates the right control.

## Feature examples and visual evidence

A link from a feature to an acceptance file hides the complete example from the reader.
Keep the example with its rule. Link the check back to that section.
A screenshot of Settings shows the General page. It cannot establish where keyboard focus moves after Reveal Auto Update.
A shared screenshot identifies the parent page. Check the named component before using that image as evidence.

The Carousel reports a local origin for the viewport. The input driver needs window coordinates.
Use the scroll handle to find the window position before comparing the border or clicking a projected control.

## Headless input and rendering

The Foundation desktop simulator can check named controls without a visible window.
The Carousel example creates one configurable control named `carousel-items`. Its opening check expects six independent sections.
Renaming one control cannot supply the required sections.

Kit supports offscreen rendering through `HeadlessAppContext` and a Metal renderer.
The cached story and test libraries require different Rust compilers. Build both with the same compiler and the `test-support` feature.
A simulated key press checks application behavior. Use a native window to check operating system focus and input delivery.

## Separate a reference image from an input check

The archived Carousel image measures 1,600 by 1,200 pixels. The live window uses two pixels per point.
Matching the pixel count alone changes the layout. Locate each control relative to the visible cards.
The guard stops input when the window moves or loses focus. Record each successful action separately.

The Foundation Date Picker example requires Confirm. Kit closes the range picker after the second valid selection.
Separate fixtures preserve both expectations.

## Check both example forms

The original check detects a Scenario before the first Rule. It misses a Scenario Outline in the same position.
The broader check finds ten more blocks in eight files. BarChart contains one such block.
Use the same pattern for both the placement check and the example parser.
A descriptive heading must match the action and outcome that the example actually checks.

## Separate gallery captions from details

Welcome stores the three theme frames in its feature directory. DataTable uses the same files.
The two stories need all three links. Check the files once and verify both sets of links.
Four stories repeat a gallery image to show a detail. A detail cannot replace the original captioned image.
The Chart comparison already links two original frames. Repeating them in its reference list counts each frame twice.

## Kit navigation and specification checks on 19 December 2026

Start the existing KitGalleryReview executable with the exact story name as its first argument.
Start a separate process for each page. Check the title before sending input.
For example, Editor Diff opens directly. Selecting Both on left moves the original gutter and preserves the marks on line 10.

The gallery compiler expands each row into a separate case. Include the input in the title to distinguish rows.
Use a Gherkin document string for multiline tooltip text. The compiler expands the line breaks in the example values.

The original visual inventory covers 138 light and dark captures. The state directory adds 41 files with separate dimensions.
The 87 Kit icons describe shapes. Each screenshot supplies the placement and color.
The lock check reports two differences per changed feature. Count distinct paths when reporting affected files.

## Correct six Kit interaction records

Folding hides only the inner lines. The closing brace stays visible. Import wrapping depends on the window width.
The Replace shortcut opens Find in a read-only pane. It cannot enable replacement.
Visitors shows independent values. Only Visitors by Device stacks the four device values.
A mouse drag and a wheel gesture use different rules for equal distances.

## Review forty gallery headings and the Editor tabs

The first scan ignores state images and separate example files. Input Group alone has twelve more sections in examples.rs.
A heading match cannot prove a user action. Reveal jump button exposes Latest. Only Latest returns to message 18.

## Acceptance scenarios for three gallery pages

A panel can point up while it sits below a button. Record the panel and pointer positions separately.

## Popover placement and two dismissal examples

The Popover message describes a preferred direction. The measured pane edges determine the visible result. Restore button also restores the original help text.

## Open country list and lower gallery examples

The Select menu omits country codes. The field retains the code. Scrolling reveals four Shimmer examples below Play once. Still images cannot establish timing.

## Select size and keyboard observations

The first framework supplies the reported value. The phone prefix can change independently while the regular fields stay disabled.

## Combobox popup and keyboard observations

A disabled choice can have a keyboard highlight. The pinned list can show three checks and one chosen name. Read the trigger and checks separately.

## Editor matching and read-only controls

Whole Word keeps both arrows visible at zero matches. The accessibility tree omits those buttons. Use the image for their dimmed appearance.

## Kit chart captions and repeated data

Kit uses Automotive for both statement footers. The annual revenue comparison uses all months. Its December tooltip uses one month.

## Circular and radar chart details

The first Chart image shows an unfinished sweep. Only Plan Mix keeps deliberate gaps. Review Grades keeps six dots after hover ends.

## Live Editor and Editor Diff interactions

Find changes the available height in one pane. Vertical scrolling still follows the same source line in both panes.
Closing Find returns the two change marks to the same height.

## Live Kit readings for the chart families

A hidden axis label does not remove its candle. The June 6 candle remains readable between printed dates.
Some tooltips use exact counts while their bar labels use rounded thousands.

## Button and Icon at the same window width

The custom button fixes the target width. The toolbar still determines the heart drawing size.
A 24-pixel target alone gives no evidence of an 18-pixel drawing.

## Observed right pane minimum

Compact right moves the divider 100 pixels in the live Mac window. Reset restores the starting position.
The Icons combobox uses single selection even though its renderer can describe a count.

## Menu alternatives and example values

A single menu can mix options, separators and commands. Read all alternatives in source order.
Chart uses the unrounded monthly values to calculate the percentage.

### Menu depth, scrolling and keyboard focus

Building each nested pane inside its parent exhausted the stack. Build the deepest pane first.
The long popup measured 2,852 points because it grew with its contents. Constrain its viewport and scroll the items inside it.
Read the visible trigger edge after scrolling. Check the position of the submenu against that edge.
Restore focus to Edit after a toggle. Check the shortcut again after focus returns.
A pointer that stays on one row must not send another request on each redraw.

## Kit menus, chart names and live focus return

Menu entries, chart series and portrait names can differ from visible headings.
Read nested menus and distinguish the visible sender from the avatar name.

### Compare shared menu state at the correct entry points

The Native Menu builder and Open Menu share the Word Wrap setting. The Menu Items example has no Word Wrap command.
For the long Menu example, scroll before opening More 99. Verify the duplicate Item 99 action.
Table requests different Invoice widths. The reference shows the same visible spacing in both sections.
Measure each result separately.

## Nested layout and time boundaries

Read the displayed label and measure the drag separately. Bottom grows to about 199 pixels in the recorded window.
The focus walkthrough lost its desktop connection. The initial viewport is measured and later focus steps follow source order.

## Kit display details and shared settings

The Label mask hides three values together. The search text stays visible.
Two privacy switches share the same wording but keep separate values.

## Live Calendar, Pagination, Radio and Rating examples

An unavailable date can hold the keyboard position while a different date stays selected.
A star can change color on hover while its reported value stays off.

## Kit data views and scrolling

The visible range can include clipped rows. Record the range and a legible row together.
The two invoice tables differ in both column count and row count.

## Chart rows at four panel widths

Each group starts on a new row. Count the six separators separately.
At 608 pixels, the two Orders cards have different widths.

## Desktop Inspector, window layers and shared editing examples

Malformed JSON preserves the selected style. An unknown Rust method can coexist with valid changes.
Issue #2610 tracks the stale Inspector diagnostic after Reset. Touch measurements come from Kit source only.

### Keep the error type independent of the host

The Linux inspector returned a platform error for window zero. The caller expects the shared request error.
Validate the request before choosing a host. Check that the failing observation still releases the child process.

## Color selection and shared control references

The empty color field adds its hexadecimal preview after a color becomes available. This changes the panel height.
A blue preview can coexist with a red selection until the user accepts a new color.

### Preserve partial color input

Rebuilding the picker after the first digit drops keyboard focus. Keep incomplete input in the active editor.
Round the measured color channels before comparison. Truncation can reduce a channel by one unit.
Check the width and height of the caret separately from the size of the field.
Start with the visible gallery. A registered action alone cannot show that a user can reach the control.

## Shared controls and exact Command searches

The stock query “a” returns nine matches. The initial visible rows omit the final two until scrolling.
The speech button, compact level strip and full-width wave use separate scales. The active speech details come from source only.

### Reveal a selected row

Restoring a previous scroll position after a keyboard command can hide the new selection.
Compare the visible edges of the row with the list bounds after each movement.
Check that the outer page stays in place. A selected name alone cannot prove visibility.
Check loading just before 400 milliseconds. Check the stock results at 400 milliseconds.

### Measure the text inside the field

The field and icon can have the same center while the placeholder sits below it.
The synthetic font gives no painted glyph positions. Use platform text for these measurements.
Compare the caret with the last typed character. Confirm that dismissal removes the field.

## Correct the LineChart reference images

Monthly Revenue uses bars. Monthly Recurring Revenue uses a line and a separate data series.
Use the plot, title and measure together when selecting an image.

## Kit action results and initial values

A stored value can exceed the number of visible cells. The custom code example supplies six digits and displays four.
A message handler alone does not establish a visible menu choice. The delayed submenu exposes three numbered items.

## Exact example text in 35 Kit features

A screenshot of a populated field does not show its empty prompt. A custom command row can display a different label from its search key.
The Kit story supplies both distinctions.

## Chart card order and pointer results

A repeated title can identify different plots. Page Views reverses direction between cards 17 and 21.
The Visitors tooltip gives each series separately. The upper boundary shows their sum.

## Live observations for all 84 Kit pages

Scrolling changes screen coordinates. Compare centers within each row and record the window size and scroll position.
On Button, the six horizontal centers stay fixed during loading. Only the two end controls use open rings.
Avatar changes the distance between face centers when the size changes. Fixed examples retain their size.

## Avatar groups, Bubble and Breadcrumb

The upper portrait group takes six entries and displays three. The lower group takes eleven and displays five before the marker.
The two groups have different total widths. Center each group separately.

## Shell motion and theme filtering

Kit uses different rules for displayed color digits and equality. Compare all four rounded channels for value filtering.
The Shell motion card has a fixed example price. The two quote boards share changing prices.

## Nested artwork and interaction sequences

Some examples use additional files for their symbols. Read the shared composer and the nested examples before counting the drawings.
A position shared by several tab strips can select different labels. Dynamic Tabs keeps a separate selection.

## Gallery controls and drawn examples

Radio exposes six controls. The earlier reading lost the controls after a secondary action.
A click on Express delivery preserves Yearly. The keyboard labels have no separate actions.
The calendar centers five-week months vertically beside a six-week month.

## Live gallery review

The named Menu preview restores access to the gallery. A Menu search can select NativeMenu. Read the selected row before recording results.
The Edit buttons move left when the result appears. The first context region shares the new check position.

## Original icon previews

A drawing can occupy less space than its control. Measure the control, drawing box and visible strokes separately.
The Button example uses two different moving shapes in the same row.

## Menu choices and state

The short scrollable menu shows the same total as the long one. Count its five choices independently.
The two full native menus share Word Wrap. The smaller Share menu has no such choice.

## Text boundaries and grouped data

The visible letters occupy less space than the control. Use the image measurements for label placement and the control dimensions for activation.
A partial text reading can lose the first letter of List. Direct image review preserves the correct title.
Veum Group occurs twice in the same List image. The industry, price and percentage distinguish the rows.
The country choices use consecutive letter groups. Åland Islands separates two groups with the heading A.

## Check the visible state and the control value independently

The Mac accessibility tree reports a boolean value for All files when the image shows a dash.
The visible mark distinguishes a partial selection from a complete selection.
For Editor Diff, both text areas expose all four changed lines. The plain Editor opens one text area under Code.
Kit spring response times describe how movement feels. Fixed durations describe when an animation ends.

## Search and destination

A title search can select a longer title first. The sidebar preserves the gallery order.
For example, searching for Editor first displays Editor Diff. Clicking Editor displays the standalone editor.
The component picker clears the sidebar filter on confirmation. Clicking a sidebar row retains that filter.
Theme selection previews the highlighted theme before confirmation. Escape restores the starting theme.

## Kit gallery evidence on 16 December 2026

The number of supplied items can differ from the number on screen.
Avatar supplies six portraits to the upper group. Its default limit displays three.
The lower row displays five portraits and a separate ellipsis.

The Button example sets its Info loading state twice. The final toolbar value controls its appearance.
The resting image shows Info. The Close drawing has two diagonal strokes. CircleX adds a surrounding circle.

A selected navigation row alone cannot establish a visible frame.
The Kit window reported Avatar after a click but returned a blank capture.
Keep the original Kit images and distinguish source timing from measured motion.

## Window bounds

The Linux accessibility root can omit its dimensions. The window manager supplies client dimensions.
Use one coordinate system for the target and the window. A positive rectangle alone can describe an offscreen element.

## Desktop route verification

A search field can display the final text while the gallery keeps the old list.
The native driver needs evidence that the requested card enters the visible window before activation.
Waiting for each edit helps diagnose the route. It cannot prove that rapid typing works.
[Issue 2505](https://github.com/ewe-studios/ewe_platform/issues/2505) records the rapid typing failure.
[Issue 2506](https://github.com/ewe-studios/ewe_platform/issues/2506) records missing examples separately.

## Expected appearance

A valid image link can point to the product under test. The original story check only verifies the path.
The visual check requires a Kit path, the correct panel and a matching checksum.
Keep product observations separate from the expected appearance. Mark missing evidence explicitly.

## Story ownership

A source module can provide several controls. A gallery example can use several controls.
Group each control by its outcome. Keep all three features with that control.
The Kit revision adds RevealTabFocus to the gallery and reveal_tab_focus to Base.

## Component ownership

The current forms module contains several controls. NumberInput already uses TextInput and two Button instances.
Count public components separately from source files and demonstration panels.

## Test evidence

The Button check combines disabled behavior with desktop paint checks.
The input check combines a formatting rule with field property decoding.
Classify assertions separately. A simulated host can exercise the same user outcome as a phone.

A search check can miss an extra choice when the driver only requests known results.
Read the complete visible list before checking its contents.
A display setting alone does not isolate keyboard input. Run one case at a time on an isolated display.
A setup failure gives no evidence about component behavior.
Separate displays can share an accessibility service. Give each session a private runtime directory.

## Index

| Identifier | Topic | Unit | Date |
| --- | --- | --- | --- |
| [L1](#l1) | Visible selection and locked state | Story 02, Select | 15 December 2026 |

## 13 December 2026

A source module can export a control, several parts, state, and events.
The local Kit registry lists 83 demonstrations. It does not measure host support.
The first browser document can bypass frame generation. Test document output separately from full frames and named updates.
A filename can equal a translated command. Only the author can identify which occurrence forms a message.
The [source map](source-map.md) lists each of the 83 gallery panels and 45 Base examples once.
The gallery registers the Shell panel only outside WebAssembly (Wasm).
The Kit application menu offers French in `crates/story/src/app_menus.rs`.
The File and Fichier comparison is a Foundation example.
The virtual list demo scrolls to row 50. The Foundation scenarios require it to keep a logical selection.
The attachment demo supplies retry and remove callbacks. The Foundation scenarios specify draft preservation and late completion.

An empty catalog pattern is a valid translation. A missing pattern uses the source.
A catalog pattern that adds an unknown placeholder uses the source. Doubled braces in a catalog pattern display literal braces.
Look up the complete author pattern before inserting values. A file name that contains braces then displays those braces unchanged.
Use the same pattern parser for catalog validation and rendering. Both paths then agree on literal braces and named arguments.

The explicit catalog export and build use the same source scanner.
A source walk sees both sides of Rust conditions. It cannot expand macros that generate code.
The catalog checks the package namespace and the source pattern before it selects a translation.
An explicit namespace keeps package identity when the checkout moves.
Writing one compiled table removes deleted locale entries on the next successful build.

The portable switch already has an enabled flag, a checked flag and a change binding.
The desktop host rejects this node before rendering. The GPUI switch now supplies the role and checked state through one click handler.
The same handler receives keyboard, pointer and accessibility activation.
Keep the switch name stable across a named update. A new wire identifier then routes the next action to the replacement node.
The Android and browser hosts send different text values for a switch change. The hosts now send `true` or `false` with the checked flag.
An ordinary checkbox keeps its form value. A portable switch changes only its action value.
See the [desktop switch issue](https://github.com/ewe-studios/ewe_platform/issues/2152) and [portable switch issue](https://github.com/ewe-studios/ewe_platform/issues/2153).

The browser changes the visible check state during native input, before the named action reply arrives.
Wait for the applied frame count to change before checking focus and the resulting state.
The browser check uses the same Rust fixture and the production script for both initial representations.

Keep authorship with each markup text value. Replacing a label with private text then removes authorship, even when the spelling is identical.
A named swap takes one catalog snapshot. A catalog change during property conversion takes effect on the next swap.
An option without an explicit value uses its body text as form data. Keep that text and text area contents literal.
The markup library needs pattern types only. The frame and browser writers enable the context feature.

The template parser keeps the source location of each complete message and visible attribute.
An `Either` condition can contain Rust statements. The scanner reads it as a block to find explicit messages.
Each parsed template serves both the compiler and the catalog scanner. They share the list of visible attributes.
The legacy receiver writes raw static text. The scanner leaves that automatic text outside the catalog until the receiver can resolve it.

The Kit crate roots declare the file modules. The gallery and Base showcase declare the demonstrations.
A name can appear in several layers. Match the layer and the name before checking its story and source line.
A complete inventory can still assign two rows to the wrong stories. Compare each delivery list with its source map group.

The browser test files kept their old runtime import paths after the JavaScript source moved.
Node could not load any of the 17 test files. The package jobs now run those tests against the source crate.
See [issue 2156](https://github.com/ewe-studios/ewe_platform/issues/2156).

Use module names to find the source. Use the root catalog to find parts within a module.
Compare the module lists and the deliverable text with the story catalogs so all views of the scope agree.

Use the full source pattern to find a message in the locale exports.
Use separate author keys when messages share a source pattern and have different meanings.
A missing default stores the source pattern. An empty reviewed value stays empty.
Cargo repeats a build if it watches a missing file. Watch the package directory to detect new catalog files.
The unchanged consumer build stays fresh after this change. See [issue 2163](https://github.com/ewe-studios/ewe_platform/issues/2163).

The web component crate supplies browser presentation. The portable switch uses the shared wire vocabulary and a named action.
A behavior name can reach several hosts. The component still needs a host control and a matching interaction check on each one.
The numeric field stores a number, so its committed value cannot retain text with trailing characters during correction.

Standalone workspaces keep their own Cargo lockfiles. The template parser dependency reaches several of them through `foundation_macros`.
Refresh the locks with each standalone manifest. Use locked dependency resolution to check the result.
The master merge also brings the AgentRPC dependency change in [issue 2155](https://github.com/ewe-studios/ewe_platform/issues/2155).

## Component ownership

Kit separates switch interaction from presentation, but both layers use desktop types. Foundation can share the change rule while each adapter manages focus.
The shared view can serve all four platforms. The `NativePlatform` enumeration lists only desktop, iOS and Android.
A shared web method does not imply a browser target in `NativeCore`. See the [decision](WORKBENCH.md#component-ownership).

Sharing the rendering runtime lets applications adopt cross-platform controls without changing their host.

Checkbox state and selection use application keys. Browser callbacks, submitted attributes and accessible tokens stay with the web control.
The slider and the two indicators use the same percentage calculation for their displayed values.
The reactive markup contains field attributes before the receiver applies their values. Check the receiver operations for the values.
The local Kit checkout moved past the source map revision. Use an exact Git archive of the recorded revision to check the original source links.

The default `foundation_ui` build needs only the shared rules. The `web` feature adds browser dependencies.
The old package can forward types and functions through re-exports. Existing callers use the same types as the new web imports.
The browser comparison test reads the Rust behavior source. Move its lookup with the source so the same assertions still run.
The Rust cases read wire names from the published name tables in their own test target.
When moving a workspace crate in a shared checkout, keep both manifests ready for the next Cargo command.

## Inspection ownership

The `foundation_ui::gpui::inspection` module supplies window inspection. The native desktop host uses upstream GPUI for rendering.
Platform adapters can share measurements without duplicating browser sessions, test runners or design rules.
The desktop observer embeds its scripts by paths relative to the Rust source. Move the source and its script directory together.
The saved capture test can check window pixel sampling without opening an application window.
Use desktop target dependency tables and an optional feature to keep the observer out of portable builds.
The compile check verifies the native test exports. The live Gallery test must verify local and server window behavior.

## Native test infrastructure

The test modules can move under `infrastructure::testing` without changing the fixture types.
The previous import path aliases the new module under the same feature and target gates.

## Browser Turso storage

Turso's prepared iterator holds the connection lock while it has rows.
Return the iterator when the Rust stream drops so the next operation can use the connection.
Use the safe integer mode and raw rows to retain signed integer values and repeated column names in order.
Restart the browser with the same test profile and server origin to check persistence on disk.
Use a newly created fixture profile and seed the database before the first connection.
This verifies the file format and preserves any personal browser profile.

Turso keeps exclusive access to both the private database file and its write-ahead log.
Two tabs can use one file when each opens it under the same lock and closes it before release.
A dropped Rust cursor gives up its connection reference. Its browser cleanup retains the lock until the file closes.
Waiting for that cleanup prevents an immediate close from failing solely because the cancellation still runs.

## Native acceptance checkout

The Hello and Greeting Git trees match across both checkouts. The parent test directory differs because the platform branch adds Choose.
Compare individual suites and their registration before copying tests. Check ignored research backups separately.

## Resume record review

The previous resume commands still target a merged branch. Check the active branch and its workbench before resuming a task.
The main branch now contains the inspection coverage and device evidence.

## Shared platform checkout

A clean Git status can hide local captures and design drafts. Compare file paths and checksums before moving the evidence.

See the [resume record](../resumables/gpui-ui.progress.md) for the checkout and local evidence paths.

## Verify component migration boundaries

The browser checkbox and toggle group use shared state transitions.
The slider uses the shared percentage calculation. The browser input and gesture behavior still own value movement.
Generated project composition and its build command can pass before a registry supplies the pinned libraries.
Check package resolution separately from source generation. Compile the source consumer separately from the staged package.
The [continuous integration package check](../../backends/foundation_ci/src/execution/package.rs) creates Cargo archives with checkout overrides.
Extract the archive and check the resolved manifest path to verify which package the generated application builds.
The [template registry check](../../bin/platform/tests/templates_build.rs) needs `EWE_TEST_REGISTRY_CONFIG` to build against a registry fixture.
Use the pinned Kit commit for the source map. An export verifies it without changing the external checkout.

## SQLite owner and client, 13 December 2026

A shared engine feature includes SQLite in both browser modules.
Separate client and worker features keep SQLite in the dedicated worker.
A temporary table proves that both tabs use the same connection.
An owner can exit after a write starts. The client reports an unknown outcome and avoids an automatic retry.
Native applications must keep libsql and bundled SQLite in separate executable files. See [issue 2221](https://github.com/ewe-studios/ewe_platform/issues/2221).
The client rejects a reply from an earlier owner with the same request number.
Two failed opens of a damaged browser database leave its bytes unchanged.

## Release SQLite capacity before completion

Linux can receive the last cursor reply before the worker releases its queue slot.
A caller at capacity one then gets a queue error after it drains the cursor.
Release the statement, queue slot and connection lease before sending the terminal reply.
Apply the same ordering to write results and query startup errors.
See [issue 2223](https://github.com/ewe-studios/ewe_platform/issues/2223).

## Worker hosts

The shell can find the OrbStack client even when Docker selects Kiri. Check the executable and socket before local container work.

## Render each language case with one snapshot

`html!` marks authored literals so the renderer can apply the catalog. A detached snapshot only changes calls that receive it.
Give a full frame and its named updates a render context with the selected language. Reuse the action receiver for the resulting operations.
An initial HTTP request has its own context. Give that context the same snapshot before it selects the HTML or frame output.
Keep file names as runtime text. Use `text!` for full messages with parameters and for dynamic case titles.
Store an explicit language choice separately from the initial case language.
A direct visit sets the case default. Navigation through the catalog keeps the current view's choice.
The two French fallback cases omit specific messages. The normal catalog still contains those translations.

A named browser swap can remove the focused button. Carry focus only to the enabled replacement with the same name and control role.
Keep the current focus when it belongs to another control. Removed or disabled buttons leave the focus to the host.

On Xcode 27, Apple Device Hub displays the iOS simulator. Select the explorer simulator by its exact device name.
Place the scroll container inside the navigation stack. This keeps the content near the top of a narrow screen.

The standard browser build expects static binding imports in application entries. It rejects the bootstrap's computed module import.
Use the generated binding pattern and the shared application runtime. See [issue 2251](https://github.com/ewe-studios/ewe_platform/issues/2251).

UniFFI preparation can fail when its template processor traverses the linked Cargo registry.
The iOS fixture uses the same crate source through a direct path. The assigned Cargo home and target remain in use. See [issue 2101](https://github.com/ewe-studios/ewe_platform/issues/2101).

Cargo checks the package tree when the catalog build watches its root directory.
Remove the temporary nested browser target link after packaging. See [issue 2257](https://github.com/ewe-studios/ewe_platform/issues/2257).

The Android device manager can include the SDK version twice in the system image path.
Check that the fixture image path resolves under its selected SDK. See [issue 2258](https://github.com/ewe-studios/ewe_platform/issues/2258).

## Carry the language and direction with the view

The view root holds `lang` and `dir`. Its content inherits both properties.
Keep the file name as raw text. Each language option can set its own language and direction.
Replace the named view after a language change. Reuse its action names and keep the current app values.
The previous vocabulary omits these two properties and still receives the view elements and translated text.

Keep the wire generator path aligned with the crate that serves the browser assets.
The generator and its tests use `foundation_wasm_jsruntime/runtimes`. See [issue 2266](https://github.com/ewe-studios/ewe_platform/issues/2266).

Allocate a server document when its initial route or catalog action opens. Use the existing action value to return its opaque token.
Prune idle documents and retire the least recently used idle document at capacity. Keep a document active while an action uses it.
Check a generated token for a collision before removing another document. Reject missing, invalid and expired tokens.

An interactive Android host negotiates the vocabulary through its compiled Rust Core.
The Kotlin subscription version does not change that handshake. Rebuild the Native Core library when the vocabulary changes.

## Keep concurrent view updates in their named regions

A full language update captures the file list at render time. A later stream update can reach the browser first.
If the old language reply replaces the entire view, it can restore the old list.
Use the named browser markup update with a retained file region. Send file changes to their separate named target.
The browser updates the language and direction on the view and keeps the focused command.
Pause the producer and the language reply separately to test both arrival orders. See [issue 2270](https://github.com/ewe-studios/ewe_platform/issues/2270).

A local language reply can also reach the renderer after a file update.
Keep the named elements from the first frame for the life of the view.
Apply language, direction and translated text to those elements. Send file text through its own update.
Reject duplicate names and a handle from another allocator before queuing any output.
Reject interactions from a disposed view. A queued update keeps its old node identifiers after the user opens a new view.

The browser admits one click at a time for each view. A second click while its first reply waits returns Busy.
Use the browser data feed to deliver the test's independent file update while a language action is active.

The native server initially renders its markup after the application creates the document.
Capture the real mounted view after the frame passes encoding. Keep the capture with that document's request and session.
Use the same named text and property update in Local and native Server modes.
The ordinary browser still uses its named markup update.
The server test publishes the real file action output on the existing live stream while it holds the rendered reply.
Start the standalone fixture inside the test executor. Accepted connections need that executor to run their server tasks.

## Use the declared input type in a typed action

The view defaults macro supplies a string input when an action omits its input type.
A typed action reference must use that input type. The paused switch draft used the unit type and blocked the native integration target.
The archived follow-up corrects both references. The active target compiles after the pause. See [issue 2276](https://github.com/ewe-studios/ewe_platform/issues/2276).

## Require proof from each native Explorer process

The native test opens one owned window in each child process.
The parent checks the child's exit code and a success receipt that names the mode.
An exit code of zero alone cannot prove that the platform reached the end of the scenario.
Keep the watchdog active until the receipt arrives. Stop an overdue child through its own process handle.
Use the existing desktop test registration. It adds the target to the isolated display check and the full hosted platform runs.

## Deliver an independent desktop update

The desktop action gate keeps a second user action out while the first reply waits.
A Local producer sends its update through the mounted NativeCore listener.
The listener queues the frame. The window task verifies and applies it without releasing the held reply.
The attachment closes and drains the queue when the window releases it. A closed listener cannot retain a late frame.

The Server test publishes on the server-sent event (SSE) channel while the language reply waits.
The stream marker is a sibling of the file list. The owning desktop view contains both.
Check the mounted stream identity, then resolve the node identifier within that view.
Limiting a property update to the marker's empty child tree discards a valid file update.

## Keep a switch change in its document

Use one named control for each action and keep its committed value in the application.
A named property update retains the control and its focus. A new view allocates a new control identity.
The Server change attaches the signed document state to the live switch. The desktop dispatcher forwards this state with its change event.
The action verifies the mounted control before it changes the setting. Crossing document identities cannot apply the change.
The Chromium driver accepts a literal space for a Space key press. The token `Space` sends a different key value.

## Keep a form draft during validation

A text field preserves typed letters so the user can correct an invalid quantity.
The locale determines the accepted digit groups. Check the full draft before applying the range.
Send the current quantity from its named field during submission. Update the feedback without replacing either text field.
Reuse the field's signed state for its Server action on each delivery host.

## Keep one workspace selection

Use one tab key for the primary strip and its overflow entry. A different layout must keep that key selected.
Hide the inactive panel while it stays mounted. Its text field keeps the user's draft.
Wait for the menu to open before sending an input to an overflow item. A Server reply controls menu visibility.

## Retain row keys across a named page replacement

Keep selection in the application while the host displays a bounded page.
The runtime replaces only the named subtree and records its new control handles.
Reject a name already in another subtree. An old event cannot activate a row that returns with a new handle.
Finish changing the Explorer source before rebuilding browser assets. Draft source files also change its preparation receipt.

## Keep recovery state separate from its output

Show each image description as text next to its picture.
A failed request can keep its current position and offer the same previous and next actions.
A full-size empty picture can push the description off screen. Put the description and navigation before the image.
Update the image source and its description together when the data changes.

Keep the modal slot separate from the editor, and keep the opener's name stable.
A terminal task state controls one report. Further dismissal cannot repeat the report.
A live region can show the report. Check assistive speech separately on each host.

Give each retry an identity distinct from its attachment identity.
Removal invalidates the current retry. Check its identity before applying a completion.
Replace only the attachment subtree so the editor keeps its draft and identity.

The Chromium driver sends Enter down and up to the focused modal button. In this test it sends no character event or click.
Use a trusted Space press to check the browser button's activation until the driver can reproduce Enter activation.

## Keep desktop fixture requests separate from application requests

The Windows test requests confirmation before the application sends its held language action.
The fixture first reports the held action after the confirmation request times out.
Use the supervisor to confirm the action and to release it through the fixture.
Keep the original action and file stream in the desktop client.

Orca can log an utterance when Speech Dispatcher has no connected client.
Check the selected voice and the recorded audio. The private connection uses the `unix_socket:` address prefix.

## Check the audio at the time of a language change

Orca can send the correct word while the audio service still waits for an earlier utterance.
The Pulse compatibility layer stalls after the screen reader startup message on the private Wayland display.
Direct PipeWire output and a running private audio device let the synthesizer deliver each word.
Keep the timer for the speech demonstration separate from ordinary acceptance deadlines.
Stop the private audio service after the recording. On this host it can hang during shutdown.

## Separate page narration from focus checks

Orca ignores focus events while it reads the full page. Its debug log records this choice.
Turn off automatic reading on page load in the private profile before checking a focused control.
A four-second pause lets Orca queue Fichier, but earlier narration can still occupy the audio service.
Wait for speech to finish. Compare each command with the output module events and the recording.

## Check nested workspaces after a version change

A root lockfile check misses the separate Component Explorer web workspace.
The [planning job](https://github.com/ewe-studios/ewe_platform/actions/runs/49240990035/job/151487194733) stops at the first stale lockfile.
The remaining manifests can still contain errors. The linked Firecracker manifest declared the same local patch twice.
Run `foundation_ci sandbox-prepare-firecracker` before `foundation_ci check-lockfiles` to include the pinned source in the check.

## Send acceptance input within the owned window

Use the mounted control's focus handle to target a switch or text field.
Send characters and keys through the existing window event handler.
Use the native accessibility service to read the displayed count and draft fields after the action.
Keep screen reader speech separate from accessible text observations.
A valid empty action reply keeps the mounted desktop view intact after a repeated submission.
Start Sway with a short private runtime directory to keep the socket path within its limit.

## Count Explorer panels separately from cases

The [registry comparison](source-map.md#explorer-reference-update) adds Reveal Tab Focus to the original 83 panels.
Count registered panels separately from files and workflow cases. The browser build excludes Shell.

## Restore browser position through a replaced gallery

The direct Back action keeps the scroll element mounted. A related story replaces the catalog tree.
Save the named scroll element offset in its browser view before opening detail. Restore the offset before focusing the returning card.
Keep the stored offset within the receiving view. Separate registered views can reuse the same element names.
A disabled Button has no action binding. Replace the named sample when Save or Finish changes which actions are enabled.
Use negotiated vocabulary to keep an unavailable Checkbox searchable with a localized update instruction.
Keep the card detail Button a leaf with direct text. The desktop host rejects a Stack inside a Button.
Keep the description and browser arrow as siblings. Use browser styling for the full-footer hit area.
[Native gallery mount issue #2336](https://github.com/ewe-studios/ewe_platform/issues/2336)
Use the native Switch accessible name as its visible label. Add explicit label text only on the browser.
[Duplicate native Switch label issue #2337](https://github.com/ewe-studios/ewe_platform/issues/2337)
Use `/catalog/frame` for the interactive native catalog. The published Android package requires an update for the current Checkbox vocabulary.
[Published Android package issue #2335](https://github.com/ewe-studios/ewe_platform/issues/2335)

## Match Explorer evidence to the specific example

A registered detail and a passing outcome test verify only the exercised behavior.
A reference section can contain several examples. Dynamic rows can also share one behavior.
The [coverage checklist](checks/explorer-coverage/README.md) links reference settings and source labels to the audit of each distinct result.

## L1

Checking the stored fruit alone → a wrong label or an open locked picker can pass unnoticed.
Check both [visible outcomes](checks/explorer-coverage/02-settings.md#select) through the [domain language](WORKBENCH.md#skills).

## Check the target position before desktop input

The native tree includes offscreen cards. The Alert button center was 8,449 pixels down in a 935-pixel window.
Check the search text and the button center before clicking. A matching name alone does not prove reachability.
[Rapid typing](https://github.com/ewe-studios/ewe_platform/issues/2505) can still leave the draft and results out of sync.

## Compare the query and visible rows in the same window

Signed Server shows the draft `pear` with Apple and Pear after rapid typing.
When the driver observes each edit, Apple disappears at `pe`. All four comparison cases pass.
The default timeout message alone cannot establish that the window closes.

## Separate field rendering from formatting rules

The field integration check reads the decimal variant and precision from the rendered classes.
The unit tests pass raw values directly to the formatter. They cover valid drafts and rejected inputs.

## Keep the simulated window on its original thread

The simulated desktop window cannot move between threads.
The desktop registration runs the shared asynchronous Badge scenarios on the thread that owns the window.
Local and in-process Server each use a fresh fixture.

## Preserve the route before a keyboard action

Avatar restores a portrait after the user returns to the gallery and reopens the panel.
Check the initials after reopening. Press Enter once. Verify the restored image and the control that keeps focus.

## Keep state changes observable across fresh scenarios

Switch cases reproduce earlier changes during setup. They check the next accepted change against the cumulative count.
A disabled choice must retain its value and the count after pointer or keyboard input.

## Preserve the initial state across related examples

The first Slider setup reopens Options after locking. All 28 affected cases stop before the intended action.
The original path opens Options once. The corrected tests verify rejected focus and pointer input before Reset.
Tabs examples share a selected index. Restore the first choice before checking the next row.
A test can pass in isolation and still miss a state change from the previous action.

## Compare test names before removing the original functions

The count alone cannot detect an unrelated missing test. Compare the full registration sets.
The final comparison removes only the 32 original functions. All 655 new checks remain.
The [job timing review](checks/explorer-test-migration/headless.md#mac-discovery-and-job-budget) separates local execution time from hosted runner capacity.

## Check destination creation before checking exported bytes

An empty buffer can mean that a service creates an empty file. Count each destination creation call.
An invalid export must return an error, make zero creation calls and write zero bytes.
A valid export creates the output once and writes 100 data rows in the control case.
The export service needs the desktop feature. The desktop job can run the service checks without opening a window.

## Preserve test history after a split

A relative link stops working when a migration removes its test file.
Link historical results to the tested revision. Use a separate link for the current checks.

## Identify the source of a pin label

The desktop driver can find the document text and the visible pin by name.
The accessibility snapshot lists labels separately. It cannot identify which named control supplies the Pinned label.
[Issue 2523](https://github.com/ewe-studios/ewe_platform/issues/2523) tracks a lookup for the named control in the rendered tree.

## Check GridLayout placement after a drag

The dashboard shows Ready before a drag and after a drop on an occupied cell.
That message alone cannot prove that the cards stay separate.
The desktop driver also reads the positions of both cards. The shared scenario checks their order and separation.
The renderer check measures the available and occupied targets at two window widths.

## Check a rating change with Enter

The original Rating sequence selects five stars with a pointer before it checks Enter.
Both simulated delivery modes keep five selected when the driver omits Enter.
A second case starts at four stars and focuses the fifth star.
Both modes reject the missing action because the fifth star stays clear.
[Issue 2524](https://github.com/ewe-studios/ewe_platform/issues/2524) records the gap in the original check.

## Separate Image recovery from file resolution

The Image panel can show the right description while it selects the wrong file.
The shared scenarios read the visible position and description after each action.
The renderer checks the source, file availability and accessible names throughout the original navigation sequence.
The historical desktop fixture uses an in-process service. It cannot establish that signed delivery works.

## Check all rejected Button inputs on one panel

Separate input checks show which activation the control rejects.
A second check must also preserve the accumulated count after the original sequence.
The setup tries Enter on Locked and Finish. It then clicks Locked.
The final click on Finish leaves the count at zero.
The renderer measures each background after the same rejected inputs.

## Keep the NumberInput setup with the example

Each named action uses the preceding steps as setup. The shared example states the expected value beside the action.
The desktop driver handles window sizes, redraws and pointer positions.
For a disabled control, the driver captures the pointer target before it tries to focus the control.
This preserves the original click position even if the focus attempt changes the layout.

## Distinguish a date draft from the confirmed value

The first endpoint changes the draft. The committed value stays unchanged until confirmation.
The DatePicker scenarios check the draft, the availability of Confirm and the result after Escape separately.
The renderer checks the accessible selection for the dates in the open calendar.

## Check the Tree menu after each command

A menu can open correctly the first time and keep state from an earlier command when it opens again.
The shared setup checks the target and the closed Copy submenu after each reopen.
The renderer checks the accessible roles after the same commands.

## Keep the date and the event count distinct

An unchanged date alone cannot prove that a disabled day emits no change event.
The migrated tests preserve their original dates. The specific 4 March example and the event count need separate evidence.
The Calendar weekday link now uses the revision that contains the original test at the recorded line.

## Share boundary behavior between window sizes

The same Escape action returns focus to the trigger at both widths.
The desktop fixtures select the window size. The shared example defines the actions and expected focus once.
The exact position of the bounded and free panes remains a renderer check.

## Check the Sidebar state at the time of measurement

A route can keep its selection when focus moves to another item.
Check the route and focus independently. The renderer measures the expanded rail on each side.
These measurements leave the collapsed right rail unchecked.

## Check the opener after each Dialog closes

Escape in the second dialog must return focus to its opener in the first dialog.
Cancel in the first dialog must return focus to the original opener and keep the draft.
The desktop integration test checks the host focus order separately.

## Compare Input results in the same build

The older executable confirms the starting behavior. A single build runs the originals with their replacements to establish parity.
The unit tests keep the decimal and pattern rules. Desktop tests check editing, focus, masking and layout.

## Check the selected record after a sort

Sorting moves a row. Its position cannot identify the selected record.
The shared checks follow the selected name and mark. The desktop checks read the accessible row.
The export tests use a memory destination. Native file selection still needs a device check.

## Keep Chart guide values tied to their report

The same navigation steps apply to both years. Each year supplies its own expected values.
The driver locates the first mark before dismissal. Hover must restore the label that the user first read.

## Preserve the original Button window

The Save fixture sets the window height to 760 pixels. The original Button options use the default height of 900 pixels.
The fixtures now share the gallery opening steps. Only cases that require a specific size resize the window.

## Distinguish action frames from keyboard input

A frame check reads the file size and verifies that Cancel removes the Share dialog body.
The simulated keyboard check observes focus after Cancel, Close and Escape.
The Explorer plan owns the gallery navigation workflow. Story 108 describes market prices.

## Inspect browser frame application after a successful response

The browser removes the old story before it applies the new catalog.
An unsupported property can stop the replacement after the network request succeeds.
Check expanded and collapsed state separately. Keep the slider available on web clients that support its properties.

## Compare card labels and story headings separately

The card uses a short title. Opening the card displays a longer heading.
The translation loop checks each string in its own location.

## Preserve the browser session where state matters

Each single action has its own setup. The translation traversal needs one session to verify state across all four languages.
The isolation test needs two documents in the same service. A successful retry cannot prove reliable browser shutdown.

## Count registrations by the test target

An integration helper can run from the browser acceptance target. Its directory alone cannot establish which command runs it.
The review separates the 142 frame registrations from simulated input. It checks the actual feature gates.

## Choose search inputs that still match the intended rows

The component catalog now matches several descriptions for `z`. The term `check` matches Checkbox and Spinner.
The empty query example uses `~` so one Backspace clears it. The single result example uses `checkbox`.

## Measure the native search field before returning its size

The native search bar stops the application when it receives infinite width.
The compressed fit gives 393 by 56 points. The expanded fit gives 10,000 by 56 points.
An explicit width of 320 points stays at 320 points.

## Preserve observations in one Explorer session

A replay that checks input success alone can miss changed results after a related route.
The Sample route integration tests use the shared steps to read observations after each input in the same session.
The scoped executor keeps a native desktop session on its owning thread.
The scroll tests read the restored query, focus and measured position.
The mixed checkbox replay reads the accepted count, selected files, accessible state and returned focus.

The original and replacement test names identify separate sets. Compare both sets to detect accidental removal of unrelated tests.

## Match the simulator app to the source revision

The installed Local app predates the Japanese label change. A test runner rebuild alone cannot update the app.
The signed Server route verifies the focused command separately from the catalog return.

## Keep the opening section with the document

A direct language link starts in Stories. A normal catalog link starts in Components.
The return action preserves the section and language of that document.

## Separate discovery totals from execution totals

Discovery checks the names that the test runner can execute. The last route run executes 624 of the 3,480 registered tests.
The remaining tests need a full run to establish the total time for the desktop job.

## Use the physical cache path for the fixture generator

The fixture resolves the same cached generator source through its physical path.
This avoids the relative template error without changing the shared registry link. The general build issue remains open.

## Gallery assignment format

The old table reader returns zero keys after the move to numbered stories.
The Gallery table gives membership. The earlier Explorer table gives display order.
Seven controlled changes fail the relevant checks. See [issue 2564](https://github.com/ewe-studios/ewe_platform/issues/2564).

## Apple catalog layout

The initial stack measures every interactive preview before it shows the catalog.
The native Apple list places each of the 84 cards in its own row.
One viewport handles scrolling. Search replaces the named list and keeps the field active.

## Editor reference sources

Kit uses a pull request patch for Diff. The two editor stories share a Rust project overview.
A short project brief cannot verify syntax, line alignment or the navigation between changes.
The Apple check also records rapid search text loss and the signed Checkbox limit.

## Specify List, Editor, Editor Diff and Diff against Kit

Editor Diff compares two read-only documents with changes on lines 10, 38, 44 and 51. Diff folds context independently of file disclosure. List hides three section indices.

### Validate each source line before copying

A selection from line 1 through line 3 can contain 1, 1 and 3. The count alone accepts that invalid selection.
[Issue 2936](https://github.com/ewe-studios/ewe_platform/issues/2936) tracks this case. Require consecutive numbers on the selected side.
Lowercase conversion can change the byte length of a character. Return match ranges in the original text.

## Explorer design history

Commit 780e694a2 adds the approved prototype. Commit f4220cd22 removes its navigation plan during story reorganization. The prototype survives under design/gallery.

## Follow the rendered example

Kit supplies six avatars to the first group. The default limit shows three.
The second group shows five and an ellipsis. The Explorer repeats a single portrait and adds an unrelated third row.
The visible result depends on both the example and the component defaults.
A successful document check cannot verify the application. Test the running controls and compare each visible result separately.

## Separate gallery controls from application examples

Kit shows one illustration in Image. The application example supplies image navigation.
Message places Retry under the failed response and Open beside the file.
Speech keeps the temporary transcript separate until the user stops capture. Cancellation discards the pending words.
A direct choice in Color changes that rating alone. A later change in Default updates both ratings.
Check the motion setting before comparing a moving highlight. Check the stationary text separately with reduced motion.
The List example starts with 100 companies. The last full batch brings the total to 6,100.

## Desktop image and layout checks on 16 December 2026

The Avatar checks can read the correct image files before the window draws the portraits.
Check the first frame after loading and check again after a theme change.
A correct dot count does not show where the dots appear. Check each dot against the preview bounds.
A long source line can extend past the next column. Check both column widths and copy the last character after scrolling.

## Gallery and application workflows

The Breadcrumb workflow requires a Home selection before input. The Kit example starts without a selection.
The Bubble workflow accepts a visible reaction after input. That observation cannot detect a wrong action or count.
Read both the gallery specification and the executable workflow before accepting a component.

### Settings and forms desktop checks on 22 December 2026

Three setup rows contained checks that had no separate example.
Replaying When and Then inside Given hid this problem.
A later action can replace text or move focus. Record the actual result immediately.
Compare the saved results in Then. Give each distinct outcome its own name.
The desktop host keeps a reference count on one thread.
The test awaits driver setup and runs the native actions on that thread.
The shared text helper also asserted focus during setup. The driver now reports the focus result to the scenario.

### Save preview in the Button catalog

The Button gallery has Press me. The application preview has Save and Finish.
The preview hid the status and activation count by keeping only the first two rows.
Keep both labels with the application controls. Search the catalog before sending Enter or a pointer click.
Check the original messages and count after each action.

### Check proportions separately from content

Both Breadcrumb frames measure 854 by 57 image pixels. The two paths share a center but occupy different widths.
Bubble uses 680 of the 854 image pixels for messages. Consecutive messages use smaller gaps than different groups.
A check that counts messages alone misses both spacing errors.
Measure image coordinates from the stated origin. Use the source for states outside the captured area.

### Native observation and gallery scope

The Dock driver can find the panel by its description and Back button.
Collect the panel controls before checking each group. A missing group then has a specific failure message.
Check the children of All files. A matching label can control a different group in the application preview.

### Separate navigation, captions and layout

Confirm the open panel with its description and Back button before checking the title.
The Form and GroupBox recheck confirms navigation. The combined request alone cannot identify which selector fails.
Record the window, action, expected roles and observed values. See [issue 2596](https://github.com/ewe-studios/ewe_platform/issues/2596).

The earlier snapshot in `.artefacts/kit-spec-review/caption-audit.md` shows independent interaction cases in both modes.
A failed caption can still stop later measurements in the same case.
At that point, Badge and Collapsible lacked independent full layout checks. Badge now has separate checks.
The snapshot also shows gaps in frame measurements for Calendar and ColorPicker.
Check captions separately so each layout and action can report its own result.
Registration alone cannot confirm a pass. See [issue 2597](https://github.com/ewe-studios/ewe_platform/issues/2597).

### Isolate each gallery action

Use one action in each `When` step. A single line can hide several actions.
Put the starting state in `Given`. Use a separate example for each size change.

Check that the Size menu opens before comparing colors at a different size.
If the menu is absent, report the missing menu and leave the color comparison untested.

## Live desktop connections on 20 December 2026

A new service cannot reuse the document signature from the previous service.
Send the public page name without a signature on first contact. The server validates the page and creates a session.
An empty signature still requests verification. This caused three test failures until the fixture omitted the signature.
The restart check delays an old reply. The new page stays visible after that reply arrives.
The desktop binary contains its native theme. Restart the desktop when that theme changes.

## Chart Replay on 21 December 2026

A named scroll view can still lack a retained handle. Six motion checks first fail with `Missing offset`.
Keep the Replay button outside the view and retain the scroll position when the panel content changes.
The lower scroll limit can put a plot above the viewport. Check visibility before using a drawing measurement.

## Chart card heights on 21 December 2026

The chart data table previously increased the Visitors card height to 6246 points.
Keep a complete accessible alternative outside the visible drawing layout.
A 15-point inset lets a second card fit at 607 points. Measure both insets at each column change.

### Distinguish references from results

The file scan cannot check the execution of a scenario. A shared example can run under another component name.
Check each [unresolved reference](checks/acceptance-rework/2026-12-21/references.tsv) against the test registration and the original example.

## Visitors guide on 21 December 2026

A correct table does not prove that the user sees both curves or both values on a date.
The earlier pointer guide picked one value by distance. A shared date guide needs both marks at the selected horizontal position.
The desktop accessibility snapshot reconstructs the view without transient pointer state.
Read the tooltip and both points from the same painted frame. Keep the table check independent.
If archives share a target, refresh the build script and media list after the previous archive finishes its build.
An earlier refresh can leave stale input paths in a queued build.

## Circular chart inspection on 21 December 2026

A rounded share cannot supply the source count for a tooltip.
Use the original value to calculate the sector angle and the percentage shown to the user.
A ring needs a radial hit test. Distance to a rectangle center can select an empty hole or gap.
Text placed outside a drawing can have zero width. Reserve a label area before placing the text.

## Shaded bar guides on 21 December 2026

A pointer above a short bar can be closer to a neighboring bar.
Compare the horizontal distance for columns and the vertical distance for rows.
For a diagonal transition, project both corners on the full plot. A repeated gradient restarts the light color on each bar.


## Radar inspection on 21 December 2026

Distance to the nearest score can select the wrong dimension near the center.
Compare angles and draw both product readings on the selected spoke.
Keep the Product Score table independent of the preview visit count.
A point on the outline has a direction and a distance. Check both against the reference.

## Radar grid color on 21 December 2026

The window can change appearance without replacing a drawing.
Resolve the ring and spoke colors at paint time.
Read the actual color sent to the painter after the theme changes.
Keep the two product series independent of the grid color.

### Chart pointer text and preview independence on 21 December 2026

A keyboard guide identifies a node by name. Its name alone cannot verify the pointer amount or line break.
The painted guide originally returned only Automotive for both years. The mapped value now comes from each node.
An unchanged radar plot also passes if Update does nothing.
Check Tuesday before each comparison. Then compare both independent product profiles.

### Monthly chart amounts on 21 December 2026

The original bars reused their keyboard summaries as pointer text.
This repeated each signed cash amount. It also omitted the year and the line break.
Give each column a separate pointer reading. Keep the signed summary available for keyboard users.

### Check the pointer and the summary separately on 21 December 2026

Signups can have the correct January count and still show the wrong format.
The summary needs the count. The tooltip also needs the series name on the next line.
Use the named bar to read the painted tooltip and keep the Replay check for the summary.

### Annual chart comparisons on 21 December 2026

Positive area proves a band exists. Its endpoints, width and color need independent visual checks.
A working keyboard guide cannot establish that pointer input selects only node rectangles.

## Visitors by Device • 21 December 2026

- Individual segment readings lost the other counts. A shared column reading now supplies all four amounts and the daily total.
- The plot ends before the date labels. A pointer over a label clears the previous reading.
- In the simulated desktop, an 840-pixel window shows two cards per row. A 600-pixel window gives a single wider card.
- The first legend used 51 pixels for two rows. Two 15-pixel lines and a 12-pixel gap fit the existing 42-pixel header.

## Automotive flow guides • 21 December 2026

- The nearest mark included ribbons. A pointer inside a ribbon kept the reading visible.
- Test each pointer position against the rendered node rectangle. Keep the complete list for keyboard guides.
- The first keyboard target is a ribbon. Automotive is the first pointer target after the twelve links.
- The ribbon endpoints identify the connected nodes. Changing only the alpha byte keeps the paths fixed.

## Read the caller’s chart data before hover • 21 December 2026

- The public radar and bar components already expose named summary text. The Tuesday preview checks a different action.
- The radar chart places its summary after the product rows. The bar chart places its summary first.
- Find each summary by name. Read both again to detect changes in the input or text.
- An isolated test copy retained Alpha 88 and removed the deficit signs. Both checks rejected those changes.

### Compare statement periods and headline weights on 21 December 2026

The report amounts match the approved table. The complete headlines also match the annual reference.
The former prefix check missed the emphasis difference. Both modes resolved the finding to weight 500.
Kit uses 600 for all findings, including monthly revenue. Check the shared style and keep the notes muted.
A resolved weight does not show how a platform font draws each letter.

The style check found 37 named findings for 38 cards.
Net Cash Flow took the generic summary path and showed a separate total.
That path left the period and the note empty.
Use the calculated total in the visible finding. Keep the separate value with the accessible readings.

The first correction tried to read the total from the parent text element.
The template puts that text in a child, so the read failed in both modes.
Pass the calculated value directly to the caption. Keep the original numeric reading for Replay.

## Annual diagram captions on 21 December 2026

The old diagrams gave names and amounts to pointer tooltips. Neither diagram painted permanent captions.
The first desktop check found zero of the 37 required lines in 2025.
The pointer now uses the same measured node rectangles as the drawing.
The name can end in an ellipsis while the accessible reading and tooltip keep the full text.

An 863-point window put each statement on its own row.
Its 541-point plot could not test how the captions fit a narrow column.
Use the 953-point reference window and measure the main panel before setting its width to 608 points.

The shared Sankey check linked page 17 twice. The verifier counts each image link.
Keep one image link and refer to it from the other steps.

## One zero line for Net Cash Flow • 21 December 2026

- The editable visits preview uses Monday and Adjustment. It cannot verify January, June or August in Net Cash Flow.
- A test copy moved the deficit origin by two percent of the plot height. The summary stayed correct.
- Both desktop modes detected a 5.28 pixel difference at width 607. Compare each origin before comparing lengths.

## Keep the Chart runs separate

The desktop checks continued while the annual diagrams changed.
A copy of the test executable keeps each run on one revision.
Compare the complete test names and results before adding the totals.
The original navigation checks cannot establish whether the later captions fit.

## Projected ribbon edges on 21 December 2026

The caption test measured labels and rectangles. It did not check the connection between each rectangle and its ribbon.
Subtracting the node width from a stored right edge changed the last bit of the source position.
The first column started at `0x3e4ccccd`. Reversing the addition gave `0x3e4cccce`.
The diagram now stores the projected position of each edge.
The ribbon uses the same position as the node. This keeps the exact equality check.

### Check what the reader can see when scrolling

A card can have bounds outside the viewport. Its place in a list cannot prove that the reader reached it.
Check the scroll offset and each visible heading after wheel input.
A transparent rule preserves the gap between groups. Check the paint in that gap as well as the spacing.

## Check each end of each annual ribbon

The six caption checks passed even when the ribbon source missed the exact node edge.
The corrected checks compare both source and destination accounts for each of twelve flows in each year.
A repeated check of the same 38 test names separates the projection correction from later gallery changes.

## Keep the sign color with the reading • 21 December 2026

- A correct amount in a hidden text row does not prove the label is visible.
- The public bar chart defaults to blue for positive values. Net Cash Flow supplies its own green and red palette.
- The default Kit theme uses the same sign colors in both modes. Apply the mark color to the pointer amount only.
- The signed axis includes zero and both requested limits. Expand the range when a value falls outside it.

### Measure the Kit columns at their settled scale (#2804, #2864, #2865)

The original bars used the largest amount as the top of the plot.
Kit reserves space for labels and rounds the upper limit.
The January bars used 164.84 points for revenue and 220.17 points for signups in Explorer.
The settled image shows about 81 points for revenue and 114 points for signups.

Read all resting gradients before the first pointer move.
Reading each gradient after the first move mixes resting and dimmed colors.
The renderer snaps the four edges to device pixels and splits a rounded rectangle across paint masks.
Match the edges and combine those masks to read each corner once.

## Read all eight device stacks on 21 December 2026

Counting 32 segments cannot detect a wrong segment value.
The checks compare heights with the daily table and read the tooltip for each date.
The isolated negative check used the device tests on `7303d229c`.
Changing only the final Watch count to 52 gave a total of 789.
Both modes rejected that reading. The first Desktop segment also revealed the changed scale.
Its height was 222 divided by 789 instead of 222 divided by 788.
Restoring the original input gave 51 and total 788.

## Verify a pointer move between charts • 21 December 2026

- Separate sessions discard the first guide and can hide a stale reading.
- Keep both plots visible. A scroll between readings can clear the first guide before the pointer reaches the next plot.
- Read the visible channel label and measure the sector arc. Its midpoint stays inside the sector when the chart changes size.

## Compare three bar cards on 21 December 2026

Checking the cards separately did not prove that readers could compare them during one visit.
Changing the regional note to “One shade for all” made both comparisons fail.
Restoring “One shade per region” kept the stored finding and its note available after scrolling to Signups.

### Read the rendered Chart page (#2866, #2867)

The catalog and the desktop page shared one description. That description told readers to update a series.
Keep the editing hint in the catalog so the search terms and preview stay available.
Read the translated gallery introduction separately.

The review found two incomplete trend sentences. It also found different punctuation in the Signups note.
Compare each complete headline with its own note. Read both below the plot while the row is visible.
A missing separator can leave every card in order. Measure the paint between groups to detect it.
A layout box cannot show whether a long caption ends in an ellipsis. Check the rendered letters separately.

## Follow the first visible drawing frame • 21 December 2026

- The original radial transform moved all six spokes and four rings to the profile center.
- A label can precede the drawing in the layout. Both need the same start time, plot name and Replay cycle.
- A clock that starts at registration can finish before an offscreen chart comes into view.
- Check the position and data while the drawing changes. A settled screenshot alone cannot show a missing fade.
- A leader line finishes with 85 of 255 opacity levels. The text finishes at 255. Check each separately.

### Chart label widths (#2875)

The named text reports the full source string even when the renderer draws an ellipsis.
Read the shaped text, line breaks and glyph positions after the platform lays out the label.
Use the measured line widths and heights to check the available space.
Natural wrapping restored the words but pushed seven notes outside the cards.
Keep caption height and use the remaining space for the plot, as the reference does.

### Chart setup and saved results (#2878)

A scenario can use the right step order and still hide a comparison in a helper.
The original Chart setup opened the detail and checked its title. Replay preparation also checked settled bars and the toolbar.
Follow each call from a setup step. Store the observation before another action changes it.
Compare the first guide before pressing Right. Compare the selected flow before advancing to the next one.
The same rule keeps the preview checks at seven, nine and seven visible in their own steps.

### Annual drawing height and class order (#2875 and #2879)

The diagram uses a 264-point coordinate system. Shrinking the plot to 244 points changed the node centers and gaps.
Flexible margins alone left a 246-point plot. The 2025 center was still 139.77 points.
A temporary probe measured zero vertical padding, two 15-point margins and no gaps.
It found no shrink setting on the drawing. Replay wrote a second class attribute and replaced the layout class.
Use one class attribute for layout and animation. Let the two margins shrink while the plot stays fixed.
A title and period use 42 points. Two wrapped footer lines per label use 80 points together.
The 400-point card then has 12 points available for both margins after the plot and borders.

### Chart source and image comparison

The same monthly counts can produce different step positions. The same prices can produce unwanted point markers.
Read the original series settings and the renderer defaults together.
The 2024 fixture includes changes that the Kit renderer hides. Only the 2025 statement shows signed changes.
Check each ribbon at both ends. Equal opacity alone cannot show whether its color changes.

## Visitors curves and guides (#2880)

The Kit uses four neighboring values for each smooth interval. It repeats the endpoint at the first and last interval.
Read the data scale from the daily samples. A smooth curve can rise above its highest sample between dates.
A clipped diamond shifts the center of its bounding box. Use the intersection of its two axes to position the guide.
The desktop renderer can divide a rounded shape into a center and edge strips. Read all strips for the corner radius.

### Annual diagram paint (#2883 and #2884)

The two annual fixtures match the reference file byte for byte.
A flat source color hid the transition into the receiving node.
Read the receiving color where the ribbon meets the node. Preserve the opacity on both ends.
The annual headline sat 15 points too high. Flexible gaps return it to the reference position without moving the narrow footer outside the card.
Issue #2885 tracks interior caption collisions separately. Moving nodes would change the reference geometry.

### Measure the annual plot separately from the footer (#2883)

Matching the footer position alone leaves the plot too high.
Measure the top of the plot from the card border.
Move the space around the plot. Keep node centers and link endpoints within it unchanged.

### Bar and candle grids (#2882)

The Kit places the grid on the value axis. Sideways bars need vertical lines.
Net Cash Flow uses an interior zero axis. Drawing over the minimum would add a line below zero.
The custom stack bypasses Replay. It still needs its grid before the drawing routine returns.

### Chart axis and line review (#2881, #2882, #2883)

The previous tests confirmed the counts and values. They did not check the painted dimensions.
The old Deploys markers measured 18.46 by 11.52 points. Intraday Price showed 312 markers before hover.
Active Subscriptions started at 69.1 percent of the plot height. Its horizontal span excluded the ends.
Revenue and Signups had no named month labels.

The new driver records each painted path, stroke width and horizontal grid row.
The same driver reads the labels before it requests a guide.
The checks compare the saved readings with the Kit values and positions.
The opt-in line frame keeps the old line scale for unrelated charts.

The half-width endpoint cells wrapped December. Reserve 24 points for each outside label and align them with the plot edges.
A clipped polygon can lose a point radius at either side.
For the horizontal center, use the top and bottom vertices. Use the left and right vertices for the vertical center.
Keep the visible dot diameter at eight points.
The guide uses the same center. The test points inside the painted marker because the right hit boundary excludes the edge.

The first minute now starts at the left plot edge. A pointer at one percent of width reached 09:34.
Use the first visible interval to reach 09:30. Keep the last available minute at 14:41.
The headless font wraps long notes. Signups lost 11 points of January bar height when its footer wrapped.
Let the space around the footer compress before the plot does.

### Match the value scale and the time labels (#2880)

The grid alone cannot prove that the curves use the correct scale.
The old scale used 92 percent of a 240-point plot. That gave the Visitors samples 220.8 points.
Kit reserves ten points above the samples. The values use 212 points of the 222-point grid.
Both edges of each filled area need the same value scale.
The old comparison used 16 flat bands. One continuous fade per year keeps each curve at full width.

### Crop native chart captures from the window edge (#2880)

A change in window shadow moved the crop by eleven points.
The affected images measured 2506 by 2070 pixels instead of 2374 by 1938.
Adjust the crop from the measured window edge before comparing the card layouts.
After alignment, the local and signed crops matched for the dark opening and both themes of row 17.

## Desktop catalog search, issue 2505

The desktop writes each key to its draft before it checks for an outstanding action.
The draft can show `chart` while the catalog still uses `c`.
The Chart link alone does not prove that the catalog removed Checkbox and Switch.
Check the accepted query and the matching cards. Use the current field state for the next action.
The simulated window belongs to its creating thread. Its driver runs the asynchronous scenario on that thread.

### Separate annual account readings (#2885)

The reference reserves caption space at the plot edges. It does not compare neighboring captions.
Moving a whole label block preserves line order and spacing.
A short account name can still collide with an amount in another column.
Measure each line and keep the full account available on hover.
A six-point side gap leaves 43.2 points on the narrowest plot. Even a zero gap cannot fit a 54-point reading.
The proportional estimate fits most readings. Measure the adjacent size to account for rounded glyph widths.
Use a bounded search to the nearest fitting hundredth of a point when the estimate needs correction.

#### Measure the sign position after shaping (#2885)

The 8-point Mac font needs 44.293 points for the largest change. The column has 43.2 points.
Measure the start of the sign and the end of the arrow in the painted line.
Only the excess advance comes from the space between them. Keep the 6-point distance from the node.
Recheck the next larger size to catch unnecessary reductions on other lines.

### Compare the Chart surface separately from the plotted colors (#2892)

The Kit card uses its parent background. The native Chart class set a lighter dark background.
The same class applies to the chart families. It has no uses outside Chart.
A change to the dark surface preserves the source colors of the plotted series and the light surface.

### Chart monthly lines and areas (#2804, #2882, #2883)

The old monthly field inset each endpoint by four percent. This moved the December guide inside the plot.
All eight baseline checks failed on that position. Both delivery modes had the same error.
Fixed-width tick columns used the center of each column. Half-width edge columns align the labels with the plot ends.
The window shadow can change when a different window receives focus. Use the first opaque pixel to measure the content origin.

### Measure each time plot and its label row (#2880)

The resize check applied a common 240-point height to the two time plots.
The area correction moved six points from the plot to the label row.
The combined frame still measures 267 points.
The reference height check must distinguish these two plots from the monthly series.

The Intraday Price note wraps at 246 points of available width.
A second 20-point line reaches past the card edge if its start remains at 362 points.
Two 18-point lines end at 398 points. This leaves room for the border.

### Keep the monthly notes inside the card (#2883)

The Active Subscriptions note needs two lines at 246 points of available width.
A note starting at 362 points crossed the card edge by two points with the previous line spacing.
Sharing the 18-point spacing with Intraday Price leaves the full wording visible. The plot and finding do not move.

### Story 102 — Compare the plotted values as well as the frame (#2804)

A 608-point pane gives the two cards 576 points after side margins. Exclude the window shadow when comparing modes.
Matching horizontal bounds can hide a vertical error. The recurring revenue line spans points 100–155 from the top.
The reference spans points 92–148. Check the value scale separately from the rounded monetary labels.

### Story 102 — Check full readings on hover (#2885)

The [Kit chart](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/chart/sankey_chart.rs#L687-L720) limits the space for labels on each side.
At 246 points, each side gets at most 20 percent of the plot width.
The six-point node gap leaves 43.2 points for the label.
An ellipsis on a name such as Automotive is expected when the name exceeds that space.
The [numeric measurements](stories/102-chart/checks/04-acceptance/annual-measurements/spacing.tsv) show how the complete figures fit.
Use `annual_narrow_captions` and `annual_platform_captions` to compare all 26 hover readings with the source names and amounts.

### Story 102 — Chart scales and narrow cards (#2896, #2875, #2883)

The [Kit line](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1104-L1124) requests four date labels.
The [scale calculation](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/chart/mod.rs#L194-L222) uses the data range.
The former upper bound of 56,000 lowered every sample. The largest monthly value is 53,464.
Read the twelve positions separately from the rounded dollar labels.

A 608-point pane gives each card 246 points for text after borders and padding.
Both desktop modes split four Monthly Revenue dates and one Monthly Recurring Revenue date.
Six axes overlapped January and February by 3.80 points. November and December overlapped by 6.13 points.
Measure the painted letters and the gaps between labels.

The fixed header pushed the regional legend 63.5 points into the plot in both modes.
Allow the complete legend to move below the title. Check each name and swatch against the plot.
The comparison text fits alone. Include the gap and the arrow before calculating the side insets.

The desktop detail renderer reached 104 lines. Seven components use the same keyboard focus style.
Select that style in `desktop_viewport_class` and keep focus and scroll behavior in the renderer.

### Story 102 — Measure the regional key rows (#2883)

Checking the bottom of the legend detects a collision with the plot. It misses crowding beside the heading.
At the reference width, four keys fitted beside the heading with only one point to spare.
The [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L403-L419) sets separate gaps inside a key and between keys.
Use six points between a swatch and its name. Use twelve points between keys.
Two 16-point lines and one 12-point gap fit the 44-point space below the period on narrow cards.
The regional text style leaves pie legends unchanged.

### Measure Chart movement separately from selection (#2897, #2900)

A correct tooltip can accompany a stationary dot. Read the painted dot and ring at the same time.
The desktop renderer can round opposite edges independently. Compare the measured diameter within one device pixel.
A tooltip key can have the series color. Use the path between the two readings to distinguish it from a marker.

Equal horizontal distances previously selected the first sample. Kit rounds half a step toward the later sample.
Compare the positions on both sides of the midpoint and at the midpoint itself.
Keep the readings for all series at the selected position.

### Measure the radar tooltip against the ring (#2904)

The reading can be correct while the tooltip covers the score.
Measure the painted panel and each ring in the same frame.
Subtract the ring radius from the distance between its center and the closest point on the panel.
A negative result means the panel covers part of the ring.

### Capture motion and settled markers separately

A desktop screenshot can show the previous position just after a pointer event.
Use the controlled clock to check travel and reversal. Use native images to check ring visibility and tooltip placement.
Keep the selected point active during capture. The original review driver cleared it before each image.

### Check the selected score and its neighbors

The signed radar review confirms that a tooltip can clear every marker and still hide a nearby grade.
Check the badge and the full dimension name separately from the active ring.

### Measure radar names and badges separately (#2907)

The ring had eight points of clearance while the tooltip covered Reliability and its badge.
Check each named label and badge against the same painted tooltip.
A negative gap on both axes means the rectangles overlap.
A short radar reading fits between the two rows of names and grades.

### Use the session interval for the selected band

The original chart reserves 40 percent of each session interval for spacing.
The selection uses the remaining 60 percent up to 30 points, independent of the candle body ratio.
Check the painted band against the wick and plot limits. A correct tooltip alone cannot confirm the selection width.

### Measure selection during movement

A settled image cannot show when a sector moves. The previous pie chart changes the other slices on the first frame.
Both desktop modes show an immediate opacity change from 255 to 165.
Sample the first frame, the next position and a change in direction with the same clock.
The gradient example can show the correct January tooltip without a selection band. Check the band separately.

### Profile desktop idle CPU and memory (#2971)

Side-by-side comparison shows `component_explorer --desktop` uses ~99% Central Processing Unit (CPU) and ~165 megabytes (MB) Random Access Memory (RAM) while idle.
In the same test, `gpui-component-story` uses ~0.2% CPU and ~120.8 MB RAM.
Check `backends/foundation_ui_native/src/desktop/host.rs` for an active redraw loop or timer poll during idle frames.
Check `component_explorer` view and asset retention as well.
Profile this behavior with `letsimprove` after component parity work finishes in [issue #2971](https://github.com/ewe-studios/ewe_platform/issues/2971).

## Host rendering, color profiles, and font findings on 25 December 2026 (20:04 +01:00)

### Replace `O(N^2)` root scans and `u32` scroll keys (#2983)

`Surface::render` previously ran Depth-First Search (`DFS`) scans from the root node for each painted element (`O(N^2)`).
Carrying `RenderScope`, `RenderAncestors`, and lazy `RenderCache` down the render pass reduces traversal cost to `O(N)`.
Incremental `PlacementKind::Swap` updates previously allocated a new `u32` node identifier and reset the `ScrollHandle` state.
Keying scroll handles by `ScrollKey` and restoring offsets before `prepaint` keeps `List` and `VirtualList` scroll positions steady without flicker.

### Account for Display P3 color profiles in golden references

The `17-colorpicker.jpg` golden reference embeds an Apple Display P3 International Color Consortium (`ICC`) profile.
Decoding the reference without Display P3 to standard Red-Green-Blue (`sRGB`) conversion shifts indigo swatches (`DeltaE 1.01`, `DiffPct 7.5%`).
Compare color-sensitive captures in a consistent color space or convert embedded Display P3 profiles before pixel comparison.

### Review `nsh` font rendering pull requests

`.workbenches/foundation_ui_platforms/todo.md` records five `longbridge/nsh` font rendering pull requests (`#6825`, `#745`, `#3974`, `#3655`, `#5661`) for `#3026`.
Inspect those changes when implementing the shared Cascading Style Sheets (`CSS`) font-stack resolver, `skrifa`/`wuff` font decoding, and emoji cluster splitting.

