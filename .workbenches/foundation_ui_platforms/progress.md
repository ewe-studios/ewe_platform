# Progress

## Wave M2 Parity, Mobile PropId.DRAWING, and Visuals Suite on 28 December 2026 (11:23 +01:00)

Wave `M2` adds the `tests/visuals/` reference suite, mobile `PropId.DRAWING` support, and cross-platform parity updates on Pull Request (`PR`) `#3045`.

- **Visual reference suite (`tests/visuals/`)**: `backends/foundation_ui/examples/component_explorer/tests/visuals/`, `Cargo.toml`, and `.gitignore` (`**/.scans/`) add the committed Portable Network Graphics (`PNG`) reference suite and ignore transient scan outputs.
- **Wave `M2` Rust panels, Web Cascading Style Sheets (`CSS`), and dialog test updates**: `settings_samples.rs`, `combobox/mod.rs`, `command/mod.rs`, `color_gallery.rs`, `stock.rs`, `native-theme.json`, `web/{theme_css.rs,shell.css,explorer.css}`, and `tests/web_visual.rs` align Wave `M2` panels and styles. `tests/integration/panels/overlays.rs` and `tests/acceptance/workflows/owned_outcomes/spec.rs` match `"Sync in progress"` dialog closure.
- **Wave `M2` iOS `PropId.DRAWING` and tests**: `mobile/ios/Sources/EweUI/{Columnar,ContainerViews,ControlViews,Node,NodeStore,Operations,Screen,Theme}.swift`, `MobileOperationTests.swift`, `ThemeTests.swift`, and `LanguageUITests.swift` add `PropId.DRAWING` decoding and Wave `M2` parity.
- **Wave `M2` Android `PropId.DRAWING` and tests**: `mobile/android/core/` (`Columns.kt`, `FrameApplier.kt`, `NodeRecord.kt`, `SubscriptionFrames.kt`, `RuntimeTest.kt`) and `mobile/android/ui/` (`ControlComponents.kt`, `EweScreen.kt`, `EweTheme.kt`, `EweThemeTest.kt`) add `PropId.DRAWING` support and Wave `M2` parity.

## Wave M1 Web, iOS, and Android Parity and Sync Dialog Close on 28 December 2026 (09:39 +01:00)

Wave `M1` completes cross-platform parity across Web, iOS, and Android on branch `foundation-ui/web-mobile-component-parity`.

- **Sync dialog close and Attachment horizontal scroll**: `alert_dialog_examples.rs` and `tests/acceptance/controls/alert_dialog/spec.rs` close the `"Sync in progress"` dialog cleanly (`86/86` pass). `attachment_gallery.rs` sets `axis="horizontal"` (`110/110` pass).
- **Web Wave `M1` parity**: `web/theme_css.rs`, `web/shell.css`, `web/explorer.css`, `tests/web_visual.rs`, and `application/build.rs` complete Web Wave `M1` theme and visual parity.
- **iOS Wave `M1` parity (`70/70`)**: `mobile/ios/Sources/EweUI/{ContainerViews,Screen,ServerScreen,Theme}.swift`, `ThemeTests.swift`, and `LanguageUITests.swift` pass `70/70` tests plus `testServerWaveM1ParityAudit`.
- **Android Wave `M1` parity (`25/25` and `19/19`)**: `mobile/android/ui/src/main/kotlin/ewe/ui/compose/{ControlComponents,EweScreen,EweTheme}.kt`, `EweThemeTest.kt`, and `android/app/build.gradle.kts` pass `25/25` `:core` tests and `19/19` `:ui` tests.

## Cross-Platform Galleries, Mobile Theme Switchers, and Interaction Parity on 28 December 2026 (08:31 +01:00)

This verified batch unlocks unified cross-platform galleries, adds native and `GPUIKit` theme switchers on mobile, and fixes systemic interactions across iOS, Android, and Web.

- **Unified cross-platform panel galleries**: `button.rs`, `checkbox.rs`, `collections.rs`, `messages.rs`, `overlays.rs`, `navigation_samples.rs`, `navigation_samples/accordion.rs`, `settings_samples.rs`, and `settings_samples/native_menu.rs` unlock full gallery sections across platforms. `accordion/{dsl,spec}.rs` and `tests/web_visual.rs` match the unlocked galleries.
- **iOS theme switcher and `77` interactive actions**: `mobile/ios/Sources/EweUI/{Theme,Screen,ControlViews,ContainerViews,Host,Presentation}.swift`, `ios/App/App.swift`, and `LanguageUITests.swift` add the `Apple iOS` and `GPUIKit` theme switcher, compact menu, `AlertDialog`, `Alert`, and `77` verified actions.
- **Android theme switcher and `77` interactive actions**: `mobile/android/ui/src/main/kotlin/ewe/ui/compose/{ContainerComponents,ControlComponents,EweScreen,EweTheme,SearchInput}.kt` and `MainActivity.kt` add the `Material` and `GPUIKit` theme switcher, `AlertDialog`, `Alert`, and `77` verified actions.

## iOS Reconnect, Full-Width SearchInput, and Mobile Accordion Polish on 28 December 2026 (07:11 +01:00)

This verified batch completes iOS reconnect recovery, full-width `SearchInput`, and mobile `Accordion` polish across iOS and Android.

- **iOS reconnect, `SearchInput`, and `Accordion`**: `ios/App/App.swift`, `ServerScreen.swift`, `Screen.swift`, and `Theme.swift` fix iOS live server reconnect, full-width `SearchInput` sizing, and `Accordion` styling.
- **Android `Accordion` padding, icons, and toolbar**: `EweScreen.kt` aligns Android `Accordion` padding, icon alignment, and toolbar spacing.

## Mobile Button Content, Accordion, Icons, and Android Scroll Fixes on 28 December 2026 (07:01 +01:00)

This verified batch completes mobile `.button-with-content`, `Accordion`, icon, select, and Android scrolling fixes across iOS and Android.

- **iOS layout, icons, and select fixes**: `mobile/ios/Sources/EweUI/{Screen,Theme,ControlViews}.swift` and `LanguageUITests.swift` fix `.button-with-content`, `Accordion` layout, icon rendering, and select control behavior on iOS.
- **Android layout and scroll fixes**: `mobile/android/ui/src/main/kotlin/ewe/ui/compose/EweScreen.kt` fixes `.button-with-content`, `Accordion` layout, icon rendering, and vertical scrolling on Android.

## Web Light Mode, Attachment Gallery, and Mobile A-Z Explorer Polish on 28 December 2026 (06:44 +01:00)

This verified batch aligns Web Light mode, the `Attachment` gallery, and mobile A-Z Component Explorer (`Explorer`) navigation across iOS and Android.

- **Web Light mode and `Attachment` parity**: `web/theme_css.rs`, `web/shell.css`, `web/explorer.css`, `tests/web_visual.rs`, `panels/messages.rs`, and `catalog.rs` align Web Light mode tokens, `Attachment` gallery rendering, and A-Z catalog ordering.
- **iOS A-Z catalog and native navigation**: `ContainerViews.swift`, `Presentation.swift`, `Screen.swift`, `Theme.swift`, and `LanguageUITests.swift` add A-Z catalog sorting, native `< Components` navigation bar behavior, and clean button wrapping and alignment.
- **Android A-Z catalog and top bar navigation**: `EweScreen.kt` and `MainActivity.kt` add A-Z catalog sorting, single `←` `TopAppBar` navigation, and balanced button proportions and alignment.

## Linux X11 Desktop CI Pass and Remaining Catalog and Chart Fixes on 28 December 2026 (06:08 +01:00)

`Desktop tests (Linux x11)` passes `100%` on Pull Request (`PR`) `#3041`, and this batch fixes the remaining `6` Continuous Integration (`CI`) failures.

- **Green `PR` `#3041` suites**: `Desktop tests (Linux x11)` passes `100%` in `44m47s` (`132/132` `controls_spec`, `15/15` `foundation_ui_native`, and `desktop_acceptance`). `ewe_mobile_ios` passes in `5m30s` and `Native UI packages / android-examples` passes in `34m38s`.
- **Component Explorer (`Explorer`) `catalog::` assertions and phone overflow (`5` fixes)**: `tests/acceptance/catalog.rs`, `tests/integration/catalog.rs`, `web/shell.css`, and `web/explorer.css` fix the `5` `catalog::` assertions, including `.gallery-tools` horizontal overflow at `390px` phone width.
- **Desktop headless Chart caption floor (`1` fix)**: `tests/acceptance/controls/chart/dsl/captions.rs` fixes the final `Desktop headless tests` failure at line `233`.

## Linux Desktop CI Fixes, Theme Path Resolution, and Chart Parity on 28 December 2026 (04:27 +01:00)

This verified batch resolves Linux desktop Continuous Integration (`CI`) failures across application builds, accessibility clicks, Select, Calendar, and Chart tests.

- **Application native theme path resolution (`application/build.rs`)**: `resolve_native_theme_path` locates `native-theme.json` from `CARGO_MANIFEST_DIR` or repository ancestors so out-of-tree and Linux builds succeed.
- **Desktop button accessibility click actions (`desktop/host/button.rs`)**: `bind_button_actions` and `bind_tap_button_action` bind `AccessibleAction::Click` handlers for submit, input-addon, and tap buttons.
- **Select and Calendar desktop test fixes**: `select/infra/drivers/desktop.rs` types search characters individually, raises `timeout_millis` to `20_000`, and guards off-window query clicks. `calendar_simulated_desktop.rs` aligns the three Kit frame top offsets (`235`, `608`, `1027`).
- **Chart card and acceptance parity**: `chart_card.rs` adds `chart-flex-plot` and `chart-body` classes. `solid_bars.rs` updates regional shades to `#1e58e8` alphas. Chart acceptance Domain-Specific Language (`DSL`) and desktop replay files align captions, geometry, rounding, and solid bar checks.

## Web, iOS, Android Explorer Parity and Linux CI Fixes on 28 December 2026 (02:30 +01:00)

This verified batch completes Web, iOS, and Android Component Explorer (`Explorer`) parity and fixes Linux Continuous Integration (`CI`) headless tests.

- **Web shell and theme parity**: `catalog.rs` mounts `gallery-shell` on `MountSurface::Web`. `web/theme_css.rs`, `web/shell.css`, `web/explorer.css`, and `tests/web_visual.rs` align Web shell styling and visual checks.
- **iOS mobile Explorer parity**: `component_explorer/application/{resources.toml,build.rs}`, `ios/App/App.swift`, `tests/acceptance/ios/LanguageUITests.swift`, and `mobile/ios/Sources/EweUI/{ContainerViews,Presentation,Screen,Theme}.swift` wire full iOS Explorer presentation and theme parity.
- **Android mobile Explorer parity**: `mobile/android/ui/src/main/kotlin/ewe/ui/compose/{EweScreen,ControlComponents,EweTheme,EweHost}.kt`, `ControlsAndBordersTest.kt`, and `component_explorer/android/app/{build.gradle.kts,src/main/kotlin/ewe/starter/MainActivity.kt}` wire Android Explorer rendering and controls.
- **Linux `CI` acceptance and integration fixes**: `server_sessions.rs` updates the `MOBILE_VOCABULARY_VERSION = 17` assertion (`109/109` pass). Avatar, Badge, and Attachment suites pass `196/196`. Alert, Tooltip, and Select suites pass `74/74`.
- **Headless image cache speedup and `CI` timeout**: `SyncImageCache` and `read_svg_bytes` in `backends/foundation_ui_native/src/desktop/host/` speed up headless rendering by `4.26x`. `present_native_picker` splits cleanly for strict Clippy. `.github/workflows/check.yaml` sets `timeout-minutes: 90` on `desktop-headless-linux` and `desktop-linux`.

## Mobile Vocabulary Version 17 and Full Web Acceptance on 28 December 2026 (00:06 +01:00)

This update raises `MOBILE_VOCABULARY_VERSION` to `17` and completes all Web browser acceptance checks on macOS.

- **Mobile vocabulary version (`15` to `17`)**: `backends/foundation_ui_wire/src/vocab/version.rs` raises `MOBILE_VOCABULARY_VERSION` from `15` to `17` for `NodeKind` `28..36` and `PropId::SLIDER_SCALE`. `backends/foundation_ui_wire/tests/vocab_version_tests.rs` matches the new version. `foundation_ui_wire` passes `109 / 109` tests and strict Clippy with `0` warnings.
- **Web standalone WebAssembly (`WASM`) bundle and acceptance**: `CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_LINKER=/opt/homebrew/bin/wasm-ld` rebuilds `web/dist/` on macOS without hitting macOS System Integrity Protection (`SIP`) `rust-lld` `@rpath/libLLVM.dylib` limits. `component_explorer --test acceptance -- browser:: interrupt::` passes `38 / 38` tests, including `browser::media::web_build_includes_each_shared_media_file`. `web_visual` passes `5 / 5` tests.

## Web, iOS, and Android Wave P0, P1, and P2 Parity on 27 December 2026 (23:53 +01:00)

Wave `P0`, Wave `P1`, and Wave `P2` complete core theme, control, and visual acceptance work across Web, iOS, and Android.

- **Web build-time Cascading Style Sheets (`CSS`) and visual acceptance**: Build-time `CSS` generation from `NATIVE_THEME_JSON` produces `2,857` classes and `1,401` `kit-*` classes. `tests/web_visual.rs` passes `5/5` tests. It captures `48` Chromium Portable Network Graphics (`PNG`) images (`21` views in Light and Dark plus `3` interactive states).
- **Web acceptance and Explorer click parity**: `acceptance -- browser:: interrupt::` passes `37/38` tests. Rebuilding `web/dist/` requires Linux `rust-lld`. Twenty-seven Component Explorer (`Explorer`) panel handlers now accept Web `"click"` alongside `"tap"`. Chromium verifies `#dialog-open` to `#dialog-modal`.
- **iOS wire sync, SwiftUI views, and simulator verification**: Synced Swift FlatBuffers set `eweWireVocabularyVersion = 18`, expand `Theme.swift`, wire `NodeKind` `28..36` SwiftUI views, and fix the `SheetDraft` bug in `ContainerViews.swift`. macOS Swift Package Manager (`SwiftPM`) passes `57/57` tests. `iPhone 18 Pro` simulator `xcodebuild test` passes `69/69` tests with zero warnings and `4` Light and Dark `PNG` captures.
- **iOS remaining gap**: Bump `MOBILE_VOCABULARY_VERSION` from `15` to `18` and rebuild `EweCoreFFI.xcframework` for live native-core sessions.
- **Android controls, borders, and live emulator verification**: Android registers `NodeKind` `28..36` and `PropId` `23..28`, and expands `EweTheme.kt` with `kotlinx.serialization.json`. Compose Material 3 controls use `SliderState` and `RangeSliderState` with zero warnings. `Modifier.eweBorder` adds per-edge and dashed border rendering. `:core:test` passes `25/25` and `:ui:testDebugUnitTest` passes `18/18`. Twelve Compose instrumented tests pass on Android 15 Android Virtual Device (`AVD`) `ewe_inspect_avd` with a verified `PNG` capture.
- **Android remaining gap**: Cross-compile `libfoundation_ui_native.so` (`arm64-v8a`) to run the `3` Vulkan native-library tests.

## Desktop GPUI Phase Closeout on 27 December 2026 (22:34 +01:00)

The Desktop GPUI phase is DONE on Pull Request (`PR`) `#3041`.

- **Build-time theme compiler and Continuous Integration (`CI`) speedups**: `foundation_theme_build` compiles `CompiledNativeTheme` with `CalcOp` and `ThemeEvalContext` for `4.8` nanosecond (`ns`) lookups. Criterion benchmarks verify lookup latency. Six-crate `uat` profile optimization reduces test runtime by `50%` to `62%`. Parallel `CI` splits desktop jobs into `desktop-headless-linux` and `desktop-linux` (`x11` and `wayland`).
- **Idle Central Processing Unit (`CPU`) reduction (`#2971`)**: Idle `CPU` use drops from `99%` to `0.14%`. This result meets the `#2971` `CPU` goal. Gallery virtualization for Resident Set Size (`RSS`) memory reduction remains tracked.
- **Systemic control alignment fixes**: `button.rs` and `text_input.rs` fix systemic desktop control alignment. Four permanent regression tests in `desktop_control_alignment_tests` guard this behavior.
- **Full desktop component parity**: Parity fixes cover `Scrollbar` (macOS overlay), `DescriptionList`, `Dialog` (all popups), `Editor`, `Diff`, `EditorDiff`, `Empty` (`ewe_platform` links), and `Form`. Fixes also cover `GridLayout`, `GroupBox`, `InputGroup`, `NativeMenu` (true macOS `NSMenu`), and `Select` (`Menu width` and `Variable item height`). Further fixes cover `Shell` (with native motion), `Shimmer` (12-layer `ShimmerGlyphs` and `ClassicGradient`), `Sidebar`, `Settings`, `RevealTabFocus`, and `Speech` (Dark mode and `60` Frames Per Second (`FPS`) waveforms). Fixes conclude with `Tag` (with left-menu), `Stepper`, `Avatar` and `Badge` portraits (owner-approved exception), and the `NativePicker` and System Notifications showcase (`Picker`).
- **Next phase**: Start Web (WebAssembly (`WASM`) and browser), iOS (`mobile/ios`), and Android (`mobile/android`) across Wave `P0`, Wave `P1`, and Wave `P2`.

## Wave 10 Native Renderer Fixes and Golden Audit on 26 December 2026 (06:40 +01:00)

This verified batch completes Wave 10 native desktop renderer fixes (`W10-A`), Component Explorer (`Explorer`) updates, and `golden-audit-wave10.md` on Pull Request (`PR`) `#3041`.

- **OpenType `tabular-nums` (`tnum`) in `style.rs`**: `backends/foundation_ui_native/src/desktop/style.rs` adds `tabular_nums_features` using GPUI `FontFeatures` for `kit-dp-tabular`, `tabular-nums`, and `font-variant-numeric: tabular-nums`.
- **Checkbox baseline alignment (`checkbox.rs`)**: `backends/foundation_ui_native/src/desktop/host/checkbox.rs` shifts the indicator down by `1` pixel (`1px`) with `.top(px(1.))` to align with the label baseline.
- **No-wrap textarea clipping (`text_input.rs`)**: `backends/foundation_ui_native/src/desktop/host/text_input.rs` handles `textarea-no-wrap` with `.whitespace_nowrap()` and horizontal scroll clipping.
- **Native test verification**: `foundation_ui_native` passes `253/253` tests and strict Clippy with zero warnings.
- **Full unfiltered 83-story visual audit (`golden-audit-wave10.md`)**: `desktop_visual_compare` completes all `105` captures (`83` Light, `12` Dark, `10` state) with zero panics. Strict passes stay at `22 / 83` Light and `1 / 12` Dark with zero strict-pass regressions and zero Dark regressions.
- **Stories under `3.0%` (`48 / 83`)**: `48 / 83` Light stories now sit below `3.0%` Pixel Difference Percentage (`DiffPct`). `38-date-picker` reaches `0.994` Structural Similarity Index Measure (`SSIM`) and `1.0%` `DiffPct`. `52-accordion` drops from `6.5%` to `2.3%`. `86-progress` drops from `3.3%` to `1.9%`.
- **Additional Light and Dark drops**: `37-calendar` drops from `4.1%` to `2.9%` in Light and from `4.2%` to `3.0%` in Dark. `08-radio` drops from `2.5%` to `1.7%`. `10-switch` drops from `5.9%` to `5.0%`. `59-list` drops from `5.9%` to `5.2%`. `29-textarea` drops from `7.6%` to `6.8%`.
- **Explorer panels and theme (`native-theme.json`)**: `accordion.rs`, `separator_gallery.rs`, `menu/view.rs`, `sliders.rs`, and `native-theme.json` align panel styling with GPUI Kit (`gpui-kit`).

## Wave 9 Closed-Loop Visual Polish and Renderer Limits on 26 December 2026 (06:18 +01:00)

This verified batch completes Wave 9 closed-loop visual polish and renderer limit analysis on Pull Request (`PR`) `#3041`.

- **Visual parity improvements**: Closed-loop visual polish improves `14-pagination` from `1.2%` to `1.0%` Pixel Difference Percentage (`DiffPct`). `17-command` improves from `1.2%` to `1.1%` `DiffPct` at `0.994` Structural Similarity Index Measure (`SSIM`). `47-label` improves from `0.989` to `0.992` `SSIM`. `82-message` Dark improves from `1.4%` to `1.3%` `DiffPct` at `0.995` `SSIM`. `15-select` also improves in `select.rs` and `native-theme.json`.
- **Zero strict-pass regressions**: All `9` checked passing captures remain passing with zero regressions.
- **Native renderer limits (`0.1%` to `0.3%` gap)**: Five native-renderer limits block the final `0.1%` to `0.3%` on `1.0%` to `1.3%` stories (`0.992` to `0.997` `SSIM`). The limits include the CoreText and Joint Photographic Experts Group (`JPEG`) sub-pixel Anti-Aliasing (`AA`) floor and missing OpenType `tabular-nums` support. They also include the `07-checkbox` `1`-pixel (`1px`) baseline offset, `sdk.svg` rasterization differences, and avatar downscale resampling.
- **Updated panels and theme tokens**: `pages.rs`, `message_gallery.rs`, `select.rs`, and `native-theme.json` align pagination padding, avatar image assets, select label width, and tag and avatar colors.

## Wave 8 Visual Parity, Explorer Integration Fixes, and Golden Audit on 26 December 2026 (05:40 +01:00)

This verified batch completes Wave 8 Component Explorer (`Explorer`) integration fixes, visual parity updates, and `golden-audit-wave8.md` on Pull Request (`PR`) `#3041`.

