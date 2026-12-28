# Post-Wave-16 Golden Visual Audit Against GPUI Kit

**Recorded**: `2026-12-26 18:47 WAT (+0100)`
**Worktree**: `foundation_ui` (`foundation-ui/consolidated-parity-and-ci` at `c5f70e740`)
**Wave-11 Baseline**: `23 / 83` Light strict passes, `1 / 12` Dark strict passes, `0 / 2` State strict passes (`golden-audit-wave11.md`)

## Glossary

- **CIELAB Color Difference (`DeltaE`)**: Perceptual color distance metric between the rendered image and the golden reference.
- **Component Explorer (`Explorer`)**: Native desktop showcase binary that renders all Foundation User Interface (`UI`) panels.
- **Percentage Points (`pp`)**: Arithmetic difference between two percentage values.
- **Pixel Difference Percentage (`DiffPct`)**: Share of compared pixels whose Red-Green-Blue (`RGB`) channels differ beyond tolerance.
- **Simplified Technical English (`STE`)**: Controlled technical writing standard that uses short active sentences and one idea per sentence.
- **Structural Similarity Index Measure (`SSIM`)**: Luminance, contrast, and structure similarity score where `1.000` is identical.
- **User Interface (`UI`)**: Visual controls, overlays, text, and layouts presented in the application window.

## Executive Summary

The full unfiltered `desktop_visual_compare` command (`EWE_VISUAL_ENFORCE=0`) completes all `83` Light stories, `12` Dark baselines, and `10` interactive state captures.
All `105` captures complete without panics or surface errors.
Zero stories regress in `DiffPct` or lose strict-pass status in any mode.

Strict Light passes stay at `23 / 83` (`27.7%`, `+0` over Wave 11) with zero strict-pass regressions.
Strict Dark passes stay at `1 / 12` (`8.3%`, `+0` over Wave 11), with `79-dialog` passing at `SSIM 0.993` and `DiffPct 0.9%`.
Strict Interactive State passes increase to `1 / 2` compared references (`1 / 10` total state captures, `+1` over Wave 11).
`76-alert-dialog` `default` newly passes at `SSIM 0.997` and `DiffPct 0.5%`, down `-1.6 pp` from `2.1%` in Wave 11.
`76-alert-dialog` `sync` drops `-2.3 pp` from `3.1%` to `0.8%` `DiffPct`, missing strict pass only on `SSIM 0.985`.

In Light mode, `22` stories reduce `DiffPct` and `0` stories regress.
Major Light reductions land on `60-virtual-list` (`-4.9 pp`, `7.1%` to `2.2%`), `102-chart` (`-1.6 pp`), and `107-theme-colors` (`-1.5 pp`).
Additional Light reductions above one percentage point land on `106-tag` (`-1.3 pp`) and `80-diff` (`-1.3 pp`).
Moderate Light reductions land on `11-slider` (`-0.8 pp`), `64-separator` (`-0.5 pp`), and `34-editor-diff` (`-0.4 pp`).
Light gains of `-0.3 pp` land on `08-radio`, `35-form`, and `55-dock`.
Light gains of `-0.2 pp` land on `108-shell` and `84-notification`.
Light gains of `-0.1 pp` land on nine stories: `15-select`, `19-menu`, `58-layout-direction`, `59-list`, `65-sidebar`, `68-data-table`, `75-alert`, `91-tooltip`, and `92-empty`.
In Dark mode, `102-chart` drops `-1.2 pp` from `11.1%` to `9.9%`, moving out of the High bucket.
Dark baselines `02-button` (`1.9%` to `1.8%`) and `75-alert` (`5.7%` to `5.6%`) each improve by `-0.1 pp`.

## Strict Pass Counts Across Modes

The visual gate passes when `SSIM >= 0.990` and unrounded `DiffPct < 1.00%`.

| Mode | Total | Completed | Strict Pass | Share of Completed | Wave-11 Pass | Net Delta |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Light Gallery | 83 | 83 | 23 | 27.7% | 23 | +0 |
| Dark Baseline | 12 | 12 | 1 | 8.3% | 1 | +0 |
| Interactive State | 10 | 10 | 1 | 10.0% | 0 | +1 |
| **All Modes** | **105** | **105** | **25** | **23.8%** | **24** | **+1** |

Eight interactive state captures run without Kit reference images and receive `INFO` status.
Only `97` completed captures (`83` Light, `12` Dark, `2` State) compare against golden Kit images.