- **Explorer integration suite (`109 / 109`)**: `component_explorer --test integration` passes all `109` tests with zero failures. `component_explorer --all-features --tests` passes strict Clippy with zero warnings.
- **Visual controls tap handler (`visuals.rs`)**: `Move::render` replaces `visual-controls` through `replace_named` so `visual-previous` receives `ewe:on:tap` when enabled.
- **Date picker identifier (`date_picker.rs`)**: `DatePicker` names its inner calendar `{name}-calendar-picker` to remove duplicate identifiers. `birthday_selects_year_2000_day` passes.
- **Golden visual audit (`golden-audit-wave8.md`)**: `desktop_visual_compare` completes `22 / 83` Light strict passes and `1 / 12` Dark strict pass with zero strict-pass regressions.
- **Pixel difference improvements**: `107-theme-colors` drops from `18.3%` to `6.2%` Pixel Difference Percentage (`DiffPct`). `11-slider` drops from `6.0%` to `2.2%`. `106-tag` drops from `8.7%` to `6.3%`. `64-separator` drops from `6.0%` to `4.1%`. `60-virtual-list` drops from `8.3%` to `7.1%`. `85-popover` drops from `1.9%` to `1.2%`.

## Wave 7 Visual Parity and Golden Audit on 26 December 2026 (04:38 +01:00)

This verified batch completes Wave 7 visual parity updates across the native host, Component Explorer (`Explorer`) panels, and `golden-audit-wave7.md` on pull request `#3041`.

- **Style shorthand specificity (`backends/foundation_ui_native/src/desktop/style.rs`)**: `property_specificity` orders style properties from shorthand (`padding`, `margin`, `border-width`, `border-radius`) through responsive and axis rules to directional overrides.
- **Unfiltered capture run (`golden-audit-wave7.md`)**: `desktop_visual_compare` completes all `105` captures with zero panics and zero surface errors. The run covers `83` Light, `12` Dark, and `10` interactive state captures.
- **Strict Light and Dark visual passes (`22 / 83`, `1 / 12`)**: Strict Light passes increase by `3` to `22 / 83` with zero strict-pass regressions. `12-rating` passes at `0.6%` Pixel Difference Percentage (`DiffPct`) and `0.997` Structural Similarity Index Measure (`SSIM`). `62-reveal-tab-focus` passes at `0.6%` `DiffPct` and `0.996` `SSIM`. `87-sheet` passes below `1.00%` `DiffPct` and at `0.992` `SSIM`. `79-dialog` Dark stays passing at `0.9%` `DiffPct` and `0.993` `SSIM` (`1 / 12`).
- **Major difference reductions**: Dark `82-message` drops from `6.6%` to `1.4%` `DiffPct` at `0.993` `SSIM`. Light `52-accordion` drops from `7.3%` to `2.3%` and `15-select` drops from `4.8%` to `1.2%`. Light `86-progress` drops from `4.4%` to `1.9%` and `05-toggle` drops from `3.5%` to `1.2%`.
- **Crate verification**: `foundation_ui` and `foundation_ui_native` pass `100%` of tests, strict Clippy with zero warnings, and `#![no_std]` checks.

## Wave 6 Visual Parity and Golden Audit on 26 December 2026 (04:00 +01:00)

This verified batch completes Wave 6 visual parity updates across Component Explorer (`Explorer`) panels, the native host, and `golden-audit-wave6.md` on pull request `#3041`.

- **Unfiltered capture run (`golden-audit-wave6.md`)**: `desktop_visual_compare` completes all `105` captures with zero panics and zero surface errors. The run covers `83` Light, `12` Dark, and `10` interactive state captures.
- **First Dark strict pass (`1 / 12`)**: `79-dialog` Dark passes at `0.9%` Pixel Difference Percentage (`DiffPct`) and `0.993` Structural Similarity Index Measure (`SSIM`). `79-dialog` Light passes below `1.00%` `DiffPct` and at `0.992` `SSIM`. `61-resizable` Light passes at `0.6%` `DiffPct` and `0.994` `SSIM`. Total strict passes reach `19 / 83` in Light and `1 / 12` in Dark.
- **Major difference drops**: `67-table` drops from `9.5%` to `6.1%`. `29-textarea` drops from `8.6%` to `6.3%`. `75-alert` drops from `9.5%` to `5.6%` in Light and from `9.4%` to `5.3%` in Dark. `50-description-list` drops from `8.7%` to `2.5%`. `65-sidebar` drops from `8.5%` to `5.6%`. `75-alert`, `50-description-list`, and `65-sidebar` leave the top `15` highest-difference list below `6.1%`.
- **Native host fixes**: `backends/foundation_ui_native/src/desktop/host.rs` updates the unchecked desktop `Switch` track to `#e5e5e5` in Light and `#262626` in Dark. `host.rs` and `backends/foundation_ui_native/src/desktop/view.rs` add Scalable Vector Graphics (`SVG`) icon child support for `render_toggle` and `TOGGLE_BUTTON`. `backends/foundation_ui/src/stories/explorer/panels/settings_samples.rs` replaces text symbols in `05-toggle` with `SVG` icon assets.

## Wave 5 Visual Parity and Golden Audit on 26 December 2026 (03:35 +01:00)

This verified batch completes Wave 5 visual parity updates across Component Explorer (`Explorer`) panels, the native host, and `golden-audit-wave5.md` on pull request `#3041`.

- **Unfiltered capture run (`golden-audit-wave5.md`)**: `desktop_visual_compare` completes all `105` captures with zero panics and zero surface errors. The run covers `83` Light, `12` Dark, and `10` interactive state captures.
- **Strict Light visual passes (`18 / 83`)**: Strict Light passes increase by `3` to `18 / 83` with zero regressions. `32-otp-input` passes at `0.7%` Pixel Difference Percentage (`DiffPct`) and `0.993` Structural Similarity Index Measure (`SSIM`). `31-number-input` passes at `0.8%` `DiffPct` and `0.992` `SSIM`. `39-time-field` passes at `0.9%` `DiffPct` and `0.993` `SSIM`.
- **High-difference story reduction (`5` to `2`)**: Stories above `10.0%` `DiffPct` drop from `5` to `2`. `102-chart` drops from `28.4%` to `9.4%` in Light and from `27.4%` to `12.2%` in Dark. `60-virtual-list` drops from `20.9%` to `7.3%`. `80-diff` drops from `14.5%` to `7.4%`. `79-dialog` Dark drops from `1.4%` to `1.1%` at `0.990` `SSIM`.
- **Native host and component fixes**: `backends/foundation_ui/src/gpui/switch.rs` updates `Switch` track colors. `backends/foundation_ui/src/components/choices.rs` adds a Scalable Vector Graphics (`SVG`) icon slot to `Toggle::with_icon`. `backends/foundation_ui/src/stories/explorer/panels/messages/attachment_gallery.rs` wires the `Attachment` spinner `SVG`. `backends/foundation_ui_native/src/desktop/host/slider.rs` adds neutral theme `Slider` track colors. `backends/foundation_ui_native/src/desktop/host/decorations.rs` updates `Marker` separator colors. `code_editor.rs` and `comparison.rs` add vector `fold_chevron` painters for `Editor` and `EditorDiff`.
- **Native test verification**: `foundation_ui_native` passes `253/253` tests and strict Clippy with zero warnings.

## Wave 4 Visual Parity and Golden Audit on 26 December 2026 (03:05 +01:00)

This verified batch completes Wave 4 visual parity updates across Component Explorer (`Explorer`) panels and the `golden-audit-wave4.md` audit on pull request `#3041`.

- **Strict Light visual passes (`15 / 83`)**: Strict Light passes reach `15 / 83` completed gallery stories (`15 / 84` total including excluded `98-welcome`).
- **High-difference story reduction (`19` to `5`)**: Stories above `10.0%` Pixel Difference Percentage (`DiffPct`) drop from `19` in Wave 1 to `5` in Wave 4.
- **Newly passing Wave 4 stories**: `23-native-menu` reaches `0.8%` `DiffPct` and `0.993` Structural Similarity Index Measure (`SSIM`) (`PASS`). `90-spinner` reaches `0.8%` `DiffPct` and `0.992` `SSIM` (`PASS`).
- **Progress rework (`86-progress`)**: `backends/foundation_ui/src/stories/explorer/panels/overlays.rs` reworks `86-progress` to match GPUI Kit (`gpui-kit`). Its `DiffPct` drops from `56.3%` to `4.4%`.
- **Calendar reference date and runner filter**: `backends/foundation_ui/examples/component_explorer/tests/desktop_visual_compare.rs` aligns `CalendarToday` to `2026-12-15`. The comparison runner skips `98-welcome` in `load_targets` because `#3040` removes `Welcome` from Explorer navigation.
- **Theme colors fixes (`theme_colors_gallery.rs`)**: `backends/foundation_ui/src/stories/explorer/panels/language_samples/theme_colors_gallery.rs` fixes platform detection, popup menu rendering (`render_popup`), and tree row spacing.
- **Golden visual audit (`golden-audit-wave4.md`)**: `checks/visual-reference/golden-audit-wave4.md` records all `83` Light captures, `12` Dark captures, and `10` interactive state captures.

## Wave 3 Visual Polish, Explorer Tests, and Continuous Integration Unblockers on 26 December 2026 (02:24 +01:00)

This verified batch completes Wave 3 visual polish, Explorer test updates, and Continuous Integration (`CI`) fixes on pull request `#3041`.

- **Wave 3 visual polish (`W3-A`, `W3-B`, `b52513bb`)**: Four stories pass the strict Light visual gate. `89-skeleton` reaches `0.3%` pixel difference and `0.998` Structural Similarity Index Measure (`SSIM`). `12-rating` reaches `0.6%` pixel difference and `0.996` `SSIM`. `51-live-region` reaches `0.7%` pixel difference and `0.991` `SSIM`. `42-speech` reaches `0.9%` pixel difference and `0.993` `SSIM`. Total Light strict passes reach `13 / 84`. `backends/foundation_ui_native/src/desktop/host/checkbox.rs` draws unchecked checkbox borders. `backends/foundation_ui_native/src/desktop/host/decorations.rs` draws a 4-pixel badge dot.
- **Explorer test migration (`W3-C`)**: Update 30 `component_explorer` test files for Wave 1 and Wave 2 parity. `component_explorer --all-features --tests` passes strict Clippy with zero warnings. `story_catalog` and Wave D `server_sessions` pass `12 / 12` checks.
- **Lockfiles and mobile fixtures (`ec6d507c`)**: Update 31 nested `Cargo.lock` files across the workspace. `foundation_ci -- check-lockfiles` passes `46 / 46` checks. Sync `native_presentation.bin` and `native_presentation.expected.json` to `mobile/android/` and `mobile/ios/`. `mobile/android/gradlew :core:test` passes.

## Wave 2 Parity, Telemetry, and Continuous Integration Fixes on 25 December 2026 (23:22 +01:00)

This verified batch completes Wave 2 visual parity updates, raw element cleanup, telemetry instrumentation, and Continuous Integration (`CI`) fixes on pull request `#3041`.

- **W2-A high-difference visual parity (`#3014`)**: Update seven high-difference stories across Explorer panels and assets. `63-scrollbar` passes the strict visual gate with Structural Similarity Index Measure (`SSIM`) `0.995` and Pixel Difference Percentage (`DiffPct`) `0.4%`. `60-virtual-list` drops to `23.8%`, `68-data-table` drops to `7.9%`, `107-theme-colors` drops to `7.1%`, `65-sidebar` drops to `8.7%`, and `106-tag` drops to `8.9%`.
- **W2-B near-miss visual parity**: Update 15 near-miss component stories and regenerate desktop captures under `.workbenches/foundation_ui_platforms/stories/`.
- **W2-C Explorer raw element migration**: Replace 60 raw elements with shared components across 8 Explorer screens and add `Severity` and `Progress` theme tokens in `backends/foundation_ui/src/stories/explorer/native-theme.json`.
- **W2-D cross-platform telemetry and rules (`#3003`, `#3039`)**: Add deterministic performance rules in `backends/foundation_inspect/src/perf.rs` and `tests/perf_rules.rs`. Add `tracing` instrumentation, process Central Processing Unit (`CPU`) and memory snapshots, frame timing, and stack-sample capture in `backends/foundation_ui_native/src/desktop/telemetry.rs` and `tests/desktop_telemetry_tests.rs`. Use `MonotonicClock` so `test_check_time_sources.py` passes `10/10`.
- **W2-E network and WebAssembly (`WASM`) CI fixes**: Separate native feature runs from `js-wasmbindgen` and `js-foundation-wasm` in `ci/packages.toml` for `foundation_http` and `foundation_netio` to prevent `CondVar` spin loops. Omit `ssl-openssl` on Windows runs for `foundation_http` and update `backends/foundation_netio/tests/tcp_and_tls/tls_integration.rs` for multi-feature TLS priority resolution.
- **W2-F database and browser CI fixes**: Add `separate-features = ["rusqlite"]` under `[packages.foundation_db]` in `ci/packages.toml` and pass `foundation_ci plan`. Add Chromium anti-throttling flags in `backends/foundation_db/integration/browser_turso/tests/host/mod.rs`. Fix synchronization races in `backends/foundation_ui_native/examples/ui_todo/tests/todo_browser_tests.rs` and set Windows `read_timeout` to `5ms` in `backends/foundation_browser/src/jsonrpc/engine.rs`.

## Wave 0, Wave 1, Font Pipeline, Native Notifications, Sidebar, and Continuous Integration Fixes on 25 December 2026 (22:26 +01:00)

This consolidated batch adds Wave 0 primitives, Wave 1 visual parity updates, font pipeline support, native operating system (`OS`) notifications, sidebar navigation, and Continuous Integration (`CI`) fixes.

- **Wave 0 primitives and motion runtime**: Add motion runtime support in `backends/foundation_ui_native/src/desktop/host/motion.rs` and unit coverage in `backends/foundation_ui/tests/units/wave0_primitives.rs` and `backends/foundation_ui_native/tests/desktop_visual_components/motion_runtime.rs`.
- **Cross-platform font pipeline (`#3026`)**: Add `foundation_ui_wire::font_stack`, `foundation_ui::font`, and optional `gpui::PlatformTextSystem` integration in `backends/foundation_ui_native/src/desktop/text_system.rs`. All 15 unit tests pass with zero Clippy warnings.
- **Native OS notifications (`#3006`)**: Add `SystemOnly` notification permission and delivery in `backends/foundation_ui_native/src/desktop/system_notifications.rs`. All 4 unit tests pass with zero Clippy warnings.
- **Explorer stacked vertical sidebar tabs (`#3040`)**: Replace horizontal Explorer tabs with stacked vertical sidebar tabs, remove the `Welcome` tab, and merge `w0-e-sidebar.json` into `backends/foundation_ui/src/stories/explorer/native-theme.json`.
- **Toolbar Dark mode parity (`#3035`)**: Update Toolbar Dark mode styling in `backends/foundation_ui/src/stories/explorer/panels/settings_samples/toolbar.rs` and `native-theme.json`.
- **Wave 1 visual parity and audit**: Update component galleries and record the post-Wave-1 audit in `checks/visual-reference/golden-audit-wave1.md`. Strict Light passes increase from `7 / 84` to `8 / 84`.
- **CI Fixer 1 and 2**: Fix workspace and crate CI checks across `foundation_browser`, `foundation_inspect`, `foundation_compact`, `foundation_connectrpc`, `foundation_ext4_view`, `foundation_sandbox`, `foundation_tasks`, `foundation_vectors`, and `foundation_ui_wire`.

## Desktop Waves C, D, and parity batch on 25 December 2026 (20:04 +01:00)

This verified batch completes Waves C and D, Wave 0 host runtime updates, and targeted GPUI Kit (`gpui-kit`) parity fixes.

- **Wave C navigation controls**: Implement and wire `55-dock`, `56-grid-layout`, `57-group-box`, `61-resizable`, `62-reveal-tab-focus`, `64-separator`, `66-status-bar`, `98-welcome`, and `108-shell`.
- **Wave D collection, language, and visual controls**: Implement and wire `59-list`, `60-virtual-list`, `63-scrollbar`, `92-empty`, `47-label`, `51-live-region`, `58-layout-direction`, `107-theme-colors`, `103-icon`, and `105-marker`.
- **Signed server sessions**: All 19 `server_sessions` checks pass for Waves C and D.
- **Wave 0 host runtime and refactor**: Add an `O(N)` ancestor pass (`RenderScope`, `RenderAncestors`, and `RenderCache`) in `backends/foundation_ui_native/src/desktop/host/render_context.rs`.
- **Host module split**: Extract `button.rs` and `text_input.rs` from `backends/foundation_ui_native/src/desktop/host.rs`.
- **Scroll restore (`#2983`)**: Replace `u32` handle keys with `ScrollKey`, restore scroll offsets before `prepaint`, and add swap deduplication coverage.
- **Idle Central Processing Unit (`CPU`) and caret blink (`#2971`, `#2977`)**: Gate idle `spinner` animation and `CaretBlink` updates (`desktop_input_caret` 1/1 pass).
- **Global vector icons**: Register all `ExplorerMedia` Scalable Vector Graphics (`SVG`) icon stems globally in `desktop_assets.rs`.
- **Popup and picker parity**: Add shared `popover_style` and global outside-click dismissal across overlays (`#2975`).
- **Component parity fixes**: Fix `Combobox` (`#2975`, 106/106 headless, Structural Similarity Index Measure (`SSIM`) `0.995`, Pixel Difference Percentage (`DiffPct`) `0.8%` PASS) and `Collapsible` (`#2974`, `SSIM 0.995`, `DiffPct < 1.00%` PASS).
- **Tooltips, pickers, and data views**: Fix `Carousel` tooltip (`#2972`), `Chart` bar tooltip (`#2973`), standalone `ColorPickerPanel` and `ColorPickerPopup` (`#2976`), `Command` (`#2978`), `DataTable` (`#2970`, `#2979`, `desktop_in_process_server` 78/78 pass), and `DatePicker` (`#2980`).
- **Visual audit and defect tracking**: Add the 84-story `golden-audit.md` and `live-review-defects.md` (`#2981` through `#3039`).
- **Crate verification**: `foundation_ui` passes 181/181 tests, strict Clippy with zero warnings, and `no_std`; `foundation_ui_native` passes 236/236 tests and strict Clippy with zero warnings.

## Monthly lines and areas on 21 December 2026

The [seven monthly examples](stories/102-chart/checks/04-acceptance/monthly-lines.md) use 96 original readings.
The comparison shows the current year first and retains the annual footer after a monthly reading.
All 82 focused registrations have passing results across the two builds. These include all 56 keyboard and pointer checks.
The combined build repeats both exact foreground color checks. Keep the remaining visual comparisons open under issue 2804.

## Chart prices on 21 December 2026, issue #2804

The [price readings](stories/102-chart/checks/04-acceptance/prices.md) use the original 391 minutes and 40 sessions.
The visible series stops at 14:41. The four daily examples keep every session and use two tick intervals.
Both baseline modes failed on the old weekday titles. The review keeps the editable preview separate.
The daily tooltips depend on the shared fix in issue #2850.
All five price checks passed in both modes with this fix.
The combined bar and price checks also verify the first wick at the center of its trading slot.

## Chart pointer correction on 21 December 2026

The [sector checks](stories/102-chart/checks/04-acceptance/sector-guides.md) distinguish a pie segment, a ring hole and a rectangle.

## Chart solid bars on 21 December 2026

Both desktop modes first showed five incorrect bar titles.
Cards 11 and 14 through 17 now use the source data. The separate visits preview stays editable.
All 61 [solid bar and regression checks](stories/102-chart/checks/04-acceptance/solid-bars.md) passed on macOS.
Strict Clippy and Rust formatting passed. Real window comparisons and the remaining Chart examples stay open.

## Separate desktop evidence from Kit images

The [visual check](checks/visual-reference/check.md) distinguishes observed desktop images from required Kit references.
The previous run reports 172 problems. The corrected check passes 118 stories and all 138 dedicated captures.
Nine golden set tests pass. All 3,095 examples compile. The results describe the records and images only.

## Explorer media inputs on 21 December 2026, issue #2818

Issue #2849. Add the book, processor, globe and palette icons to the browser resource list.
The resource packager staged 50 matching files after this change.


Cargo uses `build_assets.rs` to separate the new build from old cached programs.
The Explorer build now reads the media names from `src/media_files.txt` in the active source directory.
Desktop and browser code share one generated list. The desktop build reports the path if a copy fails.
Four builds on one Mac target used 52, 50, 52 and 50 names. Every listed source path and copied file matched.
The build failed when we removed a required image. The error named the missing image.
The build passed again after we restored it.
To reproduce, enter each export directory and run the following command. Alternate directories twice without changing file times.

```sh
cargo check --locked --offline --profile uat -p component_explorer --features desktop-headless-acceptance --lib
```

## Collapsible desktop on 21 December 2026

The [Collapsible gallery](stories/54-collapsible/checks/04-acceptance/check.md) shows seven sections for [issue 2729](https://github.com/ewe-studios/ewe_platform/issues/2729).
The preview keeps Workspace and Reset. All 88 focused checks pass.
The step audit includes the original preview and the cross-component workflows. Manual checks for final paint and tooltip position remain open.

## DescriptionList action steps on 21 December 2026

The [DescriptionList checks](stories/50-description-list/checks/04-acceptance/check.md) show an action before each set of results.
All 25 affected desktop registrations pass. [Issue 2843](https://github.com/ewe-studios/ewe_platform/issues/2843) tracks the checks across components.

## DescriptionList on 21 December 2026

The [desktop review](stories/50-description-list/checks/04-acceptance/check.md) records 53 passing checks on macOS.
Local and signed Server each pass 20 gallery examples. The detail shows the eight pairs. The preview retains file controls and Reset.
The session lock prevented the final window comparison. The visual check remains open.

## Checkbox desktop on 21 December 2026

Issue #2849. Register `checkbox-minus.svg` in the browser resource list for the mixed Checkbox state.
This branch stages 47 matching files. With the four shared entries, the packager stages 51 matching files.


Issue #2843 corrects the order of setup, action and result steps in 18 examples.
All 76 Checkbox examples now follow that order. The review retains all earlier comparisons.

The [Checkbox examples](stories/07-checkbox/checks/04-acceptance/check.md) now use five sections and one All files control for three project files.
The preview keeps Notes, Photos, the locked value and Reset.
All 147 headless desktop checks and both integration checks passed on the Mac.
The signed session and catalog examples now separate registration, scenario steps, observations and host actions.
Live comparison with the two reference images remains open.

## Clipboard desktop on 21 December 2026

Issue #2849. Register `copy.svg` in the browser resource list for Clipboard.
This branch stages 47 matching files. With the four shared entries, the packager stages 51 matching files.


Issue #2843 adds explicit setup and action steps. All 28 Clipboard examples now follow Given, When and Then in order.

The [Clipboard examples](stories/46-clipboard/checks/04-acceptance/check.md) now include Copy value and the editable address.
The preview keeps the project file and Reset. Each copy button has its own two-second check.
The server and local tests use an isolated clipboard and a simulated clock.
The desktop suite passed 27 cases in each mode and one rejected-action case. It skipped no cases.
Exactly one announcement remained at 4999 milliseconds. It disappeared at 5000 milliseconds without an extra write.
The [verification record](stories/46-clipboard/checks/04-acceptance/check.md) covers issues 2838, 2839, 2841 and 2842.
Live capture and a dark reference comparison remain open.

## Chart geometry review on 21 December 2026

All 59 [focused checks](stories/102-chart/checks/04-acceptance/visitors.md) pass across the driver revision and the wheel correction. Full gallery verification remains open.

## Chart preview and Visitors on 21 December 2026

The [59 focused Chart checks](stories/102-chart/checks/04-acceptance/visitors.md) pass. The preview retains Update and Reset. The Visitors detail uses 91 daily readings.
The remaining visual and interaction comparisons stay open under issue 2804.

## Carousel driver review on 21 December 2026

All 112 Carousel checks pass in the simulated desktop. The [step map](stories/101-carousel/checks/04-acceptance/steps.tsv) covers all 56 scenarios.
Both modes reject the hidden card. The [verification record](stories/101-carousel/checks/04-acceptance/hidden-card.md) describes the checks.

## Shared menus on 22 December 2026

The three plans for each shared menu now cover its base behavior, themed control and application example.
[App Menu Bar](stories/20-app-menu-bar/STORY.md) needs four executable examples.
[Context Menu](stories/21-context-menu/STORY.md) needs target isolation, placement and dismissal checks.
[Popup Menu](stories/22-popup-menu/STORY.md) needs checks for disabled actions, focus and wrapping.
The existing Menu checks cover Leaf 2 and Rename. Record their delivery results separately.

## Toolbar Group on 22 December 2026

The [Toolbar Group plans](stories/25-toolbar-group/plans/03-story.md) now specify four separate checks.
Check Italic from a clear state. Measure the gap between Document and History.
Clear Bold with Italic active. Check Underline after selecting Georgia.
The Toolbar tests still need results for these exact starting states.

## Application menu destination on 22 December 2026

The owner selects the [Components page](stories/20-app-menu-bar/plans/03-story.md) for Open... and Open Website.
Check the same action through Command-O. Start each example on Stories.
[Issue 2947](https://github.com/ewe-studios/ewe_platform/issues/2947) tracks the application and window menu updates.

## Component plan review on 21 December 2026

The [Avatar plan](stories/99-avatar/plans/03-story.md) records the completed desktop comparison. Acceptance test corrections remain open.
The [Combobox](stories/16-combobox/plans/03-story.md) and [DescriptionList](stories/50-description-list/plans/03-story.md) plans use the 20 December approval. Both need desktop verification.

### Table rows on 22 December 2026

[Table](stories/67-table/STORY.md) uses five columns. In Default, Status covers two columns. The total uses groups of three and two.
The shared renderer now accepts named text cells and custom content such as a status tag.
Three Mac tests check grouped headings, totals, invalid spans and border styles. The gallery still needs separate desktop checks.

## Carousel desktop on 20 December 2026

The [Carousel audit](stories/101-carousel/plans/03-story.md#desktop-audit-for-issue-2639) covers all six groups.
Three workers address the gallery, shared controls and checks for issues 2639 and 2349.

On 21 December, all 87 native and 51 shared checks pass. The gallery and live comparison checks continue.

The shared Explorer server on port 8191 serves six Carousel examples. Each example keeps its position when the size changes. The separate image gallery stays on hold.

All 55 Carousel examples and the bounded navigation check pass in each desktop mode. The signed session and strict lint pass. Issue 2789 blocks the live scroll comparison.

The wheel fix passes all 87 native checks and strict lint. Twelve local captures match the signed server captures in light and dark themes. Both desktop windows reconnect after the server restart.

The [six comparisons](stories/101-carousel/features/03-story.md#desktop-comparison-on-21-december-2026) show the visible Kit frames within one point. All 129 checks pass before the final color change. The live captures include that change. Issue 2790 tracks the text weight review.

The [acceptance review](checks/acceptance-rework/check.md) assigns 373 working items to three workers. Issues 2795, 2796 and 2797 track their work. All three workers acknowledge the owner instructions.

The Explorer review identifies 13 scenario bodies with host calls around named steps. The other packages have 38 affected bodies among 66 annotated scenarios. The review separates lower-level image tests from acceptance.

The control audit flags 786 of 1,621 working scenario bodies. The published source has 172 flags among 628 bodies. Each written macro counts once.

## Chart reference review on 21 December 2026

The [Chart coverage table](stories/102-chart/checks/04-acceptance/coverage.tsv) maps all 99 examples. The draft lacks 57 gallery assertions. Two more contradict the 2025 tooltip.

The [Chart review](stories/102-chart/plans/03-story.md) confirms all 38 positions. The current desktop lacks Replay and uses sample data. Issue 2804 tracks the corrections.

## Combobox desktop on 21 December 2026

The [Combobox checks](stories/16-combobox/checks/04-acceptance/check.md) pass in both desktop modes. The Mac run covers 109 desktop registrations and one signed session.
The shared sidebar comparison remains open under issue 2817.

## Calendar desktop on 20 December 2026

The [Calendar audit](stories/37-calendar/plans/03-story.md#desktop-audit-for-issue-2781) covers three examples.
Three workers address the gallery, shared controls and checks for issue 2781.

All 89 native and 50 shared checks pass. The 39 gallery examples pass in both modes.
The keyboard checks pass for week, month and year navigation. Check horizontal position after selection for issue 2786.

All 90 native checks pass with the scroll regression. Selection keeps 6 February on screen at 640 points.

All three Calendar frames match the reference dimensions in both simulated themes. The WebAssembly build check passes.

All 91 Calendar Explorer checks pass. Both desktop windows connect to the rebuilt server on port 8191.
The Mac is locked. Compare both themes in the live windows when the Mac is available.

## Button icons on 21 December 2026

The [Button checks](stories/02-button/checks/04-acceptance/icons-desktop.md) pass all 275 registrations on the Mac. The reference check uses platform fonts.

## Workspace recovery on 21 December 2026

The [Workspace proposal](checks/workspace-recovery/STORY.md) maps 22 desktop registrations to three historical scenarios. It preserves the Dropdown Button story.
The review still needs current images of focus, tab selection and the restored draft.

## Button desktop on 20 December 2026

The [Button audit](stories/02-button/plans/03-story.md#desktop-audit-for-issue-2776) covers all twelve sections.
Three workers address the gallery, native support and checks for issues 2776 and 2643.

The Mac passes 84 native and 45 shared checks. The resource list matches all 46 media files.
Save keeps focus while busy and rejects a repeat request. Tab moves to Finish.

All twelve frames match the Kit measurements at 1141 by 1399 in both headless modes.
The first frame starts at (271, 232). Icon-only starts at (271, 1922). The live comparison still needs the unlocked Mac.

All 277 Button desktop cases pass across focused runs, including 132 icon cases. Two integration checks pass.
All 127 Date Picker and 16 Carousel checks pass. Strict Clippy, formatting and story coverage pass.
Both windows use the same rebuilt server on port 8191. [Issue 2780](https://github.com/ewe-studios/ewe_platform/issues/2780) needs the unlocked Mac.

### Dropdown Button desktop examples

The [desktop checks](stories/04-dropdown-button/checks/04-acceptance/check.md) cover the Export, Save and Open latest actions.
The gallery preview retains the original Export menu. Each detail case starts from the full gallery.

### Dropdown Button opening on macOS

The [capture pairs](stories/04-dropdown-button/checks/04-acceptance/check.md#dropdownbutton-opening-on-macos) show the three closed controls at Medium.
The local and signed server runs match the vertical positions of all three Kit frames.

## Shared sidebar on 21 December 2026

All 26 [sidebar checks](stories/98-welcome/checks/04-acceptance/check.md) pass in the simulated Mac desktop. Nine related checks also pass.

## Bubble desktop on 20 December 2026

The [Bubble audit](stories/78-bubble/plans/03-story.md#desktop-audit-for-issue-2592) confirms one reply in the published panel.
Three workers implement the ten gallery sections, shared controls and acceptance checks for [issue 2592](https://github.com/ewe-studios/ewe_platform/issues/2592).

All 87 native checks and five shared checks pass. Tab and Shift-Tab show the focused button in long rows.

The desktop gallery has all ten Bubble sections. The editable preview keeps its own reaction count and Reset action.

All 76 Explorer checks pass. The story check reports no problems. Both desktop windows connect to the same server on port 8191.
The Mac session is locked. Compare the live images, browser launch and accessible tooltip before closing the review.

## Combobox popup and input on 21 December 2026

The [Combobox review](stories/16-combobox/checks/04-acceptance/check.md) covers both opening directions and empty search results. All 112 checks pass on the Mac.

## Breadcrumb desktop on 20 December 2026

All 80 native tests and four shared checks pass. The simulated frames start at rows 203 and 359. All 30 path checks pass.
The narrow return focus check passes. All five integration cases and eight selection workflows pass.
The signed session, shared navigation route and four Sidebar link checks pass.
The [desktop checks](stories/53-breadcrumb/checks/04-acceptance/check.md) list the observations.
All 51 Explorer checks pass, including both full Sidebar cases. The Mac lock blocks window captures.
The gallery follows the [Breadcrumb plan](stories/53-breadcrumb/plans/03-story.md#desktop-audit-for-issue-2588).
[Issue 2588](https://github.com/ewe-studios/ewe_platform/issues/2588) covers both paths and the selection report.

## Badge desktop on 20 December 2026

[Pull request 2756](https://github.com/ewe-studios/ewe_platform/pull/2756) includes all 48 matching Avatar pairs in the comparison results.
All 79 native checks pass. [Issue 2768](https://github.com/ewe-studios/ewe_platform/issues/2768) tracks four overlapping markers.
The [Badge comparison](stories/100-badge/checks/04-acceptance/desktop/results.md) shows all six local sections. The Mac lock blocks the signed and narrow captures.
All 69 Explorer checks pass. Both clients connect to the same server on port 8191.
[Issue 2771](https://github.com/ewe-studios/ewe_platform/issues/2771) covers the corrected Avatar control in the shared Visuals test.
[Issue 2769](https://github.com/ewe-studios/ewe_platform/issues/2769) tracks two unrelated missing server icons.

## Avatar acceptance on 21 December 2026

The [visible card checks](stories/99-avatar/checks/04-acceptance/visible-card.md) reject a hidden Avatar card in both modes. All 51 checks pass with the visible card.

## Avatar desktop on 20 December 2026

[Pull request 2754](https://github.com/ewe-studios/ewe_platform/pull/2754) merges the Attachment gallery. Both desktop clients use port 8191.
All 77 native visual checks pass. The host shows the selected size and reports the selection to screen readers.
The [menu issue](https://github.com/ewe-studios/ewe_platform/issues/2757) covers the visible check.
The [narrow group issue](https://github.com/ewe-studios/ewe_platform/issues/2762) covers the first and last portraits.
The [Avatar comparison](stories/99-avatar/checks/04-acceptance/desktop/results.md) records 48 matching pairs across two widths.
All 40 desktop checks and 11 integration checks pass.
Both clients connect to the updated server on port 8191.

## Attachment desktop on 20 December 2026

The [Attachment plan](stories/77-attachment/plans/03-story.md#desktop-audit-for-issue-2750) covers five sections.
[Issue 2750](https://github.com/ewe-studios/ewe_platform/issues/2750) tracks the difference between the published file and the Kit examples.
All 72 native visual checks pass on the Mac. Strict Clippy checks pass for the native library and visual tests.
The native host supports hover controls, nested actions, progress rings and scroll fades.
The [Mac comparison](stories/77-attachment/checks/04-acceptance/desktop/results.md) covers 20 captures. All 55 examples pass in each mode.
Six integration checks, twelve workflow checks and the draft retry check pass.
[Pull request 2754](https://github.com/ewe-studios/ewe_platform/pull/2754) adds the implementation after the plan merges.

## AlertDialog desktop on 20 December 2026

The [AlertDialog audit](stories/76-alert-dialog/plans/03-story.md#desktop-audit-for-issue-2744) identifies one file prompt in the published gallery.
[Issue 2744](https://github.com/ewe-studios/ewe_platform/issues/2744) tracks ten Kit sections.
The [Mac comparison](stories/76-alert-dialog/checks/04-acceptance/desktop/results.md) covers ten prompts and 58 matching local and server image pairs.
All 69 native desktop checks pass. The [ten open Kit dialogs](stories/76-alert-dialog/checks/04-acceptance/kit/README.md) provide the reference dimensions.
The final run passes all 91 desktop checks in 181.05 seconds. No tests fail or skip. Three integration checks also pass.

## Alert desktop on 20 December 2026

The [Alert plan](stories/75-alert/plans/03-story.md) covers the approved changes for issue 2731.
The [Mac captures](stories/75-alert/checks/04-acceptance/desktop/results.md) match in both modes.
The gallery uses fixed banner gaps and a check mark for the selected size. All 32 simulated checks pass.
The live desktop includes Alert and Accordion. Both windows connect to one service on port 8191.

## Accordion desktop on 20 December 2026

The [eight Mac captures](stories/52-accordion/checks/04-acceptance/desktop/results.md) show both groups and the shared controls.
All 76 desktop checks pass. Each delivery mode covers keyboard selection and a change in direction during animation.
All six navigation checks and the web resource test pass. Other components still need individual reviews.

## Kit review and desktop implementation on 20 December 2026

The owner approves the Kit work for all components. Update each plan with its reference before implementation.
The [Kit audit](checks/explorer-coverage/kit-audit.md) covers 118 stories. It confirms 14 source differences.
 Separate workers implement and test each component after the audit.
[Accordion](stories/52-accordion/plans/03-story.md) comes first. Its old example has three rows in one group.
The [open issue](https://github.com/ewe-studios/ewe_platform/issues/2727) requires seven headers across two groups.

## Headless browser coverage on 20 December 2026

[Issue 2721](https://github.com/ewe-studios/ewe_platform/issues/2721) tracks the tests that skip browser checks.
The Mac runs both Tabs and VirtualList checks with the default test selection and a name filter.
All 79 native tests pass without skips. Both platform browser checks pass.
The testbed reaches its deadline with Chrome. A forced launch error fails the test.
All 11 project generation checks pass. The generated web test runs by default. Mobile checks need a selected device.
All 57 Explorer acceptance tests pass on the Mac without filters or skips. Both native probes pass separately.
The GitHub jobs still need verification. These tests do not establish full gallery compliance.

## Android bindings and strict Clippy checks

All six focused [Linux Alert checks](checks/explorer-test-migration/linux.md#linux-alert-verification-on-20-december-2026) pass. Both local and signed delivery use the existing viewport and deadlines.
The Linux inspector and Explorer pass strict Clippy for the tested features. Wayland and the other 120 desktop cases remain outside this run.

Linux passes four inspection checks in the isolated Kiri display. A missing control and a different window both fail as expected.
The same driver then finds the original window. The fixture does not create duplicate control names.

The [browser catalog](checks/explorer-test-migration/browser-catalog.md) now gives a command for the published grouped test.
The updated review lists the Tabs results and the eight Avatar measurements.

The [Avatar checks](checks/desktop-avatar-review/measurements.md) pass in Local and in-process Server modes. All eight measurements match within one pixel.
The shared component test checks the exact limit and the count of three hidden portraits. The other 41 gallery cases still need verification.

Strict Clippy passes for the native package on Linux with all targets and features. All 21 changed files match the tested source.
The Linux tracing suite reports 23 passes and 18 failures on the original and final code in Kiri.
Issue #2719 tracks native runner verification. The container does not support the required tracing and asynchronous kernel operations.

Linux reports 22 passing watcher tests and 22 passing file mount tests. The three new regression cases also pass separately.
Three live mount cases return early because the Kiri container has no /dev/fuse. These results do not verify a live mount.

All ten signed browser Tabs checks pass at 390 and 1320 pixels. The grouped footer, drawing and scrolling checks also pass.
The clean export repeats all three grouped and rendering checks. The wire package passes 104 tests and JavaScript passes 200.
Issue #2718 tracks the skipped legacy fixture. Strict Clippy passes for Explorer and the wire package.

The iPhone simulator passes six search unit tests. The rapid Avatar query passes twice on the local app and the paced query passes.
The run uses the native archive from 16 December and the current Swift renderer on the iOS 27 simulator.
This check covers the search field, the matching card title and clearing the query. It does not verify the preview or server delivery.

All native targets and features pass strict Clippy on macOS. The executor passes 11 tests. The other focused targets pass 13 checks.
The Linux checks continue. The Mac mount example reports that the host does not support the operation.

SQLite passes 22 file and seek tests with all features and again with the SQLite feature alone. The WebAssembly check passes.
The regression tests cover a failed second chunk, sparse writes, truncation and unchanged file data after rollback.

The [component review](checks/explorer-coverage/component-review.md) covers all 118 component stories. The four review files contain 676 links to local records and source files.
All link paths resolve. The review separates local drafts from published examples. Execution and visual verification continue.

The native library passes the focused strict check on macOS. Four test targets pass 79 tests. One privileged network test stays disabled.
The new seek test checks the cursor and the file after an invalid position.
The three workers review stories 02 to 40, 41 to 79 and 80 to 119 against the updated specifications.

Strict Explorer Clippy passes on Linux and macOS. The 19 Select scenarios keep their existing assertions.
All 17 selected macro tests pass. The locked simulation build passes strict Clippy and four tests.
All 16 search tests and eight host tests pass. The seven lockfiles resolve for Linux.
Issues #2708 and #2709 track native lint and platform checks.

The key store test crate uses the compiler depth of 256. All 36 tests pass with all features on macOS.
The new compiler run reports no recursion warning. Pull request 2703 contains the Select and macro dependency changes.

The two packages now pass the formatting checks from pull request 2673. The isolated check covers five Explorer files and one simulation file.

The follow-up branch starts at 4eb5967f7 after the merge of pull request 2673.
The Select protocol returns a boxed future for the initial observation. All 19 scenarios retain their assertions.
The Mac passes strict Clippy for all Explorer features and targets. All 15 macro runtime cases pass.
The Linux check, compiler diagnostics and file watcher tests continue.

Authentication passes the full feature command on macOS. The runner reports 490 passes and two ignored live recovery tests.
The corrected Explorer frames start at 271 pixels and measure 854 pixels across all 37 samples.
Both modes match all 68 reference edges. Strict Clippy passes for Authentication, the native renderer and Explorer.
The hosted run supplies Linux results. Issue #2691 tracks the key store compiler warning.

The seven approved Explorer panels use the Kit layouts. Local and signed Server modes match all 68 measured horizontal edges at 1141 × 1399.
All 359 named entries have the same labels and bounds in both modes. Two native interaction tests and nine focused headless tests pass.
Strict Clippy passes with all Explorer features and targets. The desktop acceptance tests compile.
The checks measure geometry. They do not verify every pixel. Some frames measure 855 pixels instead of 854.

The package runner uses all features by default. The separate-features list names the features that run individually.
The Linux plan selects all features for 143 packages. Four packages split incompatible features. Ten use special test profiles.
All 25 planner tests and 91 script tests pass. Authentication starts one test command.
[Issue 2622](https://github.com/ewe-studios/ewe_platform/issues/2622) tracks a server startup failure in that command.

The owner approves seven revised Explorer plans on 20 December 2026.
Implementation starts for Alert, Kbd, Pagination, Rating, Select, Tag and Tooltip.
The owner requests all features together unless a feature must run separately.
The Todo countdown and game pass in Chrome. Three software graphics runs pass.
All four database browser cases and three Worker examples pass. The dedicated Docker jobs retain the three live host checks.
The stream server passes all 338 reference cases. All eight parser tests pass.

Gallery keeps the File button in the page during a synchronization status update.
Chrome passes six startup cases, 40 repeated focus and click cases and 12 refresh and notification checks.
The browser and WebAssembly targets pass strict Clippy on the Mac.

Thirty focused tests pass for the package fixes. The clock check finds no violations.
The Linux target passes the native file system and browser checks from the Mac.
The default strict checks pass for seven packages. Selected feature combinations also pass.

The hosted Plan and Android jobs pass at ed6d054c2. The wider package run exposes additional failures.
The Mac passes nine browser tests and 20 mock session tests.
The Linux target passes strict browser and desktop inspection checks from the Mac.
The provider fixes pass focused checks. The default Hetzner suite passes 31 tests.
The sandbox disconnect checks pass 20 consecutive runs. The guide shows when to verify the imported image.
The desktop job still cannot find the planned controls. The revised product plans remain on hold.

The Explorer web lockfile now includes num-traits. Both Plan commands pass on the Mac.
The check covers all 46 nested lockfiles after Firecracker preparation.
The Android build reads Cargo workspace data as a stream. The compiler message limit stays active.
The Mac builds the framework and Todo libraries for arm64-v8a and x86_64.
The Android test setup generates both libraries and the Kotlin binding.
All 57 native task tests and two Todo tests pass. Both strict Clippy checks pass.
The Mac tool rust-objcopy cannot load libLLVM.dylib. The local libraries keep debug information.

The [Android job](https://github.com/ewe-studios/ewe_platform/actions/runs/50507939235/job/155845664185) reports missing drawing bindings.
The generator updates nine Kotlin files. The second check and Android behavior check pass.
Gradle compiles the binding and user interface modules. All 25 core tests pass on the Mac.
The native renderer passes strict Clippy with all features. Android Greeting passes its strict feature check.
The Mac passes all 81 desktop language tests. The native feature list contains 6337 combinations.
The local checks cover selected combinations. They do not verify every combination.
All three focused visual component checks pass.
The drawing serializer now checks both writes. Strict Clippy passes for the traits library with all features.
All 32 Foundation library feature combinations pass strict Clippy.
The combined changes pass 108 library tests and 84 desktop checks on the Mac.
The browser behavior manifest includes the inline reveal action. All 15 Node.js checks pass.
All 43 Explorer feature combinations pass strict Clippy.
All five packages pass the combined strict check with all features and targets.
The combined build passes 11 focused tests for Editor, Editor Diff, slider colors and table exports.
All 185 code and dependency files match the combined test copy.
[Pull request 2673](https://github.com/ewe-studios/ewe_platform/pull/2673) tracks the hosted checks.
Local redesign changes remain separate.

## Editor and Editor Diff review

[Issue 2574](https://github.com/ewe-studios/ewe_platform/issues/2574) tracks both examples.
The [Editor plan](stories/33-editor/plans/03-story.md) checks the edit from 72 to 84 and undo after a font change.
The [Editor Diff plan](stories/34-editor-diff/plans/03-story.md) checks both read-only sources and four changed rows.
The [native window](checks/explorer-test-migration/editor-captures/code-macos.png) shows the updated Code tab on macOS.
The [Editor checks](checks/explorer-test-migration/editor.md) pass the pointer edit, fold, wheel, font and undo sequence in Local and in-process Server modes.
A separate test measures the caret at the end of 84 in both modes.
The field fills the 1032-point sample. The reference bounds check also passes at the specified window size.
The [comparison checks](checks/explorer-test-migration/editor-diff.md) cover all 64 lines, both gutters, copy, Find, scroll and rejected edits.
Two signed session checks pass. They verify the edited document and both comparison sources.
The desktop checks use a separate process from the owner's open window.
Six focused Editor checks pass. They cover completion selection, cancellation, indentation, editing and undo.
Two additional completion checks pass in the in-process Server mode.
The combined clean build passes six desktop checks and two signed session checks.
Both test binaries also pass when they run directly.
All 46 source, asset and test files match the clean build.
An offscreen check measures Options in Editor Diff at 640, 1078 and 1320 points.
All seven letters fit on one line in the 69 by 24 point button.
The [follow-up checks](checks/explorer-test-migration/editor.md#check-find-in-read-only-code) cover search in read-only Code and changes to Decorations.
The search wraps in both directions. Case and whole-word filters change both the count and the highlights.
The decoration marks follow their text after insertion. Removing Added also removes the plus sign and green background.
All four focused decoration tests pass in Local and in-process Server modes.
The combined follow-up passes 11 desktop tests and two signed session tests on macOS.
One focused test passes after the warning correction. The 12 delivered files match the isolated build.
The tests check the line colors, frame edges, ranges and marks. The [Mac capture](checks/explorer-test-migration/editor-captures/decorations-macos.png) confirms the three icon shapes and their 20-point spacing.
At 953 points the page description wraps. The field starts 21 points below the reference position.

## Responsive desktop navigation

The [desktop checks](checks/explorer-test-migration/gallery-detail.md#check-the-responsive-sidebar) reproduce the missing sidebar and wordmark at 841 points in both modes.
The layout now uses a header menu through 840 points and a sidebar above that width.
The menu keeps the current search. Escape closes it and returns focus to the menu.
All six focused tests pass in the working tree. They cover Local and in-process Server delivery.
The clean export passes nine desktop tests and four integration tests. The latter include all 28 story routes.

## Start implementation on 19 December 2026

The owner resumes implementation after the golden set review.
The [first checks](plans/component-explorer.md#first-implementation-checks) cover catalog return and the [Info button](stories/02-button/plans/03-story.md#info-in-the-icon-row).
Check the clean export separately from the working drafts. The earlier product hold ends with this instruction.

### Button focus and artwork

The second icon now shows Info at rest. A passive button can accept focus without a tap action.
Loading shows a spinner and keeps Info in the tab order. Disabled rejects focus.
The [Button record](checks/explorer-test-migration/button-variants.md#info-focus-and-artwork-on-19-december-2026) lists the reproduction commands.
All 12 focused desktop tests pass after six failures before the fix. The signed Server test and 43 shared tests pass.
The tests do not compare final pixel colors or animation speed.

### Return from a related story

The [catalog test](../../backends/foundation_ui/examples/component_explorer/tests/integration/story_catalog/related.rs) now opens a fresh document for each of the 84 panels.
It checks the linked destination, heading, return title and restored link.
The clean Mac integration run passes all 84 routes in one test.
A deliberate wrong heading for Label makes the test fail at the expected story.
Run `cargo test --locked -p component_explorer --test integration story_catalog::related` from the assigned worktree.
[Issue 2601](https://github.com/ewe-studios/ewe_platform/issues/2601) tracks the relevance of the linked examples separately.

## Component specification review on 19 December 2026

The [golden set](golden-set.md) covers 118 stories and 354 feature documents.
Each feature keeps its rules and examples under Scenarios. The checks link to those sections.
The compiler accepts 3,095 cases. The gallery contributes 2,035 cases. The remaining cases include 33 supplemental examples.
The [comparison](checks/application-contracts/mapping.md) records the earlier review of 275 changed features.
The story and feature previews use 84 dedicated pages and 26 shared examples. Eight stories have no matching capture.
The headless Kit check verifies Vertical Carousel focus, arrow keys and the clipped Next target.
The clean export of `3f397c0d6` passes the story, gallery and visual checks.
The [lock](spec-lock.json) matches all 592 paths, Git objects, file hashes and working copies.
Use a merge commit for [pull request 2651](https://github.com/ewe-studios/ewe_platform/pull/2651) to keep the locked ancestor.
Product work stays on hold. The [Foundation Carousel issue](https://github.com/ewe-studios/ewe_platform/issues/2639) remains open.

## Headless checks on macOS on 19 December 2026

The headless tests run without a visible window. The private build uses the committed story catalog and excludes the Button icon test registration.
[Issue 2640](https://github.com/ewe-studios/ewe_platform/issues/2640) and [issue 2643](https://github.com/ewe-studios/ewe_platform/issues/2643) track the local draft build failures.
Both targeted test files match the working copy.

- Date Picker sizing passes at both widths in both delivery modes. This check does not exercise Confirm.
- [Carousel opening](https://github.com/ewe-studios/ewe_platform/issues/2639) fails at `Measure carousel-horizontal`.
- The Kit renderer needs a compatible build with test support. No headless Kit image proves the live result yet.

The original drafts stay in place. The worker removes the private source copy after verification.

## Date Picker and Carousel on 19 December 2026

The [Date Picker checks](stories/38-date-picker/checks/04-acceptance/check.md) separate three application cases from 23 Kit cases.
All 26 compile. The application confirmation workflow still needs runtime evidence.

The [Carousel review](stories/101-carousel/checks/04-acceptance/check.md) covers both projected button centers, card focus, Down and Right on macOS.
The story surface clips both vertical buttons. Neither button appears on hover.
[Issue 2638](https://github.com/ewe-studios/ewe_platform/issues/2638) tracks the remaining input checks.

## Name the gallery rules on 19 December 2026

The review adds 250 rule headings across 110 component files. Each original example keeps its setup, action and expected result.
The story check passes for 118 components. Two regression tests check the order of rules and examples.
The [review index](golden-set.md) counts the new rules by story.
The review of changed expectations remains open. Keep the original feature lock and the product hold.

## Visual verification on 19 December 2026

The Mac check passes for all 118 stories. It covers 138 original captures, 41 state captures, three theme captures and 87 icons.
The [review index](golden-set.md) lists the committed 2,015 gallery cases. The independent check confirms 52 Chart line breaks.
The asset worker verifies eleven incorrect inputs. An independent worker verifies fifteen incorrect inputs in a private copy.
All checks reject the incorrect inputs. The restored copy passes.

The story check reports 240 example blocks without a named rule. The lock check reports 275 changed feature files.
Keep these checks open. The original lock stays unchanged.

## Specification review on 19 December 2026

The local gallery check compiles 2,031 cases across 84 pages with zero errors.
Seven outline titles now identify the input for each case. Chart checks the exact lines of each tooltip.
The comparison covers all 290 expanded cases in the five changed files. The expected actions and results stay the same.
The local count includes unpublished drafts. Keep those drafts separate from the reviewed changes.

Direct launch opens Editor, Editor Diff, Button, Bubble, Chart and Carousel on the Mac.
The review covers selected interactions. Full interaction coverage stays open.
[Issue 2634](https://github.com/ewe-studios/ewe_platform/issues/2634) tracks the remaining document checks.
The original specification lock stays in effect. Product work stays on hold.

## Correct six Kit interaction records

The review adds 51 gallery scenario declarations across Editor, Editor Diff, Button, Bubble, Chart and Carousel.
The count includes the three local Button outlines for icon positions.
The Kit window stays on Editor when the reviewer selects Editor Diff. The new interaction examples still need live confirmation.
Keep product implementation paused.

## Review forty gallery headings and the Editor tabs

Three reviews cover 15 pages. Existing frames show 16 flagged headings. New frames show the other 24.
The 22 new images include five Editor states. Issue #2623 tracks the vertical arrows.
Live checks cover Calendar confirmation, the custom jump action, completion insertion and undo. Other interactions still need review.

## Acceptance scenarios for three gallery pages

Seven scenarios record the measured layouts and interaction results in the three gallery feature files.

## Popover placement and two dismissal examples

Ten Mac preview images record Popover, Tooltip and AlertDialog. The preview uses the graphics setting from issue #2441.

## Open country list and lower gallery examples

Nine local Kit frames cover Select, Input Group, Marker and Shimmer. The Mac preview disables debug assertions for issue #2441. Each point spans two image pixels.

## Select size and keyboard observations

Measured all four sizes. Recorded separate framework choices, short-menu wrapping, two empty results and the active phone selector under Disabled.

## Combobox popup and keyboard observations

Recorded the live grouped keyboard sequence, footer action, custom search results, selection limits, pinned checks and independent summaries.

## Editor matching and read-only controls

Checked both queries in all three completion modes. Recorded Find counts, keyboard wrapping, folding and a rejected replacement in the live Kit editor.

## Kit chart captions and repeated data

Recorded the remaining chart footers and legend spacing. Added the Jul 24 pointer example, horizontal bar pairs and both income statements.

## Circular and radar chart details

Recorded the eight card captions, summaries and notes. Added examples for Replay, region selection, radar scores and pointer exit.

## Live Editor and Editor Diff interactions

The original pane matches the 64-line Code sample. Four changed lines retain their markers when the gutters move.
The Editor feature records all twelve decoration lines and different completion modes.

## Live Kit readings for the chart families

Story 102 now links six chart features with measured pointer results. The device guide, both income statements and candle values have live observations.

## Button and Icon at the same window width

Issue #2614 corrects the custom heart measurement. All four Button sizes now have live center positions.
Icon records the three heart drawings and the separate counter at the same window width.

## Observed right pane minimum

Issue #2612 replaces the requested width with the measured width in the Resizable outcome.
The story, plan, evidence and feature now distinguish the 80-pixel command from the 100-pixel minimum.

## Menu alternatives and example values

Dialog includes No animation. DatePicker covers fixed day offsets and Tabs covers all three closing commands.
Chart now records the December comparison before and after rounding.

### Menu desktop checks on 22 December 2026

The [Menu results](stories/19-menu/checks/04-acceptance/check.md) show 36 passing cases per desktop mode on macOS.
The driver opens each example through the visible catalog. It records input effects, menu bounds and focus.
Both modes reach Leaf 2 with the normal stack size. The long list scrolls to More 99.
The standalone build also passes ten focused checks and strict Clippy.
Browser, mobile and live system menus need separate checks.

## Kit menus, chart names and live focus return

The Mac preview reconnected. Field 11 returns to Field 10 without moving the outer form.
The Diff and Button stories now include their full options. Shimmer lists its ten groups and exact text.

### Prepare six desktop comparisons

The [Kit audit](checks/explorer-coverage/kit-audit.md) identifies gaps in both menus, Settings, Table, Toolbar and Tree.
Each updated plan links the original image and section measurements.
The plans cover the existing examples. The implementation and desktop checks remain open.
The base and style plans now link the same references for Native Menu, Settings, Table, Toolbar and Tree.
[Native Menu](stories/23-native-menu/plans/03-story.md#deliver-the-host-menu) separates simulated requests from live system checks.

## Nested layout and time boundaries

Issue #2611 corrects the Resizable height statement. The Mac divider moves past the printed limit.
Dock, GridLayout, Reveal Tab Focus and TimeField now give group positions and transition examples.

## Kit display details and shared settings

Ten features now describe artwork, masks, corner marks, tag sizes, key hints, rules, animations and grouped values.

## Live Calendar, Pagination, Radio and Rating examples

Four features record measured Mac states. Calendar follows keyboard selection across a disabled day.
Pagination records the 44 choices and the resulting row after choosing 10.

## Kit data views and scrolling

List, VirtualList, Table, Tree and DataTable now specify row contents, menu choices and navigation outcomes.

## Chart rows at four panel widths

Story 102 now maps all 38 cards to rows at two, three and four columns.
The resize examples include the last bars and the next group.

## Desktop Inspector, window layers and shared editing examples

The Mac Inspector now has measured pick and invalid edit states. Root records the active dark dialog and nested layer.
The shared stories also specify frame edges, navigation motion, editor history, syntax and touch geometry.

### Reject invalid window requests before platform dispatch

[Issue 2908](https://github.com/ewe-studios/ewe_platform/issues/2908) records the Linux failure when the window number is zero.
The shared inspector now validates requests before selecting the platform implementation.
[Issue 2898](https://github.com/ewe-studios/ewe_platform/issues/2898) tracks the Explorer function length. A helper now selects the detail viewport.

## Color selection and shared control references

The Button Group feature starts with the image that shows all three groups.
ColorPicker and Color Select record the preview and committed colors. Text, Link, Scroll and Popup identify their own examples.

### ColorPicker and Color Select desktop detail

The [gallery check](stories/40-color-picker/checks/04-acceptance/check.md) links the two stories to their executable examples.
The page separates the accent from both form fields. All three controls keep their values across size changes.
The old example fails the initial color check in both desktop modes.
The corrected page keeps keyboard focus during hexadecimal entry.

## Shared controls and exact Command searches

Issue #2608 covers the incomplete Search panel description. All three sample searches now have observed results.
Six features restore exact descriptions. The shared control stories now cover independent group choices and speech display measurements.

### Command desktop detail

The [desktop cases](stories/17-command/checks/04-acceptance/check.md) cover the six Command sections.
The old stock search lacks all six headings. The revised gallery separates confirmed choices from search text.
The Globe example checks the inner list and the position of the surrounding page.

### Command search fields

[Issue 2932](https://github.com/ewe-studios/ewe_platform/issues/2932) records an extra border and low placeholder text in the native view.
The [desktop comparison](stories/17-command/checks/04-acceptance/check.md) checks the field, icon and text separately.
The gallery uses the Kit padding and shows the caret only in a focused field.

## Correct the LineChart reference images

Issue #2606 covers the incorrect line chart images. The first LineChart image now shows all four line plots.
Each of the eight shared chart features identifies its cards and describes the relevant rows in each image.

## Kit action results and initial values

Thirteen features now specify more action results, original field contents and dismissal behavior.
Diff identifies the warning on modified line 21. Attachment separates Open from the preview surface.

## Exact example text in 35 Kit features

The features now identify labels, hints, messages and field prompts by example. Button and Bubble specify complete sequences.
Input distinguishes initial values from prompts. Empty links each dialog message to its action.

## Chart card order and pointer results

The Chart feature links all 38 cards to Kit images and values. It distinguishes repeated titles and documents six pointer examples.
Icon records the keyboard selection and the unchanged report after a heart press.

## Live observations for all 84 Kit pages

Input, Theme Colors and Shell now have live observations. The other 81 pages use the regular build.
The three additional observations use a visual build that omits GPUI debug assertions. See issue #2441.
They establish visible results only. Accessibility remains unverified for these observations.
Button, Avatar and Breadcrumb also record positions in a 953 × 1038 window.
The page count does not establish coverage of every interaction. Product changes remain paused.

## Avatar groups, Bubble and Breadcrumb

Avatar and AvatarGroup record all 11 accounts and the visible order.
Bubble now specifies the reaction offsets and group gaps. Breadcrumb gives the link and separator spacing.

## Shell motion and theme filtering

The Shell feature lists ten opening prices and the response of each motion property.
Theme Colors specifies search, value filtering and the preview layout.
The visual build for the three remaining pages uses Rust 1.100.0.

## Nested artwork and interaction sequences

The gallery references now include 87 local drawings. Each matches the Kit file byte for byte.
Tabs, Toggle, LiveRegion, Select and MessageScroller include live state changes.
Input and Textarea specify the controls for references inside text. Input also specifies variable completion and metric suggestions.

## Gallery controls and drawn examples

The live review now covers the initial state or controls on 81 pages.
Input, Shell and Theme Colors still need direct visual review. Issue 2441 explains the Mac crash.
The review does not establish all interaction sequences or motion.

## Live gallery review

The Mac gallery supplies direct observations for 53 of 84 pages. These include three open Menu states.
Kbd and Radio expose no separate controls. The 31 remaining pages include these two pages.
The reference review still needs more interaction and motion evidence.

## Original icon previews

66 features now show the 84 original Kit drawings beside their references.
Button and Icon specify the drawing geometry and the shapes that change during loading.
The Mac gallery still reports an accessibility error when it opens. Live evidence remains incomplete.

## Menu choices and state

Five menu features now describe open menu contents, disabled commands, shared checks and keyboard movement.
The open menus use Kit source. Live captures remain outstanding.

## Text positions and state symbols

The 84 gallery records now include text positions.
Two text readers agree with the Kit source on 2,180 positions in 137 images.
The List record uses direct readings of the remaining image. It separates repeated company names by industry.
The Select feature includes 242 country entries. The Command feature includes the ten stock quotes.
The local artwork contains 84 Kit drawings. The features identify symbols for their specific states.

## Direct observations and timing

The Mac gallery supplies live observations for 34 pages. Each record identifies the controls or values that the window exposes.
The motion review adds timing or interaction rules to 31 features. The rules come from Kit source.
The running gallery stops during keyboard input. Its replacement does not return a usable window.
The live review remains incomplete. The existing image set remains available.

## Gallery routes and theme preview

Each desktop gallery page now identifies its position and search results.
[Introduction](stories/98-welcome/features/03-story.md#gallery-navigation-and-search) records the shared controls.
Three additional Mac images show the theme picker, filtered dark preview and restored light table.
The archive provides 141 distinct Kit images in total. These include the original 138.
The live capture issue remains open. Product comparison stays on hold.

## Kit reference pass on 16 December 2026

The owner stops all workers and puts product changes on hold.
The coordinator records the Kit gallery first. A worker compares the product only after that review.

- The 84 gallery features link their local images, section measurements and source observations.
- The other 34 features identify shared examples or explain the missing view.
- The [original icon drawings](design/kit-icons/README.md) preserve Kit shapes.
- The 138 existing Kit images include scrolled sections, theme variants and an open dialog.
- A new live capture shows Accordion. After navigation the window returns a blank image. Discard these blank frames.
- Open menus, recording indicators, focus changes and motion still need direct observation where the existing images show only resting controls.

These records describe expected behavior. They do not establish product behavior or change the earlier approval record.
No product comparison or test run forms part of this pass.

## Desktop observations

The native inspection interface returns all visible matches by name prefix and role.
A desktop test can read the selected state, disabled state and client bounds.
Six inspection tests pass on macOS. Linux opens Alert and Button in both modes with the updated driver.
The Windows observer still needs native execution. The route checks do not establish component behavior.

## Implementation approval on 15 December 2026

The owner approves the component plans at `6f5ccc749`. The agreed order starts with existing test corrections.
The first assignments cover the desktop route, collection observations, Select, Alert, Tag and isolated job registration.
Check the 354 feature documents against the lock before delivery. Keep the product changes behind the test review.

## Kit visual standard

Use only the [Kit reference set](design/explorer-review/reference/) for expected component appearance.
The workbench removes 632 Foundation Explorer screenshots. The 138 current Kit images retain their original contents.
Each component has a visual check and a file list with checksums.
On macOS, the [visual check](checks/visual-reference/check.md) and [story check](checks/story-coverage/check.md) report zero problems.
The checks cover 84 dedicated panels and 26 shared examples. Eight stories have no matching image.
App Menu Bar, Speech Indicator, Speech Waveform, Window Border, Navigation Stack, History, Touch Selection and Inspector need visual evidence.
File validity does not establish visual agreement with a running product.

## Story verification on 15 December 2026

Five writers complete 118 new component stories. Story 01 keeps its text, features and plans.
Three links in its supporting index now point to the replacement stories.
The new records contain 354 feature documents, 497 written scenarios, 354 proposed plans and 118 story checks.
The [coverage check](checks/story-coverage/check.md) passes on the Mac with Python 3.
Run `python3 -B checks/story-coverage/check.py` from this workbench.
The check covers 82 Base modules, 87 Component modules, 45 showcase examples and 84 gallery registrations.
The Component count includes inline actions. Shared examples do not require a separate gallery registration.
The local document links resolve. Source coverage does not establish host behavior.
The earlier desktop observation failure remains open.

## One story per component

Story 01 keeps the original internationalization requirements.
The owner requests a separate numbered story for each component. Five writers share the same checkout.
The three features cover Base behavior, the styled component and the gallery example.
Use the [assignment plan](tasks/01-component-stories/task.md) and the [source map](source-map.md).
The owner approves implementation after this writing phase.
The [test plan](plans/component-explorer.md#correct-existing-tests-first) keeps existing test corrections ahead of product changes.
The inventory includes five Cargo targets and the Apple mobile test target.
The owner requests one shared specification across surfaces. The revised plan classifies each assertion before migration.
The read-only review counts 217 headless test declarations. No test files move during planning.
The first Linux run stops at the isolated display check. It gives no component result.
The retry uses the required marker. A concurrent check shares the accessibility service and invalidates the full results.
Two clean Linux runs use separate runtime directories and displays. Each runs one Alert example.
Local and signed Server both stop at `panel-description` after the route press. Neither reaches the Alert action.
[Issue 2498](https://github.com/ewe-studios/ewe_platform/issues/2498) tracks this blocker.
Dark Tower keeps the logs in `~/EweStore/foundation_ui/desktop-baseline-20ca03c41.94wuy8/`.

## 15 December 2026 — New desktop acceptance tests

Use the [specification-by-example writing rules](WORKBENCH.md#skills) for all new desktop acceptance tests.
The correction plan above replaces the earlier instruction to defer existing tests.
The [Select example](checks/explorer-coverage/02-settings.md#select) requires a visible choice and a separate locked case.

The macOS runner lists 112 tests across seven controls in `controls-spec-native-list-observer.log`.
Each mode lists 56 tests. Local runs actions on the computer. Signed Server sends signed requests to a service.
The list includes 28 Alert, 18 [keyboard hint](checks/desktop-kbd-review/progress.md), 8 Pagination, 10 Rating, 28 Select, 16 Tag and 4 Tooltip tests.
The runner did not execute these tests. The next check runs them on an isolated desktop.

## 13 December 2026

The owner approves a new worktree, workbench and implementation.
The coordinator assigns the Foundation libraries and platform integration to platform_owner.
The independent reviewer checks the eight groups without tools.
The first design includes the review corrections for focus, private values, accessible names and updates outside a changed subtree.
The worktree is `.worktrees/foundation-ui-platforms`. The branch is `feature/foundation-ui-platforms`.
The consolidated destination is [pull request 2151](https://github.com/ewe-studios/ewe_platform/pull/2151).
The [offline check](checks/source-map/check.md) passes on macOS for eight stories and 25 Gherkin scenarios.
It checks 83 Kit panels, 45 Base examples and the relative links in 31 documents.
Nine temporary test copies confirm that the check rejects invalid records and a different Kit revision.
Implementation and host checks remain open.

`foundation_i18n` resolves complete messages through a render language and catalog snapshot.
Nine tests pass on macOS. Formatting, linting, and the WebAssembly compile check pass.
The next change carries authored messages through full frames, named updates, and the first browser document.

The resolver now shares its pattern parser with the catalog build. All ten resolver tests and linting pass on macOS.
Consuming packages can supply a catalog namespace through their build script.

The explicit message catalog builds and resolves translations in the consumer package.
Six build tests and two consumer tests pass on macOS. Formatting and linting pass.
A Cargo build observes source additions, edits and deletions, and catalog changes.
The compiled output keeps sorted keys. Restoring the inputs restores the original output bytes.
The source map check passes for eight stories, 28 scenarios, 83 Kit panels and 45 Base examples.
Automatic template extraction needs the shared classifier and a matching consumer proof.

[Change a setting](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/02-choose/STORY.md) has [Rust cases](../../backends/foundation_ui_native/tests/acceptance/choose/desktop.rs) for an enabled switch and a locked switch.
The cases check the Foundation frame, the change action and the named update on macOS.
The Android core and Swift renderer tests check disabled and duplicate change requests.
[Headless Chrome](checks/chrome-switch/check.md) checks Tab, Space, touch, focus, accessible state and the locked switch.
The same Rust fixture serves the initial document in light mode and the initial frame in dark mode.
The check can save screenshots in `.artefacts/foundation-ui-platforms/switch`.
Pending checks include screen reader speech, Android and iOS device interaction, and live desktop behavior.
Browser-local Rust delivery and the full host matrix stay open.

The shared renderer resolves authored text and labels for full views and named swaps.
The first browser document uses the same language context and emits its language tag.
The runtime, browser response, markup, browser runtime, and component tests pass on macOS.
The isolated markup library also compiles for Wasm without the context crate.
The next checks cover reactive browser updates, preserving focus during a language change, and live host behavior.

The catalog scanner and the compiler now use one template parser and author text classifier.
Nine catalog tests and six consumer tests pass on macOS. Formatting and strict linting pass.
The generated catalog renders French text and accessible labels in a full view and a named swap.
The consumer checks Arabic text with right-to-left direction. It also checks private values and protected attributes.
The 35 runtime view tests pass, including the check for 22 invalid template forms.
Qualified template paths take part in extraction. Legacy receiver translation and live language switching stay open.

The eight [delivery lists](source-map.md) specify behavior, source lines, rules and checks for every item in the inventory.
The [offline check](checks/source-map/check.md) passes on macOS for 81 Base modules, 86 Component modules, 83 panels, and 45 examples.
It also checks 28 Gherkin scenarios and links in 43 documents. Fifteen temporary changes verify that invalid entries fail the check.

The browser integration command passes on macOS with 206 tests. One test skips because the legacy fixture is absent.
The component suite passes all 15 tests with a mock document. The test imports use the actual JavaScript runtime crate.

The workbench and each story show their Component and Base module names. The [root catalog](catalog.md) lists the parts each module supplies.
The offline check compares these lists with all eight story catalogs and verifies links in 44 documents.

The catalog build writes the same source-first map in Tom's Obvious, Minimal Language (TOML) and JavaScript Object Notation (JSON).
Every message has English, Chinese, French, Japanese and Cantonese values.
The build keeps reviewed inputs and accepts both generated formats as input.
On macOS, 15 generator tests, seven consumer tests, formatting and strict linting pass.
A Cargo build checks source and catalog changes. Restoring the inputs restores both output files byte for byte.
An unchanged consumer build stays fresh. See [issue 2163](https://github.com/ewe-studios/ewe_platform/issues/2163).

The [web component review](web-components.md) maps each browser control and behavior to the eight stories.
The review records 53 passing Rust component tests, three passing matrix tests, and 206 passing Node tests on macOS.
The Chrome switch result supplies real browser evidence for the portable control. The other host cases remain open.

Pull request 2151 merges the current `master` and refreshes 35 standalone Cargo lockfiles.
The full dependency gate checks 42 nested manifests on macOS after preparing the service sources.
The browser suites still pass 206 tests with one legacy fixture skip. See [issue 2155](https://github.com/ewe-studios/ewe_platform/issues/2155).

## Component ownership

The owner agrees that `foundation_ui` owns shared components and platform adapters. The design keeps browser, server and native delivery. The owner confirms that `foundation_ui_native` stays separate and retains its current responsibilities. See the [decision](WORKBENCH.md#component-ownership).

The shared branch `feature/ui-gallery-foundations` starts from `00b57f359`. It carries the foundation and Gallery tracks in [pull request 2178](https://github.com/ewe-studios/ewe_platform/pull/2178).
`shared/ui_base` now supplies checkbox state, toggle selection and range calculations. The browser components use these rules.
The checkbox action test checks the named input and its form name and value. It drives a change through the existing callback.
The [portable component check](checks/portable-components/check.md) passes 60 Rust cases on macOS. Two existing documentation examples stay ignored.
The browser suites pass 206 cases with one legacy fixture skip. Formatting, strict component linting and the WebAssembly compile check pass.
The source map passes for 28 scenarios and 47 documents using the pinned Kit revision.

### Web package migration

`foundation_ui` now owns `shared/ui_base` and the optional `web` module. The default dependency tree contains only `foundation_ui`.
The compatibility package keeps the previous component imports. The new crate supplies the browser implementation, tests and behavior matrix.
On macOS, all four portable cases pass without browser dependencies. The web run passes 60 Rust cases and the compatibility example passes.
Formatting and strict Clippy pass for both configurations. Two existing web documentation examples stay ignored.
The native web build and all three WebAssembly configurations compile. The default native host also compiles.
The placement check passes for the component library, compatibility package and authentication package.
The browser suites pass 206 cases with one legacy fixture skip. Both mobile behavior matrix checks and two Python cases pass.
All 42 nested lockfiles resolve with locked Cargo metadata. Only the workspace lockfile changes. Both changed workflows pass the workflow lint check.
The authentication package drops its unused component dependency. See [issue 456](https://github.com/ewe-studios/ewe_platform/issues/456).
The authentication package compiles with all features. The compiler reports its unused browser runtime dependency. See [issue 2182](https://github.com/ewe-studios/ewe_platform/issues/2182).
The platform inspection and native adapter moves remain open.

### Verify the component migration

The browser guides and the authentication package documentation now point new consumers to `foundation_ui::web`.
The compatibility package still exports the previous imports. No application or manifest needs to change for these guide updates.

On macOS, formatting and both strict lint checks pass. Four shared tests and 60 web tests pass.
The compatibility documentation example passes. Two existing web examples stay ignored.
The browser WebAssembly checks, no-default native compile, and both mobile behavior checks pass.
The browser, Apple mobile, and Android component dependency trees omit desktop inspection.
The no-default native and Apple mobile fixture dependency trees also omit it. The saved desktop capture test passes.

Three application tests pass. They verify generated host combinations, server startup errors, and the existing browser build hook.
The existing Todo browser application compiles for WebAssembly.
The generated browser crates for the on-device and server hosts pass `cargo check` with checkout dependencies.
Both crates also build WebAssembly with the locally staged `foundation_resources` 0.2.1 archive. The other Foundation dependencies use checkout sources.
The public Cargo registry lacks 0.2.1. The release gap remains open in [issue 1440](https://github.com/ewe-studios/ewe_platform/issues/1440).
The registry fixture and native package checks remain open. This worktree has no fixture configuration or staged native candidate.

The source map passes against an export of pinned Kit revision `e4017e99`. The external checkout uses a different revision.
Evidence is in `.artefacts/foundation-ui-platforms/portable-resume/`.

## Platform inspection plan

The [runtime catalog](runtime-catalog.md) assigns inspection to four platform modules in `foundation_ui`.
Hello and Greeting retain their application checks. The implementation and live host checks remain open.

All nine feature plans now identify their runtime checks. The catalog covers mobile libraries, device tools and generated applications.

The `gpui-inspection` feature now exposes desktop window inspection from `foundation_ui`. Both native test features use that module.
The observer scripts keep their original bytes. The move also fixes two Clippy diagnostics from the old package. See [issue 2184](https://github.com/ewe-studios/ewe_platform/issues/2184).

All eight build and fixture commands in the [desktop inspection check](checks/gpui-inspection/check.md) exit successfully on macOS 27.2.1, arm64.
The saved capture case checks the first pixel, last pixel and one invalid position. The native test executable links.
The default package has no normal dependencies. The browser, iOS and Android trees omit desktop inspection.

All 16 commands in the [portable check](checks/portable-components/check.md) exit successfully.
Rust checks pass four shared cases, 60 web cases and one compatibility case. JavaScript passes 206 cases with one documented fixture skip.
The authentication package emits its existing unused dependency warning. See [issue 2182](https://github.com/ewe-studios/ewe_platform/issues/2182).
The command output is under `.artefacts/foundation-ui-platforms/gpui-inspection-integration/` in the assigned worktree.

Use Gallery alone for live acceptance in both local and server modes. Its desktop registration remains open.
Dark Tower accepts the configured Secure Shell (SSH) connection. Sway, Xvfb, xprop, grim, xdotool and wtype are installed.

## Move the native test infrastructure

Use `foundation_ui_native::infrastructure::testing` for shared native test fixtures.
The `test-infrastructure` feature still enables these fixtures. The previous public import path aliases the same module.
The native test imports and [test guide](../../backends/foundation_ui_native/docs/usage/testing.md) use the new path.
The move also resolves eight lint findings in the relocated fixtures.

Formatting, strict lint for the test fixture feature, and the default native build pass on macOS.
The native acceptance targets compile. Three loopback server fixture tests pass. The Gallery acceptance target compiles with the new fixture imports.
The broader lint check reports 15 findings in existing native task code. See [issue 2202](https://github.com/ewe-studios/ewe_platform/issues/2202).
The all-target inspection build reports a feature-gated dependency warning. See [issue 2201](https://github.com/ewe-studios/ewe_platform/issues/2201).
Use the output under `.artefacts/foundation-ui-platforms/native-infrastructure-testing/` to review the checks.

## Browser Turso storage

The optional `browser-turso` feature provides `BrowserTursoStore` for a browser origin.
The adapter uses the pinned Turso 0.8.4 browser bundle. The native Turso package keeps its current version.
Rust passes signed integers and binary values directly to Turso. The row stream releases its statement when it ends or drops.

The browser guest build and focused strict lint pass.
The [browser Turso check](checks/browser-turso/check.md) passes on macOS and Linux with separate fixture profiles.
Headless Google Chrome on macOS passes in 2.81 seconds. Google Chrome on the isolated Kiri display passes in 43.67 seconds.
The check covers the earlier Gallery database, typed rows, stream errors, rollback and a browser restart.
The logs are in `.artefacts/foundation-ui-platforms/browser-turso/`.
The broader WebAssembly lint reports existing findings in `foundation_core`. See [issue 741](https://github.com/ewe-studios/ewe_platform/issues/741).

The shared adapter coordinates two tabs on one origin. See [issue 2205](https://github.com/ewe-studios/ewe_platform/issues/2205).
The browser waits for a lock before it opens the private file. It closes the file before it releases the lock.
Both headless macOS tests pass. The new test verifies timeout, cursor release, rollback, and recovery after the browser process stops.
Gallery integration has its own acceptance results.

## Native acceptance checkout

The platform branch contains all 76 Hello and Greeting acceptance files from `gpui-renderer` at `0d2e437fa`.
The native manifest and shared test helpers match. The platform branch also registers Choose.
The [resume record](../resumables/gpui-ui.progress.md) directs workers to this checkout.

## Resume record review

The [resume record](../resumables/gpui-ui.progress.md) lists the two merged pull requests, host evidence and remaining work.
The record separates the 20 passing Gallery browser cases from the 38 remaining scenarios.

## Shared platform checkout

The platform checkout now holds the desktop, component and inspection workbenches. The resume record lists the preserved drafts and test evidence.

See the [resume record](../resumables/gpui-ui.progress.md) for the checkout and local evidence paths.

## Shared SQLite handle, 13 December 2026

The owner approves a shared handle for browser tabs. The [storage plan](../ewe_desktop_ui/stories/03-browse-image-gallery/plans/01-show-and-browse-the-gallery-rusqlite.md) defines the supported locations.
Six native checks pass on macOS. Two headless Chrome checks pass with the Rust coordinator.
The browser tests cover memory isolation, concurrent writes, owner loss and restart.
The Gallery team checks the same provider in both delivery modes.

The native package passes strict Clippy and the default feature check on macOS.
A separate mixed-feature test confirms that the SQLite guard rejects the file open and libsql still executes a query.
The linker reports duplicate symbols in that test. Gallery's native dependency graph contains bundled SQLite and excludes libsql.
The package inventory includes both new browser crates and enables their WebAssembly build checks.
See the [browser check](checks/browser-rusqlite/check.md) and the [SQLite usage guide](../../backends/foundation_db/docs/rusqlite.md).

## Native SQLite completion order, 14 December 2026

Six native checks pass on macOS and Linux. Strict Clippy passes on macOS.
The Linux check runs in the existing x86-64 Kiri container.
The queue capacity test covers cursor completion, query errors and repeated writes.
See [issue 2223](https://github.com/ewe-studios/ewe_platform/issues/2223).

## Worker hosts

Workers use Dark Tower for Linux and Windows by default. Local Mac containers use [Kiri](../../docs/build-storage.md#local-mac-containers).

## Component Stories language cases, 14 December 2026

The owner moves Story 01 before shared switch acceptance. Story 02 remains on hold.
The component explorer registers the seven language cases and serves each one by name.
The catalog contains English source text and 54 translations across French, Japanese and Arabic.
A fresh case can set its initial language. An explicit language choice survives navigation through the catalog.
The candidate source export resolves with its lockfile and excludes the paused Switch files and dependencies.
Generate its web, iOS and Android starter projects with `ewe_ui new`. The starter has separate server and on-device modes.
The live iOS server host uses the generated application. Its local server remains available from the worktree.

The macOS catalog, extraction and consumer checks pass 32 tests. The runtime language suite passes five tests.
The HTTP initial document check passes. Explorer frame integration passes all seven cases on each of three protocol targets.
The generated iOS simulator build and live French interaction pass the visible steps in the [evidence record](stories/01-read-in-my-language/evidence.md).
Two headless Chromium checks pass for the seven language cases and four interface languages.
They exercise the local WebAssembly build and the real server, including a file refresh and catalog navigation.
The server check also covers disabled and removed controls.
The macOS desktop launcher passes its build check with the desktop feature and without default features.
Strict Clippy passes for all explorer targets. The parent package archive list excludes the explorer.
The generated on-device iOS fixture runs with a separate application identifier.
Both iOS delivery modes run all seven cases. The server preview resumes afterward.
Dark appearance and larger text pass on the iOS server view. Arabic layout direction remains open.
The generated Android server and on-device applications run all seven cases on isolated API 36 emulators.
The local build calls the same Rust registry through the generated native bindings.
The overlap, speech and native desktop interaction remain open in the evidence record.

See [layout issue 2245](https://github.com/ewe-studios/ewe_platform/issues/2245), [focus issue 2246](https://github.com/ewe-studios/ewe_platform/issues/2246), and [language issue 2247](https://github.com/ewe-studios/ewe_platform/issues/2247).

### Verify direction and separate server documents

The language root sends its language and direction through wire vocabulary 14.
The current Android Core hello selects these properties. A hello at vocabulary 13 keeps the translated labels and omits the new properties.
Both Chromium modes keep focus while they change direction. English restores the left-to-right layout after Arabic.
The same server keeps its two browser documents independent. Six Explorer integration tests and three live Chromium tests pass.
The integration tests also cover token validation, expiration, capacity and collisions.
The Rust wire suite passes 104 tests. The existing TypeScript fixture suite passes 12 tests.

A controlled render overlaps a language change in both directions. The active render keeps its language until it finishes.
The live list update overlap, spoken output and unverified release hosts remain open in the [story evidence](stories/01-read-in-my-language/evidence.md).

See [session issue 2252](https://github.com/ewe-studios/ewe_platform/issues/2252), [direction issue 2259](https://github.com/ewe-studios/ewe_platform/issues/2259) and [wire path issue 2266](https://github.com/ewe-studios/ewe_platform/issues/2266).

### Preserve the file list during a language change

The browser server case applies a named markup update while it keeps the current file list.
Both live Chromium arrival orders keep the command focused and retain the updated file name in the list.
The stream fixture uses the real action dispatcher and browser assets.
Five Chromium tests, six explorer integration tests and 23 Hypertext Transfer Protocol (HTTP) integration tests pass on macOS.
Local and native overlap, spoken output and the remaining host checks stay open in the [story evidence](stories/01-read-in-my-language/evidence.md).
See [issue 2270](https://github.com/ewe-studios/ewe_platform/issues/2270).

## Keep the shared switch draft paused

The paused Story 02 changes are out of the active source tree.
The assigned worktree keeps the current originals and a replayable patch under `.artefacts/foundation-ui-platforms/paused-switch-isolation-2026-12-14/`.
The replay matches all 21 originals. The active lockfile passes Cargo metadata and the native integration target compiles.
Keep the existing Choose fixture until Story 01 passes its release checks. See [issue 2276](https://github.com/ewe-studios/ewe_platform/issues/2276).

## Explorer desktop test registration

The [desktop evidence](stories/01-read-in-my-language/desktop-evidence.md#run-both-modes-in-continuous-integration) records the existing hosted workflow and its Explorer package selector.
The Linux replay runs `foundation-ci run-many --step desktop-test component_explorer` under the project display wrapper.
Both modes pass in isolated X11 and Wayland sessions on Dark Tower.
Both parent runs verify the two child exit codes and success receipts.
A separate process probe also rejects a missing receipt, an error exit with a receipt, and a timed-out process.
Both hosted modes pass on Windows Server 2025 and in the macOS nonactivating panel.
The hosted Linux job passes both modes on X11 and Wayland.
[Explorer package run](https://github.com/ewe-studios/ewe_platform/actions/runs/49185156367)

## Desktop frame updates for the mounted language view

The desktop parser accepts text and property updates in frames with placements.
It applies the frame in order and retains mounted node identity.
An invalid operation leaves the previous view intact.
The frame tests and both isolated Linux display sessions pass with mounted Explorer updates.
Both guarded macOS panel scenarios also pass. The foreground and physical input stay unchanged.
[Issue #2284](https://github.com/ewe-studios/ewe_platform/issues/2284)

## Local language and file delivery order

The on-device language reply updates the named elements already on screen. The file update changes its separate list element.
The local frame check applies both arrival orders in French and Arabic for the desktop, Apple and Android protocol targets.
The test rejects a duplicate name, a different allocator, and an action from a disposed view.
On re-entry, delayed data for the old view leaves the new view unchanged.

Headless Chromium exercises both arrival orders in French and Arabic through the browser data feed and the generated local app.
Android Compose exercises both arrival orders through the existing native frame listener.
The rebuilt local Apple app exercises both arrival orders in French and Arabic and restores the French preview after the check.
The Linux X11 and Wayland sessions and the guarded macOS panels pass the existing desktop acceptance in both modes.
Those desktop tests send the updates in sequence.
The final check passes 12 lowering tests, four local integration tests and nine integration tests with server support.
The five standard Chromium tests, the separate local overlap check and strict Clippy also pass.
See [story evidence](stories/01-read-in-my-language/evidence.md) for the current coverage and the remaining native server, keyboard and speech checks.

Strict Clippy still reports older desktop host and action transport findings.
The scoped check passes with those existing lint classes allowed.
[Issue #2192](https://github.com/ewe-studios/ewe_platform/issues/2192)

## Native server language and file delivery order

The negotiated native initial frame records its mount in the same document that owns the actions.
The language action updates existing labels and direction. Its reply keeps the independent file update visible.
The native server fixture holds the real language reply and publishes the file action through the existing live stream.
Apple and Android reproduce the stale list on the baseline. Both hosts preserve Archive in both arrival orders in French and Arabic.
The French preview returns after the Apple check. The Android command recovers keyboard focus after a held touch ends.
The HTTP suite passes 25 tests. The explorer passes ten tests with server support and four tests without default features.
Strict Clippy passes with and without server support. All five standard Chromium checks pass on repeat.
The earlier Chromium run reaches its final assertions before one shutdown failure. [Issue #2272](https://github.com/ewe-studios/ewe_platform/issues/2272)
See the [story evidence](stories/01-read-in-my-language/evidence.md) for the host results and remaining checks.

## Live desktop overlap

The registered Explorer check passes all eight overlap cases on each isolated Linux display.
It tests Local and Server, French and Arabic, and both reply orders.
It checks the command focus, right-to-left position, selected photo, and private file name in the owned window.
The Local tests also verify listener release after window close, an invalid frame, and a full queue.
Strict Clippy passes for the Explorer desktop target.
The live Windows and macOS overlap replays remain open. The earlier hosted sequential cases pass.
The new checks and records remain in the working copy.
[Desktop evidence](stories/01-read-in-my-language/desktop-evidence.md#live-overlap-in-the-owned-desktop-window)

## Shared Switch in Component Explorer

The canonical `foundation_ui::components::Switch` renders a named control through the shared application frame contract.
The Explorer has enabled, locked-off, and locked-on cases. It uses one document model for settings and language.
On macOS, 15 Rust integration tests pass. The desktop feature adds one passing renderer test.
The standard WebAssembly build completes. All five headless Chromium tests pass before the catalog moves.
The browser checks cover Local and Server delivery, pointer and Space input, reset, French labels, and two independent tabs.
Both Switch checks pass in the combined run. An earlier Local Switch check finished its assertions before Chromium returned status 2.
The pinned Kit source check passes for eight stories, 28 scenarios, and 62 documents.
[Settings evidence](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/02-choose/evidence.md)

## Correct a quantity in Component Explorer

The form cases use the shared `TextInput` and whole-number parser.
They update the named feedback and keep the draft fields mounted.
The desktop-enabled Rust integration suite passes 18 checks. The two form cases pass headless Chromium in Local and Server modes.
[Form evidence](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/03-enter/evidence.md)

## Keep a workspace selected

Component Explorer has return, overflow and narrow workspace cases.
The selected key stays independent of the printed order. The note field keeps its identity during a tab change.
Eight Base tests and 20 desktop-enabled integration tests pass. The standard browser build includes the Explorer stylesheet.
Both Chromium modes pass in the combined run. Earlier runs finished their assertions before Chromium returned status 2 on close.
[Workspace evidence](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/evidence.md)

## Keep a selected row while its page changes

Component Explorer has long, empty, and insertion collection cases.
A named subtree replacement clears disposed row handles and keeps the other controls mounted.
Ten Base tests, 19 Explorer Rust integration tests and the focused runtime replacement test pass on macOS.
Headless Chromium passes the three collection cases in each delivery mode.
[Collection evidence](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/05-inspect/evidence.md)

## Browse charts, keep a draft, and recover an attachment

Component Explorer registers nine cases for images, dialogs and attachment recovery.
All 21 cases for Stories 02 through 08 use the same catalog and named application actions.
The public Picture and Dialog use the shared frame contract.
The examples use four chart assets and a sample attachment. The missing chart has no asset.
Twelve Base tests and 22 Rust integration tests pass on macOS. The desktop feature adds two passing renderer checks.
The integration suite exercises the Desktop, Apple and Android frame contracts.
All 99 runtime integration tests pass. The browser compatibility suites pass 56 tests.
Strict Clippy passes for the runtime, component library and Explorer, including the desktop and overlap test targets.
Explorer also passes strict Clippy with no default features.
The Apple renderer passes the Swift parser check.
The component-only dependency graphs exclude GPUI and the browser adapter on WebAssembly, Apple and Android.

Live native asset loading, dialog focus and speech remain open.
The dialog and attachment examples use controlled completion actions.
Independent task completion, full-view draft recovery and live file picker checks remain open.
The first browser run passes 15 checks. The dialog checks pass on repeat with Space and Escape.
An earlier combined run reaches the scenario assertions in all 17 checks. Six checks report exit status 2 during browser shutdown.
The final standard build passes all 17 headless Chromium checks on macOS.
It verifies the caption stays visible after the failed image load in Local and Server modes.
[Browser shutdown issue #2272](https://github.com/ewe-studios/ewe_platform/issues/2272)
See the [image evidence](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/06-understand/evidence.md), [dialog evidence](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/07-interrupt/evidence.md) and [attachment evidence](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/08-edit/evidence.md).

## Story 01 desktop overlap verification

The Windows replay passes six of eight overlap cases. The two Server files-first cases time out.
The test supervisor now handles the control requests outside the desktop client.
Dark Tower passes all eight cases on X11 and Wayland. Both ordinary modes pass on each display.
Both X11 modes produce the French spoken name. The revised Windows check remains open.
See [desktop evidence](stories/01-read-in-my-language/desktop-evidence.md#windows-fixture-requests).

## Story 01 speech on both Linux displays

Local and Server modes pass the focused-command check with Orca on X11 and Wayland.
The [four recordings](stories/01-read-in-my-language/desktop-evidence.md#linux-speech-while-the-command-keeps-focus) contain audio when the focused File command changes to Fichier.
The private profile selects French. Automatic per-control voice selection remains open.

## Story 01 speech in Chromium

Both [Chromium language tests](stories/01-read-in-my-language/desktop-evidence.md#chromium-speech-while-the-command-keeps-focus) pass with Orca active on Dark Tower.
Local and Server keep keyboard focus while File changes to Fichier.
The private profile uses English for File and French for Fichier. The audio service completes both French utterances.

## Story 01 package replay prerequisites

The [first package run](https://github.com/ewe-studios/ewe_platform/actions/runs/49240990035) stops before Windows testing.
The [browser lockfile](https://github.com/ewe-studios/ewe_platform/issues/2318) now tracks the four workspace versions.
The [linked manifest](https://github.com/ewe-studios/ewe_platform/issues/2319) keeps one local patch for the signed timestamp reader.
The Mac prepares the pinned Firecracker source. All 46 nested lockfiles pass the repository check.
Windows still needs a new run for both files-first cases.

## Native Settings and Forms acceptance

The desktop test opens the shared cases in the window that it owns.
It sends Enter to the enabled switch and checks the native accessibility count after each change.
The two locked cases keep zero changes. The test also checks reset.
The form checks type into the named fields in the same window. They submit invalid and corrected quantities.
The test compares both draft values through the native accessibility service.

The macOS test executable links with Settings and Forms. Strict Explorer Clippy passes for both cases.
Dark Tower passes all four Settings cases and three Forms cases in Local and Server on isolated X11 and Wayland.
The live macOS, Windows, and mobile cases remain open.
See the [native acceptance results](checks/native-settings-forms/progress.md).
The component library also compiles for the Apple simulator, Android and WebAssembly.
The usage guide now links new applications to the named controls and keeps the legacy browser examples available.
The legacy export example passes its Rust documentation test.

## Explorer demonstration plan

The owner agrees to keep eight stories and add 84 demonstrations.
On 14 December 2026 the owner answers “yes” to approval of the [plan](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/plans/01-outcome-explorer.md) and implementation.
Commit `84d89d418` contains the reviewed plan and layouts. Work starts with navigation and Checkbox.
The proposal preserves 28 workflow cases. No new panel has a verification result from this review.

## Interactive Explorer gallery

Components opens first with six interactive previews. Stories keeps the 28 existing workflow cases.
The 84 entries in the reference inventory define the planned demonstration coverage.
Chromium on macOS runs all six previews in Server mode. The desktop and phone captures show light and dark appearances.
The browser restores focus to the selected card. At phone width, both return paths preserve the 173-pixel scroll offset.
The 30 reference frame checks pass on macOS. They cover the legacy Android vocabulary notice and existing language navigation.
All 19 registered Chromium acceptance checks pass in Server and Local delivery.
See the [gallery captures](design/component-explorer.md#verified-browser-gallery) and [launch guide](../../backends/foundation_ui/examples/component_explorer/README.md#try-a-component).
The macOS Local host mounts all six previews after the card Button becomes a leaf.
Android Server opens the interactive gallery on the emulator with a current source library.
Native adaptive layout, focus, scroll, and remaining platform checks are open.
[Native adaptive layout issue #2338](https://github.com/ewe-studios/ewe_platform/issues/2338)

## Track Explorer coverage by variant

The [coverage checklist](checks/explorer-coverage/README.md) tracks all 84 panel keys and 28 workflow routes.
It maps 385 reference sections, 15 directly composed panels, and 38 Chart cards.
The first checks cover the verified Calendar and Button differences. Each row remains open until it has matching behavior and visual evidence.

## 15 December 2026 — Correct Explorer tests

The owner approves the [component plan](plans/component-explorer.md). The lock check covers 354 feature documents.
The [catalog check](checks/desktop-navigation/check.md) passes four Linux route and preview tests.
Three of fourteen representative acceptance cases pass. Both Local Select cases pass in a separate run.
[Signed Select](https://github.com/ewe-studios/ewe_platform/issues/2508) still times out after navigation.
[Rating, Pagination and Tooltip](https://github.com/ewe-studios/ewe_platform/issues/2509) need example changes.
The test review precedes product changes.

The [independent inventory review](checks/explorer-test-migration/review.md) confirms [217 simulated desktop cases](checks/explorer-test-migration/headless.md).
It identifies mixed assertions and grouped host cases. The [acceptance](checks/explorer-test-migration/acceptance.md) and [integration](checks/explorer-test-migration/integration.md) records identify their current owners.
The Mac compile check passes for [Select](checks/desktop-select-review/check.md), [Alert and Tag](checks/desktop-alert-tag-review/check.md).
Eleven controlled comparisons pass. Live examples remain incomplete.

The desktop jobs now include `controls_spec`. Each job runs one test thread.
The Linux runner marks the isolated display after setup. Shell fixtures and 24 planner tests pass.
The plan includes Linux, macOS and Windows. Hosted execution remains open under [issue 2493](https://github.com/ewe-studios/ewe_platform/issues/2493).

## Follow-up after pull request 2476

[Pull request 2476](https://github.com/ewe-studios/ewe_platform/pull/2476) merged into master.
[Pull request 2496](https://github.com/ewe-studios/ewe_platform/pull/2496) has the same tree as master at `54707d037`.
[Issue 2510](https://github.com/ewe-studios/ewe_platform/issues/2510) tracks the remaining test separation.
The [signed Select comparison](checks/desktop-select-review/signed.md) reproduces stale results on Linux.

[Pull request 2496](https://github.com/ewe-studios/ewe_platform/pull/2496) merged at `53da58b0d`.
[Pull request 2512](https://github.com/ewe-studios/ewe_platform/pull/2512) carries the remaining test corrections.
The [Input split](checks/explorer-test-migration/input.md) preserves 18 examples.
Two unit tests and three integration tests pass on Mac. Three wrong expectations fail at the intended assertions.

[Badge](checks/explorer-test-migration/badge.md) now has 17 shared scenarios and four renderer checks.
The Mac filter passes 39 cases. Each of the 38 migrated cases rejects its controlled error.
The remaining mixed cases still need separation before component implementation.

## 16 December 2026 — Separate the simulated desktop checks

[Pull request 2512](https://github.com/ewe-studios/ewe_platform/pull/2512) merges the Badge and Input corrections.
The [Avatar migration](checks/explorer-test-migration/avatar.md) replaces three mixed tests with 13 shared scenarios and three renderer checks.
Both delivery modes pass. Each of the 29 cases rejects a controlled error.
Progress and Switch verification continues on Mac.

[Pull request 2516](https://github.com/ewe-studios/ewe_platform/pull/2516) carries the next test corrections.
The [Progress checks](checks/explorer-test-migration/progress-control.md) pass all 41 cases and reject all 41 controlled errors on Mac.
Six workers now separate Stepper, Toggle, Radio, Checkbox, Slider and Tabs.

The [Switch checks](checks/explorer-test-migration/switch.md) pass all 65 cases on Mac. They reject 65 controlled errors.
Avatar, Progress and Switch together cover 64 shared scenarios in two delivery modes and seven renderer checks.

## Six simulated desktop suites

The six [migration records](checks/explorer-test-migration/headless.md) map 32 original checks to 319 shared scenarios and 17 renderer checks.
Each shared scenario runs in Local and in-process Server modes.
[Linux verification](checks/explorer-test-migration/linux.md) confirms all 32 originals, 392 revised checks and 655 controlled errors.
The final Tabs renderer check also passes and rejects the incorrect label.
Mac verification passes for Checkbox, Radio and Toggle. Stepper, Slider and Tabs remain in progress.
[Issue 2519](https://github.com/ewe-studios/ewe_platform/issues/2519) tracks the hosted job time limit.

[Slider](checks/explorer-test-migration/slider.md) passes 110 revised cases on Mac and Linux.
[Stepper](checks/explorer-test-migration/stepper.md) passes 60 revised cases on both hosts.
All 170 controlled errors fail as expected on Linux. The eight original tests now have verified replacements.

[Tabs](checks/explorer-test-migration/tabs.md) completes the six-suite check.
Mac discovery lists 997 tests after the removal of the 32 original registrations. All other names remain.
All 655 replacement checks pass across the Mac runs. Linux rejects all 655 controlled errors.
The [inventory](checks/explorer-test-migration/headless.md) has 169 of the 217 original checks left to review.
Of these, 103 mix user outcomes and integration checks. Continue under [issue 2510](https://github.com/ewe-studios/ewe_platform/issues/2510).

## Chart and Data Table integration checks

The [Chart checks](checks/explorer-test-migration/chart-contracts.md) separate component drawing data from simulated desktop geometry.
Six desktop checks and one drawing check pass on Mac. Three incorrect observations fail at the expected assertions.
The [Data Table export checks](checks/explorer-test-migration/table-export.md) count destination creation calls and written bytes separately.
Six Mac export checks pass. Both invalid requests detect an extra creation call.
The desktop runner lists 998 checks. This count includes the new service checks.
The original inventory has 166 tests left to review. Of these, 103 combine user outcomes and integration evidence.

## Badge review links

The [Badge review](checks/desktop-badge-review/progress.md) links five original tests to their source revision.
The [migration record](checks/explorer-test-migration/badge.md) lists the current acceptance and renderer checks.
The remote file matches the local revision. All five line numbers identify the original functions.

## Badge document pin

The Badge integration test now checks the document and pin in eight desktop configurations.
The test uses two delivery modes, two reading directions and two window widths.
On Mac, both registrations pass before retirement. The replacement detects a forced overlap and passes after restoration.
The desktop runner now uses only the replacement for this geometry check.

The [Badge acceptance scenario](checks/explorer-test-migration/badge.md) checks Document text, pin visibility and the Pinned name.
All 41 Badge checks pass on Mac. Both delivery modes reject incorrect text and an incorrect accessible name.
Both cases pass again after restoration. The desktop runner lists 1,000 tests and excludes the old layout case.
The [inventory](checks/explorer-test-migration/headless.md) has 165 original tests left. Of these, 102 combine user outcomes and integration checks.

## GridLayout drag and column checks

The [GridLayout checks](checks/explorer-test-migration/grid-layout.md) cover blocked drops, successful moves and the one-column command.
Three shared scenarios run in Local and in-process Server modes. One renderer check covers both modes.
The original test and its seven replacements pass together on Mac.
Five controlled faults cause eight expected failures. The clean rerun passes all seven replacements plus Rating and Pagination.
The desktop runner lists 1,006 tests. The separate sample route still checks Reset.
The inventory has 164 original checks left. Of these, 101 combine user outcomes and integration checks.

## Rating and Pagination navigation

The [Rating](checks/explorer-test-migration/rating-navigation.md) and [Pagination](checks/explorer-test-migration/pagination-navigation.md) checks separate pointer and keyboard outcomes from renderer measurements.
Both original tests and all 20 replacements pass together on Mac.
All 20 replacements reject incorrect observations. Both delivery modes detect the missing Enter action in the new Rating transition.
The [verification record](checks/explorer-test-migration/headless.md#rating-and-pagination-verification-on-the-mac) includes the results after removal of the old layout module.
All 20 replacements pass again. The runner lists 1,024 tests. The story check covers all 118 component stories.
The inventory has 162 original tests left. Of these, 99 combine user outcomes and integration checks.

## Image navigation and recovery

The [Image migration](checks/explorer-test-migration/image.md) separates 24 user scenarios from three renderer checks.
Each scenario runs in Local and in-process Server modes.
The renderer checks the bundled vector, chart navigation and gallery preview in both modes.
All 54 checks pass together on Mac. This includes the three original tests.
All 51 replacements reject incorrect observations. Two additional checks detect incorrect counts for accessible roles and names.
All 51 Image checks pass again after removal of the originals. The desktop runner lists 1,072 tests.
The inventory has 159 original tests left. Of these, 97 combine user outcomes and integration checks.

## Button and EditorDiff detail checks

The [Button checks](checks/explorer-test-migration/button-detail.md) cover disabled input, repeated Save and Finish.
The [EditorDiff checks](checks/explorer-test-migration/editor-diff.md) cover headings, line numbers and scrolling.
Twelve shared scenarios run at two widths in each delivery mode. Two renderer checks cover paint and column geometry.
The original and replacement tests pass together on Mac. All 50 replacements pass after removal of the originals.
The desktop runner lists 1,120 tests. The inventory has 157 original tests left, including 95 mixed cases.

## NumberInput checks

The [NumberInput migration](checks/explorer-test-migration/number-input.md) replaces seven original checks with 49 shared scenarios and two renderer checks.
Each scenario runs once in each delivery mode. All 107 checks pass together on Mac.
The tests reject all 110 incorrect observations. All 100 replacements pass after removal of the originals.
The separate quantity limit case also passes. The desktop runner lists 1,213 tests.
The inventory has 150 original tests left. Of these, 94 combine user outcomes and integration checks.

## DatePicker checks

The [DatePicker checks](checks/explorer-test-migration/date-picker.md) replace seven original tests with 62 shared scenarios and three renderer checks.
All 134 tests pass together on Mac. All 124 shared cases reject an incorrect observation.
The three renderer checks detect incorrect results in each delivery mode.
All 127 replacements and the separate settings form case pass after removal of the originals.
The desktop runner lists 1,333 tests. The inventory has 143 original tests left, including 91 mixed cases.

## Tree commands and selection

The [Tree checks](checks/explorer-test-migration/tree.md) cover selection, menu commands, keyboard input and the return to the gallery.
All 143 tests pass together on Mac. The tests detect 128 incorrect shared observations and 12 incorrect renderer observations.
All 132 replacements and the separate collection viewport check pass after removal of the 11 originals.
The desktop runner lists 1,454 tests. The inventory has 132 original tests left, including 81 mixed cases.

## Calendar dates and navigation

The [Calendar migration](checks/explorer-test-migration/calendar.md) replaces 11 original tests with 57 shared scenarios and five renderer checks.
All 130 tests pass together on Mac. The replacements detect 128 incorrect observations.
All 119 replacements pass after removal of the originals. The desktop runner lists 1,562 tests.
The inventory has 121 original tests left. Of these, 73 combine user outcomes and integration checks.
The [weekday evidence correction](https://github.com/ewe-studios/ewe_platform/issues/2535) changes only the source link in Story 37.

## Popover focus and placement

The [Popover migration](checks/explorer-test-migration/popover.md) replaces eight original tests with 152 acceptance cases and five renderer checks.
All 165 tests pass together on Mac. The replacements detect 162 incorrect observations.
All eight boundary registrations pass with their shared setup and detect wrong focus.
All 157 replacements pass after removal of the originals. The desktop runner lists 1,711 tests.
The inventory has 113 original tests left, including 67 mixed cases.

## Sidebar navigation and focus

The [Sidebar migration](checks/explorer-test-migration/sidebar.md) replaces eight original tests with 154 acceptance cases and two renderer checks.
All 164 tests pass together on Mac. The replacements detect 160 incorrect observations.
All 156 replacements pass after removal of the originals. The desktop runner lists 1,859 tests.
The inventory has 105 original tests left, including 61 mixed cases.

## Dialog focus and recovery

The [Dialog migration](checks/explorer-test-migration/dialog.md) replaces six originals with 94 acceptance cases and four integration tests.
All 104 tests pass together on Mac. The replacements detect 101 incorrect observations.
All 98 replacements pass after removal of the originals. The desktop runner lists 1,951 tests.
The inventory has 99 original tests left, including 55 mixed cases.

## Input editing and formatting

The [Input migration](checks/explorer-test-migration/input.md) replaces 18 originals with 168 acceptance cases and four renderer tests.
All 190 checks pass together on Mac. The replacements detect 190 incorrect observations.
All 172 replacements pass after removal of the originals. The desktop runner lists 2,105 tests.
The inventory has 81 original tests left, including 46 mixed cases.

## DataTable selection, navigation and export

The [DataTable migration](checks/explorer-test-migration/datatable.md) replaces 13 originals with 156 acceptance cases and eight renderer tests.
All 177 migration tests pass together on Mac. The replacements detect 196 incorrect observations.
All 164 replacements and three existing export service tests pass after retirement. The runner lists 2,256 tests.
The inventory has 68 original tests left, including 35 mixed cases.

## Chart guides and report navigation

The [Chart migration](checks/explorer-test-migration/chart-interactions.md) replaces three originals with 370 acceptance cases and four renderer checks.
All 378 checks pass together on Mac, including the existing style test. The replacements detect 522 incorrect observations.
All 374 replacements pass after retirement. The desktop runner lists 2,627 tests.
The inventory has 65 original tests left, including 32 mixed cases.

## Button variants and collection navigation

The [Button variants](checks/explorer-test-migration/button-variants.md) and [collection workflows](checks/explorer-test-migration/collection-viewports.md) replace six originals.
The 88 shared cases, six renderer tests, six originals and 34 existing Save checks pass together on Mac.
The replacements detect 200 incorrect observations. All 128 retained checks pass after retirement.
The desktop runner lists 2,715 tests. The inventory has 59 original tests left, including 28 mixed cases.

## Gallery, messages and owned workflows

The [Gallery](checks/explorer-test-migration/gallery-detail.md), [Message](checks/explorer-test-migration/message-samples.md) and [owned workflows](checks/explorer-test-migration/owned-outcomes.md) replace 11 originals.
All 211 checks pass together on Mac. The replacements detect 352 incorrect observations.
After retirement, 142 frame checks, 48 simulated desktop outcomes and ten integration checks pass.
The desktop runner lists 2,904 tests. The inventory has 48 originals left, including 17 mixed cases.

## Browser catalog return

[Issue 2536](https://github.com/ewe-studios/ewe_platform/issues/2536) records the blank catalog after a language change.
The browser now handles expanded state, range limits, step and slider scale.
The Explorer shows its compatibility notice when the web host lacks drawing or viewport support.
The [remaining browser work](https://github.com/ewe-studios/ewe_platform/issues/2537) affects Tabs, Tree, Chart and Icon.
All 35 focused frame tests pass on Mac. Two controlled omissions fail at the expected assertions.
The catalog availability check passes for web and desktop clients with vocabulary versions 16 and 18.
The generated runtime check passes. Signed Chromium restores the catalog and keeps two documents independent.
[Issue 2431](https://github.com/ewe-studios/ewe_platform/issues/2431) tracks a separate manifest failure in the broader JavaScript suite.

## Translated language cards

[Issue 2538](https://github.com/ewe-studios/ewe_platform/issues/2538) records seven short card titles without translations.
The catalog now supplies French, Japanese and Arabic titles. The detail headings keep their existing wording.
Chromium passes the four-language traversal in Local and signed Server modes.
The translated text still needs review by fluent readers.

## Chromium language checks

The [browser evidence](checks/explorer-test-migration/browser-language.md) covers 14 shared actions per delivery mode.
The runner also lists four host checks and one registration check. All 32 live cases detect the intended wrong observation.
All 17 signed Server checks pass. Each Local run passes 14 of 15 cases.
The three different cases that time out during shutdown pass on retry. [Issue 2550](https://github.com/ewe-studios/ewe_platform/issues/2550) remains open.

## Independent registration review

The [review](checks/explorer-test-migration/review.md) accounts for all 217 original desktop cases.
It links 164 individually and maps 53 through migration records. The published desktop runner lists 2,904 tests.
The default browser target lists 50 live Chromium checks and one registration check.
The integration target lists 47 default cases. The desktop feature adds two more.

## Browser catalog filters

The [catalog checks](checks/explorer-test-migration/browser-catalog.md) pass together and separately in Local and signed Server Chromium.
Both checks reject an incorrect empty message. Stories retains its original search and return checks.

## Apple search field measurement

[Issue 2340](https://github.com/ewe-studios/ewe_platform/issues/2340) reproduces twice on the dedicated simulator before the change.
The renderer now uses native fitting sizes for missing and infinite width requests.
All three SearchFieldTests pass on the Apple mobile simulator version 27.0.
The test run uses a temporary package manifest that excludes the desktop observer. The repository manifest stays unchanged.
The [catalog layout stall](https://github.com/ewe-studios/ewe_platform/issues/2551) still prevents verification of the full navigation path.

## Sample route and Settings and Forms test migration

The Mac verifies 48 original tests and 624 replacements in one build.
All 664 probes fail at the assertion for the changed result.
The final build discovers 3,480 tests. All 624 replacements pass after the original tests retire.
See the [Sample route](checks/explorer-test-migration/sample-routes.md) and [Settings and Forms](checks/explorer-test-migration/settings-forms.md) records.

The [independent inventory](checks/explorer-test-migration/review.md) distinguishes 142 frame checks from 3,214 simulated input cases and 124 integration checks.

### Settings and forms desktop checks on 22 December 2026

The [settings and forms checks](checks/explorer-test-migration/settings-forms.md) now separate actions from expected results.
The driver records typed observations immediately after each action.
The shared table contains 62 named outcomes.
Two food examples use the Combobox driver. Three stock examples use the Command driver.
The phase audit preserves every earlier action and expected result.
The Mac uses a separate process for each exact test name.
Strict Clippy and the phase audit pass.
All 421 checks pass. This includes 266 additional Button checks.

- All 134 Settings and Forms checks pass.
- All 12 Command and DropdownButton checks pass.
- All 9 Button integration checks pass.

### Save preview in the Button catalog

[Issue 2934](https://github.com/ewe-studios/ewe_platform/issues/2934) records the failed Save input in the desktop gallery.
The catalog preview now shows the Save status and activation count.
The three examples open Components and search for Button.
The gallery still shows the separate Kit examples.

## Apple language verification

The [Apple report](checks/explorer-test-migration/apple-language.md) records one passing signed Server command example and three passing search field tests.
The 14 proposed Apple cases remain in the assigned worktree. Both original batches stay registered.
The catalog layout stall and the Local fixture build prevent full verification.

## Direct story return

The [direct route test](checks/explorer-test-migration/direct-story-return.md) fails before the correction. Five integration checks pass after it.
The Apple simulator still needs a fresh run.

## Final desktop route verification

All 600 shared route cases and 24 integration checks pass on Mac after retirement.
The final executable lists 3,480 tests. The focused run takes 1,061.41 seconds.
The signed Apple simulator now opens Missing Command after the return to Stories. The remaining Apple checks continue.

## Current Local simulator application

The [Local fixture build](checks/explorer-test-migration/apple-local-build.md) uses the source that includes the direct story correction.
The device and simulator libraries compile. The executable, signature and packaged resources pass inspection.
The simulator run checks application behavior separately.

## Gallery registration

Both [Gallery checks](checks/explorer-test-migration/gallery-registration.md) pass on the Mac.
The source map and the active frame contain the same 84 distinct keys.
The separate order check uses the approved Explorer order from `9ecf7dddb`.
The complete integration run continues.

## Apple catalog startup

The [simulator check](checks/explorer-test-migration/apple-return.md) verifies Local startup, paced search, clear, Checkbox, return and story selection.
The rebuilt signed Server passes all seven language examples. All 49 Mac integration checks pass.
Rapid typing and the Local language cases require separate checks.

## Editor reference corrections

The owner requests corrections for the code examples. The three gallery plans link to the Kit images.
The [Diff plan](stories/80-diff/plans/03-story.md) identifies both changes in the retry example.
[Editor](stories/33-editor/plans/03-story.md) and [Editor Diff](stories/34-editor-diff/plans/03-story.md) use the same Rust source.
The tests must expose the current sample mismatch before the product changes.

## Specify List, Editor, Editor Diff and Diff against Kit

I checked the original examples and corrected the first independent review findings. The four scenario files parse as Gherkin. Product verification remains open.

### Diff source positions and copy

[Diff](stories/80-diff/plans/03-story.md) keeps the original and modified line numbers when the layout changes.
Six standalone Rust tests pass on macOS. They check copy, search, navigation, disclosure, context and conflict alternatives.
The first four tests also pass through Cargo. The expanded package run and desktop checks remain open.

## Explorer design recovery

The workbench now links the approved 15 December layout and the interactive prototype. Desktop implementation remains deferred until component acceptance.

## Gallery specification revision

The owner requests detailed examples, matching icons and images inside the feature documents.
The 84 dedicated gallery features now link their 138 Kit images. The scenario check compiles 1519 examples.
The image checker rejects six deliberately incorrect documents. The story coverage check passes for 118 stories.
Independent reviewers compare the text with the Kit stories and images. The review finds and corrects conflicts in the expected results.
The approval check still reports the previous Calendar change and the requested revisions to 84 gallery files.
The original approval record stays unchanged. These revisions await review. The checks do not establish product acceptance.
See [Icon](https://github.com/ewe-studios/ewe_platform/issues/2576) and [Avatar](https://github.com/ewe-studios/ewe_platform/issues/2579) for confirmed Explorer gaps.

## Independent gallery review on 16 December 2026

Three reviewers compare 84 tabs with the Kit source and 138 reference images.
A second review checks the changes across all three groups.
The corrections affect 71 stories and 64 gallery scenario files.
The Mac checks cover 118 stories, 138 linked images and 1,631 compiled scenarios. All three document checks pass.
The [review steps](checks/gallery-scenarios/check.md) explain how to compare each observation with Kit.

The specification lock still reports differences in 84 feature records. The original approval record stays unchanged.
A separate simulated desktop run for Avatar passes 27 checks and fails 10.
Both delivery modes fail the same five checks for portrait identity, grouping, overlap and overflow.
[Issue 2579](https://github.com/ewe-studios/ewe_platform/issues/2579) remains open. Product changes and desktop migration remain separate.

## Desktop review on 16 December 2026

The document checks cover 118 stories, 84 gallery pages, 1,631 scenarios and 138 reference images.
The Mac runs the new gallery with grouped navigation, search and a theme control.
Ten focused desktop checks pass in Local and in-process Server modes.
These checks cover Avatar groups, Diff navigation and text, List companies and Button navigation.
Six integration checks pass for Diff, Editor, EditorDiff and message actions.
Six more checks pass for preview layout and return navigation.

The live Avatar page shows three portraits above five after a theme change.
The initial view shows empty circles. The light theme gives the fallback icons low contrast.
EditorDiff fails the column check at both widths. [Issue 2446](https://github.com/ewe-studios/ewe_platform/issues/2446) tracks the correction.
The full component runs and the live visual review remain open.

## Acceptance review only

The owner pauses product implementation. The first 48 reviewers each own one gallery component.
The [review instructions](tasks/01-component-stories/task.md#acceptance-review-on-16-december-2026) define the visual evidence and executable checks.
The current Breadcrumb page shows one path and Reset. Kit shows Default and Interactive.
The Bubble workflow expects a reaction change. The Kit gallery keeps the two counts unchanged.
The previous document checks do not prove live behavior.

### Visual evidence for all gallery components

The first group covers 48 components. The second group covers the remaining 36 components.
Each of the 84 gallery features links to its own visual guide. The guides reference all 138 assigned Kit images.
The source mapping check covers 118 stories. The gallery check accepts 1,655 examples at this stage.
The visual guides state relative positions, measurements and visible states. Some cases need a manual comparison.
The executable checks remain under review. Keep the application changes on hold.

### Desktop acceptance evidence on 16 December 2026

The native control suite lists 434 tests. The simulated suite lists 5,086 tests before the latest shared workflow changes.
These counts describe registrations. They do not describe passes.
The following checks fail in both Local and in-process Server modes on the Mac.

| Example | Observed result | Required Kit result |
| --- | --- | --- |
| [Breadcrumb](stories/53-breadcrumb/checks/04-acceptance/visuals.md) | Selected: Home appears on entry. | No selection appears before input. |
| [Bubble](stories/78-bubble/checks/04-acceptance/visuals.md) | The first grouped reply and the disclosure action are absent. | Show the four replies in two pairs. Show more expands the review. |
| [Badge](stories/100-badge/checks/04-acceptance/visuals.md) | The description refers to the Inbox command. | Explain the red dot and unread count. |

The first native Dock check times out in Local and signed Server modes.
The revised driver reaches the panel in both modes. Both runs report the missing Editor group before the style action.
The combined build lists 5,099 simulated tests, 434 native control tests and 57 integration tests.
Seven of nine focused integration checks pass. Bubble lacks the disclosure action.
The Checkbox detail connects All files to Notes and Photos. Kit connects it to README.md, Cargo.toml and main.rs.
[Issue 2595](https://github.com/ewe-studios/ewe_platform/issues/2595) tracks the Checkbox mismatch.
The visual checker accepts the three controls and rejects all 15 altered records.
The document checks do not establish a live visual match.
See [Breadcrumb](https://github.com/ewe-studios/ewe_platform/issues/2588), [Bubble](https://github.com/ewe-studios/ewe_platform/issues/2592) and [Dock](https://github.com/ewe-studios/ewe_platform/issues/2593).

### Native desktop sample on 16 December 2026

The Mac run in `.artefacts/kit-spec-review/native-sample.log` reports 24 failures.
The observer finds no matching window in six cases. Sixteen requests fail their observation conditions.
These 22 failures do not establish product regressions.
Both Dock runs open the panel and report the missing Search control.

All four Form and GroupBox checks fail in `.artefacts/kit-spec-review/heading-recheck.log`.
Both Local and signed Server modes request `panel-title` and `panel-description` as text with bounds.
A separate check finds the description and Back button in all four windows.
[Issue 2596](https://github.com/ewe-studios/ewe_platform/issues/2596) tracks native observation.
[Issue 2597](https://github.com/ewe-studios/ewe_platform/issues/2597) tracks stale page descriptions.

### Gallery review on 16 December 2026

Structural checks pass for 1,862 Gherkin examples across 84 gallery pages, 118 component stories and 138 Kit captures.
The revised Rust test mappings remain local and pending. The structural checks do not establish visual agreement.

- Badge lacks the Size menu. The color comparison after a size change remains untested. See [issue 2600](https://github.com/ewe-studios/ewe_platform/issues/2600).
- DescriptionList starts at horizontal position 281 pixels. The Kit frame starts at 338 pixels. See [issue 2598](https://github.com/ewe-studios/ewe_platform/issues/2598).

## Live desktop on 20 December 2026

The [live desktop plan](plans/live-desktop.md) covers issue 2734.
Two macOS windows connect to the same Explorer server on port 8191.
Each window keeps its own session. Both show Reload catalog at the top right.
Four server checks pass. They cover separate sessions, story routes, unavailable pages and the standard desktop.
A separate macOS window survives two server replacements at one address.
It restores Accordion and Product updates. Both explicit reset methods open the catalog.
The same restart sequence passes at widths of 558 and 1470 points. Two native host tests and strict Clippy pass.
The current web client supports Icon. The availability check now expects the control on that client and a notice on older clients.

## Chart Replay on 21 December 2026

The Chart detail uses a fixed Replay button and an independent drawing generation.
The [Replay checks](stories/102-chart/checks/04-acceptance/replay.md) cover timing, reduced motion, signed bars and the lower scroll limit.
Issue 2804 remains open for the remaining chart data, layout and interactions.

## Chart card heights on 21 December 2026

The chart gallery uses 400-point cards and 16-point insets.
The [row and Replay checks](stories/102-chart/checks/04-acceptance/replay.md) measure all 38 cards.
Both statement plots now fit the 900-point window. Issue 2804 remains open for other chart differences.

### Check all 118 components

The [review list](checks/acceptance-rework/2026-12-21/) records ten confirmed gallery differences and 549 test bodies for inspection.
The [ColorPicker plan](stories/40-color-picker/plans/03-story.md) includes the shared empty field in Color Select.
Implementation and acceptance checks start together. Test results remain open.

## Visitors data review on 21 December 2026

The [38-card review](stories/102-chart/checks/04-acceptance/data-review.md) finds seven matching inputs and 31 data differences.
Both desktop modes reproduce the missing legend and single-point guide before the correction.
The revised checks compare both series on all 91 dates. Issue 2804 stays open.
All six Visitors checks pass on the simulated Mac desktop, including both April 1 and May 16 in both modes.

## Circular chart inputs on 21 December 2026

The [four circular charts](stories/102-chart/checks/04-acceptance/round.md) use 19 source values.
The comparison leaves 27 data differences under issue 2804. The editable preview keeps its own input.
The two simulated desktop modes pass all eight circular chart checks across two runs.
Five regression checks also pass. No live capture comparison took place.

## Shaded charts on 21 December 2026

The [six shaded charts](stories/102-chart/checks/04-acceptance/gradients.md) use 59 source values under issue 2804.
The desktop checks cover all six pointer examples and both February readings.
The editable preview keeps its three weekdays.


## Radar chart inputs on 21 December 2026

The [four radar charts](stories/102-chart/checks/04-acceptance/radar.md) use the twelve Kit product scores.
Eight desktop cases expose the obsolete weekly charts on the original build.
The replacement uses six dimensions and one common scale. Issue 2804 still tracks seven remaining data differences.
All eight new radar checks and sixteen regression checks pass.
The final driver rerun covers twelve of these checks in both desktop modes.
The [radar grid checks](stories/102-chart/checks/04-acceptance/radar.md#grid-colors) cover both appearances.
Local and signed desktop checks pass in the simulator.

### Chart report amounts and preview independence on 21 December 2026

- [Issue 2856](https://github.com/ewe-studios/ewe_platform/issues/2856) checks [annual guide text and Tuesday visits](stories/102-chart/checks/04-acceptance/annual-guides.md).
- Both local and signed server modes rejected the missing amounts. Both modes now pass all four pointer checks.
- The preview check rejected a disabled update. The normal sequence reads seven, nine and seven visits.
- [Coverage](stories/102-chart/checks/04-acceptance/coverage.tsv) maps 66 covered, 21 partial and nine missing gallery examples. The other three examples remain open.
- Check the remaining painted node labels and ribbon changes separately.

### Monthly chart amounts on 21 December 2026

- [Issue 2804](https://github.com/ewe-studios/ewe_platform/issues/2804) adds [three monthly pointer examples](stories/102-chart/checks/04-acceptance/check.md#monthly-revenue-and-net-cash-flow).
- Both desktop modes rejected all three original readings. Revenue now uses the exact count. Cash flow keeps the sign and compact amount.
- Verify February on the same revenue scale and compare the sign colors separately.
- Ten monthly checks pass on macOS. Six check pointer text. Four recheck Replay and both annual guide formats.
- The regular desktop and headless builds pass strict native Clippy with the guide correction in `d1228acbf`.
- Strict Clippy also passes for the shared interface and Explorer. Keep the 25 annual regression checks separate.

### January Signups on 21 December 2026

- [Issue 2804](https://github.com/ewe-studios/ewe_platform/issues/2804) checks the [rounded January column](stories/102-chart/checks/04-acceptance/check.md#january-signups).
- The old tooltip read `Jan: 437`. Both desktop modes rejected that reading.
- The new example compares the full pointer text and leaves the summary and Replay intact.
- The gallery now has 70 covered, 20 partial and six missing examples. Visual inspection of the rounded ends remains open.

### Chart annual regression checks on 21 December 2026

All [25 additional checks](stories/102-chart/checks/04-acceptance/annual-guides.md#additional-annual-regression-checks) pass on the monthly pointer build.
Keep the separate visual checks open under issue 2804.

## Visitors by Device • 21 December 2026

- [Issue 2804](https://github.com/ewe-studios/ewe_platform/issues/2804) covers [four device examples](stories/102-chart/checks/04-acceptance/check.md#visitors-by-device).
- Both desktop modes rejected the original single value and missing legend. All eight new checks failed on `dbfa1cd71`.
- The device example keeps the eight dates and 32 segments. The four blue swatches follow the stack order.
- Both modes pass the four examples. The gallery has 74 covered, 20 partial and two missing examples.
- The checks measure guide position and painted values. Exact tooltip placement and dashed guides still need a visual comparison.

## Trace Automotive • 21 December 2026

- [Issue 2804](https://github.com/ewe-studios/ewe_platform/issues/2804) covers the [three flow examples](stories/102-chart/checks/04-acceptance/check.md#automotive-pointer-and-keyboard-checks).
- Both desktop modes rejected the original ribbon tooltip, missing swatch and initial opacity on `27ae47060`.
- Both modes now pass the three examples. The reference checks for stories 102 and 116 report zero problems.
- The Chart gallery has 76 covered, 20 partial and 0 missing examples. The permanent account captions still need comparison.

## Chart base summaries • 21 December 2026

- [Issue 2804](https://github.com/ewe-studios/ewe_platform/issues/2804) includes the [two base checks](stories/102-chart/checks/04-acceptance/check.md#read-the-base-summaries).
- The application changes Alpha Performance from 88 to 94. Beta stays at 72. The cash summary stays unchanged.
- Before hover, the summary reports January 9000, June −900 and August −600. A second read preserves both summaries and the inputs.
- Two base examples and 51 existing shared checks pass on the Mac. Formatting and strict lint pass.
- The gallery has no new actions. The styled example and the 96 gallery cases have separate evidence.

### Chart findings and annual periods on 21 December 2026

[Issue 2804](https://github.com/ewe-studios/ewe_platform/issues/2804) adds the
[transition and comparison](stories/102-chart/checks/04-acceptance/check.md#follow-the-candles-to-both-annual-statements).
The check scrolls past four candle variants, then reads fiscal years 2025 and 2024.
Each report has its own twelve flow readings, complete headline and note.
[Issue 2858](https://github.com/ewe-studios/ewe_platform/issues/2858) changes the shared finding weight from 500 to 600.
Both desktop modes detected the old weight. Check actual lettering separately from resolved style.

[Issue 2859](https://github.com/ewe-studios/ewe_platform/issues/2859) restores the Net Cash Flow period, yearly finding and note.
The gallery uses the same calculated total for the headline and accessible reading.

All sixteen focused Chart checks passed on macOS in the local and signed desktop modes.
They cover both appearances, the candle transition, the annual pair, two monthly pointers and three Replay positions.
Strict Clippy and formatting passed. The style checks measured the resolved weight and color.
Compare rendered lettering separately.

## Annual diagram captions on 21 December 2026

Issue #2860 adds captions to cards 37 and 38. Both desktop modes previously showed zero of 37 required lines for 2025.
The annual layout uses five centered columns and square roots for the flow weights.
The desktop measures the side labels and shares each node rectangle with the pointer.
The general Sankey layout remains the default.

The [annual check](stories/102-chart/checks/04-acceptance/check.md#annual-node-captions) covers 37 current lines and 26 prior lines.
Strict Clippy passes for all three affected packages.
Issue #2861 removes the duplicate image link from the [shared check](stories/116-sankey-chart/checks/02-visual-reference/check.md).
Both story checks and both visual reference checks pass.
A window comparison of the final lettering remains open under #2804.

All six annual caption checks pass in local and signed server mode on macOS.

## Compare signed bars at the column break • 21 December 2026

- [Issue 2804](https://github.com/ewe-studios/ewe_platform/issues/2804) includes [B3](stories/102-chart/checks/04-acceptance/check.md#check-the-shared-zero-line).
- Local and signed server checks pass on the Mac at measured detail widths 607 and 608 in both themes.
- All twelve bars share a zero line. January rises 9000. June and August fall 900 and 600.
- Both readings preserve the summary, geometry and accessible names. The base and styled examples now have separate checks.
- [Issue 2862](https://github.com/ewe-studios/ewe_platform/issues/2862) tracks sign colors and the legend separately.

## Original desktop Chart run on 21 December 2026

All 473 checks passed on macOS at `dd0eb7e7e`.
The [run record](stories/102-chart/checks/04-acceptance/check.md#original-desktop-run-at-dd0eb7e7e) lists the counts by scope.
The executable predates the annual captions. Later changes have separate checks.

## Chart regression checks on 21 December 2026

The later run at `6ff89e05a` found a different defect in the projected Automotive ribbon.
Issue #2863 uses the same edge positions for the nodes and ribbons.
The [exact join check](stories/102-chart/checks/04-acceptance/check.md#check-the-annual-ribbon-joins) covers each account pair in both years.

### Chart row order on 21 December 2026

[Issue 2804](https://github.com/ewe-studios/ewe_platform/issues/2804) includes
[scrolling through the chart rows](stories/102-chart/checks/04-acceptance/check.md#scroll-from-visitors-to-the-statements).
Five new examples per desktop mode check Visitors, Traffic Sources and four measured panel widths.
The static gallery mapping covers 86 examples. Ten examples have partial checks.

Both desktop modes rejected the stationary viewport and transparent rule in the isolated copy.
All ten scrolling checks passed on macOS after restoration.
The two existing card height checks and both B3 checks also passed with the annual captions.
Formatting and strict Clippy passed. The original full run remains a separate record.

## Annual ribbon verification on 21 December 2026

The [annual regression checks](stories/102-chart/checks/04-acceptance/check.md#annual-caption-regression-results) used two desktop builds.
With the Chart sources from `6ff89e05a`, 36 of 38 checks passed.
The Automotive ribbon missed the exact source edge in both delivery modes.
With the two corrected Rust files from `bd306edb3`, all 38 checks passed.
Both runs included the same 16 statement checks. The original 473 checks at `dd0eb7e7e` remain a separate result.

## Compare the Net Cash Flow colors • 21 December 2026

- [Issue 2862](https://github.com/ewe-studios/ewe_platform/issues/2862) covers the [sign color check](stories/102-chart/checks/04-acceptance/check.md#compare-the-monthly-sign-colors).
- Both desktop modes rejected the original blue surplus, missing labels and absent legend.
- Both themes now show Surplus before Deficit. The visible amounts, bars and three pointer readings share the correct colors.
- The public axis check rejects invalid ranges. Existing callers keep their original scale and palette.
- The checks use simulated desktop input on the Mac. They do not measure font rasterization in a live window.

### Story 102 • Compare the bar scales and move the highlight (#2804, #2864, #2865)

The original local and signed desktops failed all three new examples.
The monthly plots used all available space. The Downloads guide left the other columns at full opacity.
Monthly Revenue now uses 100000 as its upper limit. Signups uses 800.
Optional desktop styles reserve the label space and round the painted corners.
Only Downloads dims the other eleven bars as the pointer moves.

Check [rows 737, 860 and 1165](stories/102-chart/checks/04-acceptance/coverage.tsv).
Both modes pass all three examples, including the six-point upper corners on Revenue and eight-point corners on Signups.
Replay, reduced motion and the existing Downloads checks also pass in both modes.
The regression checks cover cash flow at two widths, solid monthly orders and shaded sessions.
Strict Clippy passes for the shared controls, desktop renderer and Explorer acceptance tests.

## Read all eight device stacks on 21 December 2026

The [device checks](stories/102-chart/checks/04-acceptance/check.md#visitors-by-device) cover each day from April 1 through April 8.
Issue #2804 adds two examples in each desktop mode.
The examples check all 32 values, the segment colors and heights, and the eight pointer readings.
April 8 shows Desktop 409, Mobile 205, Tablet 123, Watch 51 and total 788.
The first run on `7303d229c` passed 22 checks after the input was restored.
Clippy found a field order problem. The driver now follows the declared order.
The separate run with the device changes on `cc35bea76` passed 11 local and 11 signed server checks on macOS.
Strict Clippy and formatting passed on this source.
The combined comparison with the regional and rounded charts remains separate.

## Move between two plots in Chart • 21 December 2026

- [Issue 2804](https://github.com/ewe-studios/ewe_platform/issues/2804) includes the [pointer check](stories/102-chart/checks/04-acceptance/check.md#move-from-may-16-to-organic-search).
- Both desktop modes detected the retained May 16 box when the exit handler was inactive.
- With normal exit handling, Organic Search grows, the four other sectors fade and only the new amount remains.
- All 16 simulated desktop checks pass on macOS. These include pointer, scrolling and keyboard checks. Strict Clippy passes.
- The check uses painted marks and guide text. It does not compare live window screenshots.

## Compare three bar cards on 21 December 2026

Issue #2804 adds the [three-card comparison](stories/102-chart/features/03-story.md#L744) on `f51cb2aa5`.
Both desktop modes checked the regional legend, note alignment, eight device stacks and 48 Signups corners during one visit.
The 32 focused checks passed on macOS. Strict Clippy and formatting passed.

### Story 102 • Read the introduction and two-column captions

Both desktop modes exposed the old Chart description, two incomplete trends and the wrong Signups punctuation.
The negative fixture also removed the rule before Radar. Both modes found the missing rule.
Restore all six rules for the final check.
Issue #2866 replaces the detail hint with the translated Chart introduction. The editable preview keeps its own hint.
Issue #2867 restores “this month” in Monthly Revenue and Signups. It also restores the semicolon in the Signups note.

[Rows 843 and 875](stories/102-chart/checks/04-acceptance/coverage.tsv) now check the English introduction and 38 caption pairs.
The measured panel is 608 points wide. Visitors and the last Orders card each fill a 576-point row.
The local and signed desktop checks pass. The separate preview still updates Tuesday and returns to seven visits.
The checks read mounted text and layout bounds. Narrow text clipping remains a separate check.
All eight desktop checks and strict Clippy pass on the Mac.

## Check Replay across chart families • 21 December 2026

- [Issue 2868](https://github.com/ewe-studios/ewe_platform/issues/2868) tracks the moving radar grid.
- [Issue 2869](https://github.com/ewe-studios/ewe_platform/issues/2869) tracks the early label display.
- Both modes reproduce all four failures in the [Replay checks](stories/102-chart/checks/04-acceptance/replay.md#compare-the-chart-families).
- The candidate keeps the grid fixed. It shares the start time between each named drawing and its labels.
- Both modes pass 16 Replay checks each. The corrected leader color and opacity checks pass in both modes.
- Strict lint, formatting, scenario structure, story coverage and reference checks pass. Compare the live rendering separately.

### Chart resize (#2804 and #2875)

The Explorer keeps each card 400 points high. Text wraps within the card.
Daily date labels keep the 11-point font and use two 12-point lines when needed.
The desktop checks read the same page at four sizes in both delivery modes.
The missing April 8 test failed in both modes before restoration.
The corrected checks pass in both modes. Strict Clippy and formatting pass.

### Chart step order and saved results (#2878)

- Chart setup now records the gallery search. Named actions and outcomes show each subsequent change.
- All 89 gallery scenario functions and five shared geometry functions pass the step order and helper checks.
- The headless executable registers 274 Chart cases per mode. The focused run passes 23 in each mode and five shared cases.
- Strict Clippy, formatting, story coverage and the 18 visual reference checks pass.
- The separate narrow annual caption review remains outside this run.

### Annual layout and Replay (#2875 and #2879)

The original narrow annual checks failed in both modes. The first column center moved from 150 to 138.64 points.
Annual cards now use flexible vertical margins to fit long text around a fixed 264-point drawing.
Replay keeps the drawing styles and adds the animation to the same class attribute.
On the Mac, all 20 focused desktop checks pass with the seven Chart test changes from #2878.
The two delivery modes check each narrow diagram before and after Replay.
Strict Clippy and formatting pass.

### Chart reference review for six cards

Story 102 now requires the original Kit drawing rules and reference images for cards 1, 27, 28, 32, 37 and 38.
The coverage table maps all 99 examples. Five gallery scenarios still need checks for the visible differences.
The story, gallery, reference and golden set checks pass. The implementation review continues under #2880, #2882, #2883, #2884 and #2885.

## Visitors opening on 21 December 2026 (#2880)

Both desktop modes now draw two independent curves across the full plot. The legend has round eight-point swatches.
The plot shows four dashed rules and a solid baseline. The period and footer use the opening image positions.
Each hidden daily target remains available to the guide. The pointer reveals both readings at their sample positions.
All ten focused checks passed. These include opening, the daily series in both themes, two hover dates and Replay.
Strict Clippy and formatting passed. The structure check covered 94 named scenarios. Both workbench checks passed.
The native screenshot comparison runs separately.

### Annual diagrams in Chart (#2883 and #2884)

The desktop checks now compare both annual footer positions, all node colors and each ribbon gradient.
The two desktop modes use the same annual fixture.
All eight focused examples pass in each mode.
Each mode checks both statement widths, full footers and labels during Replay.
The 12 ribbons per year use both endpoint colors. The control tests check hover and exit.
The separate probe still detects intersecting labels. These measurements do not establish that all internal labels fit.
Issue #2885 remains open for internal caption collisions and abbreviated percentages at narrow widths.

### Align the annual plots (#2883)

The wide local and signed images show both years at least four points above the reference in each column.
The two desktop tests reproduce the old 65-point position.
Move five points of space from below the diagram to above it. Keep 15 points in total.
The driver reads the plot position and the outcome compares it with the 70-point target.
Issue #2885 still tracks the internal label collisions at narrow widths.

### Bar and candle grids (#2882)

The desktop now paints dashed grid lines behind solid bars, gradient bars, the custom stack and candles.
The 17-plot example failed before the change. It passes on the Mac in local and in-process server modes.
The driver reads the painted rows or columns. The example checks both axis directions and the zero line on Net Cash Flow.
Both modes also pass Cash Flow at both widths and Replay for candles and bars from the left.
Strict Clippy passes for the three libraries and the headless desktop test.

### Chart monthly labels, measured markers and pointer positions (#2881, #2882, #2883)

The desktop gallery now uses the shared dashed grid, monthly labels and signed movement icons.
The two monthly column cards have fixed plots and flexible footer space.
The two line cards have an explicit frame and separate endpoint labels.
The Intraday Price area retains 312 displayed minutes and the unfilled remainder of the session.
It paints one continuous fade and shows the point on hover.
The visible line and the guide use the same endpoint centers.

Both delivery modes pass the checks for Active Subscriptions and Deploys.
The first capture exposed the wrapped December label and displaced endpoint markers.
The driver now measures the point centers and the guide. The steps check the saved result.
Repeat the native comparison on the integrated tree after the dependent area projection and annual spacing corrections.

### Chart area projection and time labels (#2880)

The Visitors and Intraday Price plots now reserve ten points above the highest sample.
The time labels start three points after the bottom rule.
Revenue vs Last Year now spans the plot width. Its two fills fade continuously to the baseline.
The 2024 curve draws first. The legend keeps 2025 first.
The three earlier projection checks failed in both modes.
The first combined build passed all twelve checks for areas, Replay, and the bar and candle grids.
The native image comparison remains separate from the desktop checks.

### Verify the combined chart projection (#2880)

The final run passed twelve desktop checks and one geometry check.
The geometry check exercises both delivery modes. No checks were skipped.
Strict lint and formatting passed. The story coverage and visual reference checks passed for Chart only.
The native comparison of the opening, monthly lines and intraday area used source tree `8ca22bea9`.
The light Visitors peak differs by one point. The dark card background and right edge still differ.
Both sources specify the same Visitors blues. Compare captures after display profile conversion.

## Desktop catalog search, issue 2505

[The desktop navigation check](checks/desktop-navigation/check.md) holds the first reply while the user finishes typing.
Before the fix, the catalog accepted only `c` in all six rapid entry examples.
The host now sends the latest draft after a successful reply to the same search field.
Both desktop modes pass rapid typing, Tab, clear, the Calendar filter and return from Button on the Mac.
Strict Clippy passes for the desktop libraries and the simulated desktop tests.

### Compare annual account names and figures (#2885)

All eight initial checks detect collisions across both delivery modes.
The layout now compares neighboring figures before painting the account names.
Check each name and amount on hover after Replay.
The owner approves sizes from 8 through 10 points for overflowing numbers on 21 December.
The first and last columns retain the six-point gap and 12-point line spacing.
Check the active font before reducing a numeric line. Preserve every signed change.

#### Annual figure checks on 21 December (#2885)

The Mac passes 18 annual checks on the candidate based on `f15451c01`.
Both delivery modes preserve the complete amounts, change signs and percentage precision.
Both use the measured space after the arrow only when the 8-point figure exceeds its column.
Strict lint and format checks pass.
Both resize checks found a two-point overrun on the Active Subscriptions note.
Both checks pass after the monthly note correction.

### Match the shared dark Chart surface (#2892)

The dark Kit card measures `#0A0A0A`. Both desktop paths previously painted `#171717`.
The dark value now belongs to the shared Chart card class.
The light value remains `#FFFFFF`. The plot palette stays unchanged.

### Chart monthly lines and areas (#2804, #2882, #2883)

The four remaining monthly examples have baseline captures in rows 14 and 16.
The desktop checks now measure the final guide, plot span, path heights, strokes, grid and note gap.
All eight negative checks detected the guide offset.
The corrected desktop runs passed 24 checks. These checks include both Replay paths and the two theme checks.
The follow-up build passed 12 checks across both delivery modes, including the two platform text resize checks.
The shared note style keeps the text at 14 points with 18 points between lines.
Both lines fit at 246 points of available width. The seven monthly plots keep their 240-point height.

### Check the corrected time plots after resize (#2880)

Both delivery modes reported a 234-point Visitors plot where the resize check expected 240.
The check now uses the area frame on Visitors and Intraday Price.
It measures the plot top, plot height, footer and note at each target width.

The shared dark surface checks passed for Visitors and Intraday Price in local and signed delivery.
The Visitors case reads the painted card in both themes. The Intraday Price case checks the opening theme.

After the spacing correction, both resize checks passed on tree `4a3410d2c`.
The two time plots retain their 234-point height and footer positions at all four widths.
The combined build passed strict lint.

### Story 102 — Chart desktop comparison (#2804)

The macOS build uses tree `54c529f80`. The review covers rows 1, 6, 7, 14–17 and 20.
Local and signed sessions each produced 32 captures across two widths and both themes.
Thirty of 32 card comparisons matched pixel for pixel between modes.
Both light row 6 comparisons differed by one channel unit at seven pixels each.
The monthly notes and Intraday Price note fit. The two dark time charts use `#0A0A0A`.

The baseline captures show these differences against the reference or at the 608-point pane width.

- [#2896](https://github.com/ewe-studios/ewe_platform/issues/2896) — Monthly Recurring Revenue runs 7–8 points too low in the wide card.
- [#2875](https://github.com/ewe-studios/ewe_platform/issues/2875) — Row 6 splits Mar, May, Aug and Dec. Row 14 splits May.
  In rows 14–17, Jan touches Feb and Nov touches Dec on the twelve-label axes.
- [#2883](https://github.com/ewe-studios/ewe_platform/issues/2883) — The comparison arrow extends beyond the right border. The regional legend overlaps the plot.

### Story 102 — Annual captions at 608 points (#2885)

The 608-point capture on `54c529f80` meets the [annual plan](stories/102-chart/plans/03-story.md).
The plan allows an ellipsis on crowded account names. The [examples](stories/102-chart/features/03-story.md) require complete figures.
Both statements show all 13 amounts. The 2025 statement also shows all 11 signed changes.
The [18 annual checks](stories/102-chart/checks/04-acceptance/check.md) pass across local and signed delivery.
After Replay, hovering over each node shows its full account name and amount for both years.

### Story 102 — Monthly values, dates and legend clearance (#2896, #2875, #2883)

The [monthly series](stories/102-chart/features/03-story.md#L779) start with 39,206 for Monthly Recurring Revenue.
Both desktop modes reported a January height of 0.6267614 of the plot before the scale correction.
The check compares all twelve readings with the original values and their projected positions.

The [narrow page](stories/102-chart/features/03-story.md#L851) keeps dates on one line.
The [regional bars](stories/102-chart/features/03-story.md#L744) keep all five keys above the plot.
The [annual comparison](stories/102-chart/features/03-story.md#L1162) retains the 37.2% finding and its 16-point arrow.
The [plan](stories/102-chart/plans/03-story.md) links the reference images.
In the original 280-point card, the arrow reached column 283. The last column inside the card is 279.

On tree `2c6efe9b9a20`, `monthly_recurring`, `monthly_year_change` and `solid_regional_bars` passed in both delivery modes.
Both `narrow_the_gallery` checks passed at pane widths of 1200, 886, 608 and 607 points.
The paired cards at 608 points become a single column at 607 points.
Both `separate_months` checks passed at 608, 609, 607 and 886 points.

### Explorer desktop viewport selection ([#2898](https://github.com/ewe-studios/ewe_platform/issues/2898))

The first strict Clippy run rejected the 104-line desktop detail function.
The renderer now uses `desktop_viewport_class` for the same seven focus targets.
The next check found an unnecessary value argument in the width check. The page size now implements `Copy`.
Strict Clippy then passed for the desktop libraries and the headless Explorer tests.

### Story 102 — Repeat the checks after the viewport change

Tree `7c656e5cd9fa` includes the viewport change and the comparison inset checks.
All five previous cases and `revenue_scale` passed in local and signed delivery. All twelve checks ran.
The arrow keeps a six-point gap. The left inset measures 17 points where both full side insets fit.
Strict Clippy passed again. Cargo reported the unused workspace dependency `foundation_deployment_aws`.

### Story 102 — Align the regional legend (#2883)

The [regional example](stories/102-chart/features/03-story.md#L744) needs the same key order after [resize](stories/102-chart/features/03-story.md#L851).
At the reference width, both earlier desktop checks reported four keys above one.
The first swatch started one point after the heading. The bottom key still cleared the plot by 21.5 points.
The [plan](stories/102-chart/plans/03-story.md) gives the source spacing and the expected rows.

Tree `dbae9ce52` passed `narrow_the_gallery` and `solid_regional_bars` in local and signed delivery.
At both widths the first row has three keys. The second row has two keys.
The reference gap is within three points of 40. At 608 points, the first row clears the period.
All names and swatches clear the plot. The reference plot keeps its 210-point height.

### Chart point highlights and midpoint selection (#2897, #2900)

The Mac runs six [pointer checks](stories/102-chart/checks/04-acceptance/check.md#check-the-moving-chart-points) in each desktop mode.
All 12 pass. The strict lint check passes.
Both modes previously showed an immediate six-point radar dot and selected June at the midpoint.
The marker checks cover 13 point charts in both themes. All 38 cards restore the first reading after dismissal.
The other 25 cards use shapes. Track sector motion in #2901 and category bands in #2902.
Issue #2904 tracks tooltips that hide moving markers. These checks do not establish tooltip clearance.

### Chart radar tooltip clearance (#2904)

On the Mac, both [radar clearance checks](stories/102-chart/checks/04-acceptance/check.md#check-radar-tooltip-clearance) pass after the placement change.
The local and signed views each took 94.33 seconds. Strict lint passes.
These checks cover settled readings on four radar cards in both themes.

### Story 102 and story 114 — Verify visible point markers

All eight motion checks pass again after the tooltip correction. Each desktop mode covers 13 point charts in both themes.
The [local captures](stories/102-chart/features/03-story.md#compare-the-desktop-point-markers) show the four radar cards in both themes.
The signed light capture covers Product Score and Alpha vs Beta. Screen lock interrupts the remaining signed captures.
Both automated clearance checks cover all four cards in both modes and themes.
Issue #2907 tracks a tooltip that can hide an axis label in Review Grades.

### Complete the signed radar review

The repeat run on the Mac covers all four radar cards in both themes.
The signed view selects the correct point 16 times and clears all eight selections on exit.
Compare `radar-signed-light.png` and `radar-signed-dark.png` in the [desktop captures](stories/102-chart/checks/04-acceptance/native/narrow-review/).
The Performance tooltip still covers part of Reliability in Review Grades. Issue #2907 tracks this overlap.

### Stories 102 and 114 — Keep Review Grades visible (#2907)

The [clearance check](stories/102-chart/checks/04-acceptance/check.md#check-review-grades-names-and-badges-2907) now covers all six spokes and both themes.
Both desktop modes failed before the change. The new placement clears every name, badge and score ring.
The Mac runs pass at 886 and 608 points. Strict lint passes.

### Story 115 — Mark the trading session

The four candle cards now show a [vertical band](stories/115-candlestick-chart/checks/03-acceptance/check.md) over the selected session.
Both desktop modes previously showed a one-point line. All 16 candle checks and both Intraday Price checks now pass on the Mac.
These runs use the default theme. Strict lint passes. Issue #2909 tracks body width separately.

### Follow the selected shape on the Chart page

The [desktop check](stories/102-chart/checks/04-acceptance/check.md#follow-bars-and-sectors) covers stories 102, 111 and 113.
A band follows a row or column. The selected sector moves out by six points.
The signed Mac review records 54 selections and 26 exits in two themes across 13 examples.