## Bucketed Breakdown

### 83-Story Light Breakdown

| Bucket | Count | Share of 83 | Wave-11 | Notes |
| --- | ---: | ---: | ---: | --- |
| Strict Pass (`< 1.00%` and `SSIM >= 0.990`) | 23 | 27.7% | 23 | `89-skeleton`, `63-scrollbar`, `53-breadcrumb`, `46-clipboard`, `04-dropdown-button`, `12-rating`, `62-reveal-tab-focus`, `101-carousel`, `61-resizable`, `32-otp-input`, `51-live-region`, `16-combobox`, `18-kbd`, `23-native-menu`, `90-spinner`, `31-number-input`, `39-time-field`, `42-speech`, `54-collapsible`, `76-alert-dialog`, `79-dialog`, `87-sheet`, `104-image` |
| Sub-1% Low-`SSIM` (`< 1.00%`, `SSIM < 0.990`) | 0 | 0.0% | 0 | None |
| Near Miss (`1.0%–3.0%`) | 28 | 33.7% | 27 | `60-virtual-list` (`2.2%`) moves from Medium into Near Miss |
| Medium (`3.0%–10.0%`) | 30 | 36.1% | 31 | `DiffPct` from `3.0%` through `10.0%` |
| High (`> 10.0%`) | 2 | 2.4% | 2 | `34-editor-diff` (`11.0%`), `108-shell` (`11.3%`) |
| **Total** | **83** | **100.0%** | **83** | **23 PASS, 60 FAIL** |

Note that `54-collapsible`, `76-alert-dialog`, `79-dialog`, `87-sheet`, and `104-image` round to `1.0%` while remaining below `1.00%` unrounded (`PASS`).
By contrast, `38-date-picker` (`SSIM 0.994`) and `14-pagination` (`SSIM 0.981`) round to `1.0%` while remaining at or above `1.00%` unrounded (`FAIL`).

### Newly Passing Stories and Regressions Since Wave 11

- **Newly Passing Light Stories**: None (`23 / 83` unchanged).
- **Newly Passing Dark Stories**: None (`1 / 12` unchanged; `79-dialog` remains passing at `SSIM 0.993`, `DiffPct 0.9%`).
- **Newly Passing Interactive State Capture**: `76-alert-dialog` `default` (`SSIM 0.997`, `DiffPct 0.5%`, down from `2.1%` `FAIL` in Wave 11).
- **Regressions (Any Mode)**: None (`0` strict-pass regressions and `0` `DiffPct` regressions across all `105` captures).

### Dark Baseline and State Breakdown

| Mode | Total | Strict Pass (`< 1.0%`) | Sub-1% Low-`SSIM` | Near Miss (`1.0%–3.0%`) | Medium (`3.0%–10.0%`) | High (`> 10.0%`) | Info (No Ref) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Dark Baseline | 12 | 1 | 0 | 3 | 7 | 1 | 0 |
| Interactive State | 10 | 1 | 1 | 0 | 0 | 0 | 8 |

## Top 15 Remaining Highest-`DiffPct` Light Stories

| Rank | Story | SSIM | DeltaE | MeanDiff | DiffPct | Wave-11 DiffPct | Delta |
| ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | `108-shell` | 0.748 | 3.62 | 9.24 | 11.3% | 11.5% | -0.2 pp |
| 2 | `34-editor-diff` | 0.770 | 4.13 | 8.62 | 11.0% | 11.4% | -0.4 pp |
| 3 | `26-settings` | 0.789 | 3.10 | 8.37 | 7.8% | 7.8% | +0.0 pp |
| 4 | `69-tabs` | 0.803 | 2.13 | 5.66 | 7.7% | 7.7% | +0.0 pp |
| 5 | `102-chart` | 0.933 | 2.45 | 3.99 | 7.6% | 9.2% | -1.6 pp |
| 6 | `106-tag` | 0.880 | 1.70 | 3.24 | 6.7% | 8.0% | -1.3 pp |
| 7 | `68-data-table` | 0.949 | 2.03 | 4.36 | 6.2% | 6.3% | -0.1 pp |
| 8 | `80-diff` | 0.887 | 2.32 | 5.10 | 6.0% | 7.3% | -1.3 pp |
| 9 | `33-editor` | 0.921 | 1.90 | 3.75 | 5.9% | 5.9% | +0.0 pp |
| 10 | `65-sidebar` | 0.877 | 2.25 | 5.80 | 5.6% | 5.7% | -0.1 pp |
| 11 | `75-alert` | 0.962 | 1.45 | 2.66 | 5.6% | 5.7% | -0.1 pp |
| 12 | `67-table` | 0.897 | 1.54 | 3.80 | 5.5% | 5.5% | +0.0 pp |
| 13 | `56-grid-layout` | 0.905 | 1.62 | 4.25 | 5.5% | 5.5% | +0.0 pp |
| 14 | `66-status-bar` | 0.827 | 1.25 | 3.45 | 5.4% | 5.4% | +0.0 pp |
| 15 | `81-hover-card` | 0.860 | 1.35 | 3.62 | 5.3% | 5.3% | +0.0 pp |

## Complete 83-Story Light Results

Rows follow pass status first and then ascend from lowest `DiffPct` to highest `DiffPct`.

| Rank | Story | Capture | SSIM | DeltaE | MeanDiff | DiffPct | Wave-11 DiffPct | Delta | Status |
| ---: | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | `89-skeleton` | `Skeleton` | 0.998 | 0.11 | 0.30 | 0.3% | 0.3% | +0.0 pp | PASS |
| 2 | `63-scrollbar` | `Scrollbar` | 0.996 | 0.14 | 0.37 | 0.4% | 0.4% | +0.0 pp | PASS |
| 3 | `53-breadcrumb` | `Breadcrumb` | 0.997 | 0.10 | 0.27 | 0.5% | 0.5% | +0.0 pp | PASS |
| 4 | `46-clipboard` | `Clipboard` | 0.996 | 0.14 | 0.36 | 0.5% | 0.5% | +0.0 pp | PASS |
| 5 | `04-dropdown-button` | `DropdownButton` | 0.995 | 0.15 | 0.39 | 0.5% | 0.5% | +0.0 pp | PASS |
| 6 | `12-rating` | `Rating` | 0.997 | 0.12 | 0.27 | 0.6% | 0.6% | +0.0 pp | PASS |
| 7 | `62-reveal-tab-focus` | `RevealTabFocus` | 0.996 | 0.10 | 0.29 | 0.6% | 0.6% | +0.0 pp | PASS |
| 8 | `101-carousel` | `Carousel` | 0.994 | 0.15 | 0.39 | 0.6% | 0.6% | +0.0 pp | PASS |
| 9 | `61-resizable` | `Resizable` | 0.994 | 0.19 | 0.50 | 0.6% | 0.6% | +0.0 pp | PASS |
| 10 | `32-otp-input` | `OtpInput` | 0.993 | 0.19 | 0.52 | 0.7% | 0.7% | +0.0 pp | PASS |
| 11 | `51-live-region` | `LiveRegion` | 0.991 | 0.19 | 0.51 | 0.7% | 0.7% | +0.0 pp | PASS |
| 12 | `16-combobox` | `Combobox` | 0.995 | 0.15 | 0.41 | 0.8% | 0.8% | +0.0 pp | PASS |
| 13 | `18-kbd` | `Kbd` | 0.995 | 0.14 | 0.39 | 0.8% | 0.8% | +0.0 pp | PASS |
| 14 | `23-native-menu` | `NativeMenu` | 0.993 | 0.19 | 0.51 | 0.8% | 0.8% | +0.0 pp | PASS |
| 15 | `90-spinner` | `Spinner` | 0.993 | 0.21 | 0.54 | 0.8% | 0.8% | +0.0 pp | PASS |
| 16 | `31-number-input` | `NumberInput` | 0.992 | 0.22 | 0.62 | 0.8% | 0.8% | +0.0 pp | PASS |
| 17 | `39-time-field` | `TimeField` | 0.994 | 0.19 | 0.49 | 0.9% | 0.9% | +0.0 pp | PASS |
| 18 | `42-speech` | `Speech` | 0.993 | 0.18 | 0.50 | 0.9% | 0.9% | +0.0 pp | PASS |
| 19 | `54-collapsible` | `Collapsible` | 0.995 | 0.19 | 0.49 | 1.0% | 1.0% | +0.0 pp | PASS |
| 20 | `76-alert-dialog` | `AlertDialog` | 0.993 | 0.23 | 0.54 | 1.0% | 1.0% | +0.0 pp | PASS |
| 21 | `79-dialog` | `Dialog` | 0.992 | 0.25 | 0.64 | 1.0% | 1.0% | +0.0 pp | PASS |
| 22 | `87-sheet` | `Sheet` | 0.992 | 0.26 | 0.68 | 1.0% | 1.0% | +0.0 pp | PASS |
| 23 | `104-image` | `Image` | 0.991 | 0.27 | 0.43 | 1.0% | 1.0% | +0.0 pp | PASS |
| 24 | `38-date-picker` | `DatePicker` | 0.994 | 0.19 | 0.51 | 1.0% | 1.0% | +0.0 pp | FAIL |
| 25 | `14-pagination` | `Pagination` | 0.981 | 0.34 | 0.89 | 1.0% | 1.0% | +0.0 pp | FAIL |
| 26 | `100-badge` | `Badge` | 0.997 | 0.24 | 0.41 | 1.1% | 1.1% | +0.0 pp | FAIL |
| 27 | `17-command` | `Command` | 0.994 | 0.22 | 0.60 | 1.1% | 1.1% | +0.0 pp | FAIL |
| 28 | `24-toolbar` | `Toolbar` | 0.986 | 0.29 | 0.77 | 1.1% | 1.1% | +0.0 pp | FAIL |
| 29 | `07-checkbox` | `Checkbox` | 0.995 | 0.21 | 0.56 | 1.2% | 1.2% | +0.0 pp | FAIL |
| 30 | `85-popover` | `Popover` | 0.992 | 0.26 | 0.67 | 1.2% | 1.2% | +0.0 pp | FAIL |
| 31 | `15-select` | `Select` | 0.989 | 0.29 | 0.78 | 1.2% | 1.3% | -0.1 pp | FAIL |
| 32 | `05-toggle` | `Toggle` | 0.985 | 0.33 | 0.86 | 1.2% | 1.2% | +0.0 pp | FAIL |
| 33 | `78-bubble` | `Bubble` | 0.995 | 0.28 | 0.61 | 1.3% | 1.3% | +0.0 pp | FAIL |
| 34 | `47-label` | `Label` | 0.992 | 0.27 | 0.71 | 1.3% | 1.3% | +0.0 pp | FAIL |
| 35 | `08-radio` | `Radio` | 0.980 | 0.43 | 1.13 | 1.4% | 1.7% | -0.3 pp | FAIL |
| 36 | `82-message` | `Message` | 0.994 | 0.26 | 0.65 | 1.5% | 1.5% | +0.0 pp | FAIL |
| 37 | `91-tooltip` | `Tooltip` | 0.983 | 0.44 | 1.14 | 1.5% | 1.6% | -0.1 pp | FAIL |
| 38 | `11-slider` | `Slider` | 0.968 | 0.46 | 1.22 | 1.5% | 2.3% | -0.8 pp | FAIL |
| 39 | `40-color-picker` | `ColorPicker` | 0.992 | 0.72 | 1.18 | 1.6% | 1.6% | +0.0 pp | FAIL |
| 40 | `99-avatar` | `Avatar` | 0.994 | 0.34 | 0.67 | 1.7% | 1.7% | +0.0 pp | FAIL |
| 41 | `88-shimmer` | `Shimmer` | 0.989 | 0.43 | 1.08 | 1.9% | 1.9% | +0.0 pp | FAIL |
| 42 | `02-button` | `Button` | 0.981 | 0.55 | 1.31 | 1.9% | 1.9% | +0.0 pp | FAIL |
| 43 | `84-notification` | `Notification` | 0.972 | 0.60 | 1.36 | 1.9% | 2.1% | -0.2 pp | FAIL |
| 44 | `86-progress` | `Progress` | 0.959 | 0.73 | 1.92 | 1.9% | 1.9% | +0.0 pp | FAIL |
| 45 | `105-marker` | `Marker` | 0.981 | 0.37 | 0.99 | 2.0% | 2.0% | +0.0 pp | FAIL |
| 46 | `92-empty` | `Empty` | 0.971 | 0.49 | 1.30 | 2.1% | 2.2% | -0.1 pp | FAIL |
| 47 | `60-virtual-list` | `VirtualList` | 0.951 | 0.94 | 2.39 | 2.2% | 7.1% | -4.9 pp | FAIL |
| 48 | `50-description-list` | `DescriptionList` | 0.986 | 0.59 | 1.51 | 2.3% | 2.3% | +0.0 pp | FAIL |
| 49 | `52-accordion` | `Accordion` | 0.976 | 0.60 | 1.55 | 2.3% | 2.3% | +0.0 pp | FAIL |
| 50 | `19-menu` | `Menu` | 0.961 | 0.61 | 1.60 | 2.8% | 2.9% | -0.1 pp | FAIL |
| 51 | `37-calendar` | `Calendar` | 0.952 | 0.92 | 2.39 | 2.9% | 2.9% | +0.0 pp | FAIL |
| 52 | `70-tree` | `Tree` | 0.909 | 1.35 | 3.52 | 3.5% | 3.5% | +0.0 pp | FAIL |
| 53 | `77-attachment` | `Attachment` | 0.979 | 0.71 | 1.53 | 3.7% | 3.7% | +0.0 pp | FAIL |
| 54 | `57-group-box` | `GroupBox` | 0.933 | 1.03 | 2.70 | 3.8% | 3.8% | +0.0 pp | FAIL |
| 55 | `64-separator` | `Separator` | 0.900 | 0.81 | 2.23 | 4.1% | 4.6% | -0.5 pp | FAIL |
| 56 | `55-dock` | `Dock` | 0.886 | 1.81 | 4.73 | 4.2% | 4.5% | -0.3 pp | FAIL |
| 57 | `58-layout-direction` | `LayoutDirection` | 0.870 | 1.50 | 3.96 | 4.5% | 4.6% | -0.1 pp | FAIL |
| 58 | `107-theme-colors` | `ThemeColors` | 0.902 | 2.34 | 6.15 | 4.7% | 6.2% | -1.5 pp | FAIL |
| 59 | `29-textarea` | `Textarea` | 0.948 | 1.50 | 3.85 | 4.8% | 4.8% | +0.0 pp | FAIL |
| 60 | `10-switch` | `Switch` | 0.878 | 1.33 | 3.58 | 4.9% | 4.9% | +0.0 pp | FAIL |
| 61 | `103-icon` | `Icon` | 0.859 | 1.24 | 3.32 | 4.9% | 4.9% | +0.0 pp | FAIL |
| 62 | `30-input-group` | `InputGroup` | 0.844 | 1.18 | 3.24 | 4.9% | 4.9% | +0.0 pp | FAIL |
| 63 | `36-questionnaire` | `Questionnaire` | 0.874 | 1.66 | 4.46 | 5.0% | 5.0% | +0.0 pp | FAIL |
| 64 | `59-list` | `List` | 0.868 | 2.44 | 6.21 | 5.1% | 5.2% | -0.1 pp | FAIL |
| 65 | `35-form` | `Form` | 0.856 | 1.39 | 3.65 | 5.1% | 5.4% | -0.3 pp | FAIL |
| 66 | `28-input` | `Input` | 0.843 | 1.27 | 3.45 | 5.1% | 5.1% | +0.0 pp | FAIL |
| 67 | `13-stepper` | `Stepper` | 0.836 | 1.87 | 4.95 | 5.1% | 5.1% | +0.0 pp | FAIL |
| 68 | `83-message-scroller` | `MessageScroller` | 0.875 | 2.49 | 6.52 | 5.2% | 5.2% | +0.0 pp | FAIL |
| 69 | `81-hover-card` | `HoverCard` | 0.860 | 1.35 | 3.62 | 5.3% | 5.3% | +0.0 pp | FAIL |
| 70 | `66-status-bar` | `StatusBar` | 0.827 | 1.25 | 3.45 | 5.4% | 5.4% | +0.0 pp | FAIL |
| 71 | `56-grid-layout` | `GridLayout` | 0.905 | 1.62 | 4.25 | 5.5% | 5.5% | +0.0 pp | FAIL |
| 72 | `67-table` | `Table` | 0.897 | 1.54 | 3.80 | 5.5% | 5.5% | +0.0 pp | FAIL |
| 73 | `75-alert` | `Alert` | 0.962 | 1.45 | 2.66 | 5.6% | 5.7% | -0.1 pp | FAIL |
| 74 | `65-sidebar` | `Sidebar` | 0.877 | 2.25 | 5.80 | 5.6% | 5.7% | -0.1 pp | FAIL |
| 75 | `33-editor` | `Editor` | 0.921 | 1.90 | 3.75 | 5.9% | 5.9% | +0.0 pp | FAIL |
| 76 | `80-diff` | `Diff` | 0.887 | 2.32 | 5.10 | 6.0% | 7.3% | -1.3 pp | FAIL |
| 77 | `68-data-table` | `DataTable` | 0.949 | 2.03 | 4.36 | 6.2% | 6.3% | -0.1 pp | FAIL |
| 78 | `106-tag` | `Tag` | 0.880 | 1.70 | 3.24 | 6.7% | 8.0% | -1.3 pp | FAIL |
| 79 | `102-chart` | `Chart` | 0.933 | 2.45 | 3.99 | 7.6% | 9.2% | -1.6 pp | FAIL |
| 80 | `69-tabs` | `Tabs` | 0.803 | 2.13 | 5.66 | 7.7% | 7.7% | +0.0 pp | FAIL |
| 81 | `26-settings` | `Settings` | 0.789 | 3.10 | 8.37 | 7.8% | 7.8% | +0.0 pp | FAIL |
| 82 | `34-editor-diff` | `EditorDiff` | 0.770 | 4.13 | 8.62 | 11.0% | 11.4% | -0.4 pp | FAIL |
| 83 | `108-shell` | `Shell` | 0.748 | 3.62 | 9.24 | 11.3% | 11.5% | -0.2 pp | FAIL |

## Complete Dark Baseline Results

| Story | Capture | SSIM | DeltaE | MeanDiff | DiffPct | Wave-11 DiffPct | Delta | Status |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `79-dialog` | `Dialog` | 0.993 | 0.25 | 0.62 | 0.9% | 0.9% | +0.0 pp | PASS |
| `07-checkbox` | `Checkbox` | 0.995 | 0.21 | 0.53 | 1.1% | 1.1% | +0.0 pp | FAIL |
| `82-message` | `Message` | 0.994 | 0.27 | 0.61 | 1.4% | 1.4% | +0.0 pp | FAIL |
| `02-button` | `Button` | 0.981 | 0.57 | 1.30 | 1.8% | 1.9% | -0.1 pp | FAIL |
| `37-calendar` | `Calendar` | 0.951 | 1.03 | 2.54 | 3.0% | 3.0% | +0.0 pp | FAIL |
| `77-attachment` | `Attachment` | 0.975 | 0.74 | 1.50 | 3.6% | 3.6% | +0.0 pp | FAIL |
| `10-switch` | `Switch` | 0.885 | 1.52 | 3.61 | 5.0% | 5.0% | +0.0 pp | FAIL |
| `75-alert` | `Alert` | 0.961 | 1.73 | 2.94 | 5.6% | 5.7% | -0.1 pp | FAIL |
| `35-form` | `Form` | 0.816 | 2.08 | 4.93 | 5.8% | 5.8% | +0.0 pp | FAIL |
| `26-settings` | `Settings` | 0.796 | 3.15 | 7.52 | 8.1% | 8.1% | +0.0 pp | FAIL |
| `102-chart` | `Chart` | 0.922 | 3.39 | 4.63 | 9.9% | 11.1% | -1.2 pp | FAIL |
| `68-data-table` | `DataTable` | 0.526 | 9.23 | 19.92 | 19.1% | 19.1% | +0.0 pp | FAIL |

## Complete Interactive State Results

| Story | Capture | StageCrop | SSIM | DeltaE | MeanDiff | DiffPct | Wave-11 DiffPct | Delta | Status |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `76-alert-dialog` | `default` | `896x299 -> 896x299` | 0.997 | 0.13 | 0.25 | 0.5% | 2.1% | -1.6 pp | PASS |
| `76-alert-dialog` | `sync` | `896x302 -> 896x302` | 0.985 | 0.45 | 1.14 | 0.8% | 3.1% | -2.3 pp | FAIL |
| `02-button` | `loading` | `1772x1376 (no ref)` | - | - | - | - | - | - | INFO |
| `02-button` | `pressed` | `1772x1376 (no ref)` | - | - | - | - | - | - | INFO |
| `16-combobox` | `open-default` | `1772x1376 (no ref)` | - | - | - | - | - | - | INFO |
| `16-combobox` | `open-footer` | `1772x1376 (no ref)` | - | - | - | - | - | - | INFO |
| `16-combobox` | `open-groups` | `1772x1376 (no ref)` | - | - | - | - | - | - | INFO |
| `24-toolbar` | `font-open` | `1772x1376 (no ref)` | - | - | - | - | - | - | INFO |
| `24-toolbar` | `size-menu` | `1772x1376 (no ref)` | - | - | - | - | - | - | INFO |
| `70-tree` | `expanded-selected` | `1772x1376 (no ref)` | - | - | - | - | - | - | INFO |
