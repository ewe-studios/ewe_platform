# Post-Wave-11 Golden Visual Audit Against GPUI Kit

**Recorded**: `2026-12-26 07:29 WAT (+0100)`
**Worktree**: `foundation_ui` (`foundation-ui/consolidated-parity-and-ci` at `8519da0a1`, uncommitted Wave 11 changes)
**Wave-10 Baseline**: `22 / 83` Light strict passes, `1 / 12` Dark strict passes (`golden-audit-wave10.md`)
**Wave-8 Baseline**: `22 / 83` Light strict passes, `1 / 12` Dark strict passes (`golden-audit-wave8.md`)

## Glossary

- **CIELAB Color Difference (`DeltaE`)**: Perceptual color distance metric between the rendered image and the golden reference.
- **Component Explorer (`Explorer`)**: Native desktop showcase binary that renders all Foundation User Interface (`UI`) panels.
- **International Color Consortium Version 4.0 (`ICC v4.0`)**: Color profile standard embedded in macOS window and reference captures.
- **Percentage Points (`pp`)**: Arithmetic difference between two percentage values.
- **Pixel Difference Percentage (`DiffPct`)**: Share of compared pixels whose Red-Green-Blue (`RGB`) channels differ beyond tolerance.
- **Simplified Technical English (`STE`)**: Controlled technical writing standard that uses short active sentences and one idea per sentence.
- **Standard Red-Green-Blue (`sRGB`)**: Standard color space used for golden visual comparison.
- **Structural Similarity Index Measure (`SSIM`)**: Luminance, contrast, and structure similarity score where `1.000` is identical.
- **User Interface (`UI`)**: Visual controls, overlays, text, and layouts presented in the application window.

## Executive Summary

Wave 11 merges `w11-b-top8.json` and `w11-c-med10.json` into `native-theme.json` and enables `ICC v4.0` to `sRGB` color conversion.
The full unfiltered `desktop_visual_compare` command (`EWE_VISUAL_ENFORCE=0`) completes all `83` Light stories, `12` Dark baselines, and `10` interactive state captures.
All `105` captures complete without panics or surface errors.

Strict Light passes increase to `23 / 83` (`27.7%`, `+1` over Wave 10) with zero strict-pass regressions.
`104-image` newly passes in Light mode at `SSIM 0.991` and `DiffPct 1.0%` (`-0.6 pp` from `1.6%` in Wave 10).
`54-collapsible` stays `PASS` (`1.0%`, `SSIM 0.995`, `DeltaE 0.19`, `MeanDiff 0.49`) after matching `co-ok` and `co-track` to sRGB.
Strict Dark passes remain at `1 / 12` (`8.3%`), with `79-dialog` passing at `SSIM 0.993` and `DiffPct 0.9%`.
Zero Dark stories newly pass or lose strict-pass status.

Major Light reductions land on `40-color-picker` (`-5.9 pp`), `82-message` (`-3.1 pp`), `29-textarea` (`-2.0 pp`), `34-editor-diff` (`-1.5 pp`), and `64-separator` (`-1.0 pp`).
Smaller Light gains land on `26-settings` (`-0.8 pp`), `69-tabs` (`-0.8 pp`), `104-image` (`-0.6 pp`), and `77-attachment` (`-0.3 pp`).
Light gains of `-0.2 pp` land on `102-chart`, `68-data-table`, `56-grid-layout`, and `67-table`.
Light gains of `-0.1 pp` land on `99-avatar`, `100-badge`, and `10-switch`.
Five open-loop edits (`80-diff`, `106-tag`, `107-theme-colors`, `60-virtual-list`, and `33-editor`) revert to `HEAD` (`8519da0a1`).
After revert, `80-diff` (`7.3%`), `107-theme-colors` (`6.2%`), and `60-virtual-list` (`7.1%`) match Wave 10 exactly.
`33-editor` (`5.9%`, `+0.1 pp`) and `106-tag` (`8.0%`, `+1.7 pp`) reflect only the `ICC v4.0` to `sRGB` color conversion on saturated swatches.
Four other Light stories increase by `+0.1 pp`: `02-button`, `65-sidebar`, `75-alert`, and `108-shell`.
Interactive state capture `76-alert-dialog` `default` drops from `91.0%` to `2.1%`.
Interactive state capture `76-alert-dialog` `sync` drops from `28.6%` to `3.1%`.
In Dark mode, four baselines improve: `102-chart` (`-1.1 pp`), `26-settings` (`-0.9 pp`), `77-attachment` (`-0.3 pp`), and `10-switch` (`-0.1 pp`).
Four Dark baselines regress slightly: `75-alert` (`+0.4 pp`), `68-data-table` (`+0.2 pp`), `02-button` (`+0.1 pp`), and `82-message` (`+0.1 pp`).

## Strict Pass Counts Across Modes

The visual gate passes when `SSIM >= 0.990` and unrounded `DiffPct < 1.00%`.

| Mode | Total | Completed | Strict Pass | Share of Completed | Wave-10 Pass | Net Delta |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Light Gallery | 83 | 83 | 23 | 27.7% | 22 | +1 |
| Dark Baseline | 12 | 12 | 1 | 8.3% | 1 | +0 |
| Interactive State | 10 | 10 | 0 | 0.0% | 0 | +0 |
| **All Modes** | **105** | **105** | **24** | **22.9%** | **23** | **+1** |

Eight interactive state captures run without Kit reference images and receive `INFO` status.
Only `97` completed captures (`83` Light, `12` Dark, `2` State) compare against golden Kit images.

## Bucketed Breakdown

### 83-Story Light Breakdown

| Bucket | Count | Share of 83 | Wave-10 | Notes |
| --- | ---: | ---: | ---: | --- |
| Strict Pass (`< 1.00%` and `SSIM >= 0.990`) | 23 | 27.7% | 22 | `89-skeleton`, `63-scrollbar`, `53-breadcrumb`, `46-clipboard`, `04-dropdown-button`, `12-rating`, `62-reveal-tab-focus`, `101-carousel`, `61-resizable`, `32-otp-input`, `51-live-region`, `16-combobox`, `18-kbd`, `23-native-menu`, `90-spinner`, `31-number-input`, `39-time-field`, `42-speech`, `54-collapsible`, `76-alert-dialog`, `79-dialog`, `87-sheet`, `104-image` |
| Sub-1% Low-`SSIM` (`< 1.00%`, `SSIM < 0.990`) | 0 | 0.0% | 0 | None |
| Near Miss (`1.0%–3.0%`) | 27 | 32.5% | 26 | Unrounded `DiffPct` from `1.0%` (`FAIL`) to `< 3.0%` |
| Medium (`3.0%–10.0%`) | 31 | 37.3% | 33 | `DiffPct` from `3.0%` through `10.0%` |
| High (`> 10.0%`) | 2 | 2.4% | 2 | `34-editor-diff` (`11.4%`), `108-shell` (`11.5%`) |
| **Total** | **83** | **100.0%** | **83** | **23 PASS, 60 FAIL** |

Note that `54-collapsible`, `76-alert-dialog`, `79-dialog`, `87-sheet`, and `104-image` round to `1.0%` while remaining below `1.00%` unrounded (`PASS`).
By contrast, `38-date-picker` (`SSIM 0.994`) and `14-pagination` (`SSIM 0.981`) round to `1.0%` while remaining at or above `1.00%` unrounded (`FAIL`).

### Newly Passing Stories and Strict-Pass Regressions Since Wave 10

- **Newly Passing Light Story**: `104-image` (`SSIM 0.991`, `DiffPct 1.0%`, down from `1.6%` `FAIL` in Wave 10).
- **Light Strict-Pass Regressions**: None. `54-collapsible` stays passing (`SSIM 0.995`, `DiffPct 1.0%`, `PASS`).
- **Newly Passing Dark Stories**: None. `79-dialog` remains passing (`SSIM 0.993`, `DiffPct 0.9%`) with zero Dark strict-pass regressions.

### Dark Baseline and State Breakdown

| Mode | Total | Strict Pass (`< 1.0%`) | Near Miss (`1.0%–3.0%`) | Medium (`3.0%–10.0%`) | High (`> 10.0%`) | Info (No Ref) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Dark Baseline | 12 | 1 | 3 | 6 | 2 | 0 |
| Interactive State | 10 | 0 | 1 | 1 | 0 | 8 |

## Top 15 Remaining Highest-`DiffPct` Light Stories

| Rank | Story | SSIM | DeltaE | MeanDiff | DiffPct | Wave-10 DiffPct | Delta |
| ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | `108-shell` | 0.746 | 3.64 | 9.31 | 11.5% | 11.4% | +0.1 pp |
| 2 | `34-editor-diff` | 0.742 | 4.53 | 9.30 | 11.4% | 12.9% | -1.5 pp |
| 3 | `102-chart` | 0.916 | 2.45 | 4.25 | 9.2% | 9.4% | -0.2 pp |
| 4 | `106-tag` | 0.880 | 1.76 | 3.38 | 8.0% | 6.3% | +1.7 pp |
| 5 | `26-settings` | 0.789 | 3.10 | 8.37 | 7.8% | 8.6% | -0.8 pp |
| 6 | `69-tabs` | 0.803 | 2.13 | 5.66 | 7.7% | 8.5% | -0.8 pp |
| 7 | `80-diff` | 0.840 | 3.00 | 6.61 | 7.3% | 7.3% | +0.0 pp |
| 8 | `60-virtual-list` | 0.903 | 1.31 | 3.42 | 7.1% | 7.1% | +0.0 pp |
| 9 | `68-data-table` | 0.949 | 2.05 | 4.45 | 6.3% | 6.5% | -0.2 pp |
| 10 | `107-theme-colors` | 0.859 | 2.97 | 7.80 | 6.2% | 6.2% | +0.0 pp |
| 11 | `33-editor` | 0.921 | 1.90 | 3.75 | 5.9% | 5.8% | +0.1 pp |
| 12 | `65-sidebar` | 0.871 | 2.29 | 5.92 | 5.7% | 5.6% | +0.1 pp |
| 13 | `75-alert` | 0.956 | 1.61 | 2.95 | 5.7% | 5.6% | +0.1 pp |
| 14 | `67-table` | 0.897 | 1.52 | 3.78 | 5.5% | 5.7% | -0.2 pp |
| 15 | `56-grid-layout` | 0.905 | 1.62 | 4.25 | 5.5% | 5.7% | -0.2 pp |

## Complete 83-Story Light Results

Rows follow pass status first and then ascend from lowest `DiffPct` to highest `DiffPct`.

| Rank | Story | Capture | SSIM | DeltaE | MeanDiff | DiffPct | Wave-10 DiffPct | Delta | Status |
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
| 23 | `104-image` | `Image` | 0.991 | 0.27 | 0.43 | 1.0% | 1.6% | -0.6 pp | PASS |
| 24 | `38-date-picker` | `DatePicker` | 0.994 | 0.19 | 0.51 | 1.0% | 1.0% | +0.0 pp | FAIL |
| 25 | `14-pagination` | `Pagination` | 0.981 | 0.33 | 0.87 | 1.0% | 1.0% | +0.0 pp | FAIL |
| 26 | `100-badge` | `Badge` | 0.997 | 0.24 | 0.41 | 1.1% | 1.2% | -0.1 pp | FAIL |
| 27 | `17-command` | `Command` | 0.994 | 0.22 | 0.60 | 1.1% | 1.1% | +0.0 pp | FAIL |
| 28 | `24-toolbar` | `Toolbar` | 0.986 | 0.29 | 0.77 | 1.1% | 1.1% | +0.0 pp | FAIL |
| 29 | `07-checkbox` | `Checkbox` | 0.995 | 0.21 | 0.55 | 1.2% | 1.2% | +0.0 pp | FAIL |
| 30 | `85-popover` | `Popover` | 0.992 | 0.26 | 0.67 | 1.2% | 1.2% | +0.0 pp | FAIL |
| 31 | `05-toggle` | `Toggle` | 0.984 | 0.33 | 0.88 | 1.2% | 1.2% | +0.0 pp | FAIL |
| 32 | `78-bubble` | `Bubble` | 0.995 | 0.27 | 0.60 | 1.3% | 1.3% | +0.0 pp | FAIL |
| 33 | `47-label` | `Label` | 0.992 | 0.27 | 0.71 | 1.3% | 1.3% | +0.0 pp | FAIL |
| 34 | `15-select` | `Select` | 0.986 | 0.32 | 0.86 | 1.3% | 1.3% | +0.0 pp | FAIL |
| 35 | `82-message` | `Message` | 0.994 | 0.26 | 0.65 | 1.5% | 4.6% | -3.1 pp | FAIL |
| 36 | `40-color-picker` | `ColorPicker` | 0.992 | 0.72 | 1.18 | 1.6% | 7.5% | -5.9 pp | FAIL |
| 37 | `91-tooltip` | `Tooltip` | 0.982 | 0.46 | 1.20 | 1.6% | 1.6% | +0.0 pp | FAIL |
| 38 | `99-avatar` | `Avatar` | 0.994 | 0.34 | 0.67 | 1.7% | 1.8% | -0.1 pp | FAIL |
| 39 | `08-radio` | `Radio` | 0.970 | 0.46 | 1.23 | 1.7% | 1.7% | +0.0 pp | FAIL |
| 40 | `88-shimmer` | `Shimmer` | 0.989 | 0.43 | 1.08 | 1.9% | 1.9% | +0.0 pp | FAIL |
| 41 | `02-button` | `Button` | 0.981 | 0.55 | 1.31 | 1.9% | 1.8% | +0.1 pp | FAIL |
| 42 | `86-progress` | `Progress` | 0.959 | 0.73 | 1.92 | 1.9% | 1.9% | +0.0 pp | FAIL |
| 43 | `105-marker` | `Marker` | 0.981 | 0.37 | 0.99 | 2.0% | 2.0% | +0.0 pp | FAIL |
| 44 | `84-notification` | `Notification` | 0.969 | 0.64 | 1.43 | 2.1% | 2.1% | +0.0 pp | FAIL |
| 45 | `92-empty` | `Empty` | 0.968 | 0.54 | 1.44 | 2.2% | 2.2% | +0.0 pp | FAIL |
| 46 | `50-description-list` | `DescriptionList` | 0.986 | 0.59 | 1.51 | 2.3% | 2.3% | +0.0 pp | FAIL |
| 47 | `52-accordion` | `Accordion` | 0.976 | 0.60 | 1.55 | 2.3% | 2.3% | +0.0 pp | FAIL |
| 48 | `11-slider` | `Slider` | 0.956 | 0.65 | 1.73 | 2.3% | 2.3% | +0.0 pp | FAIL |
| 49 | `19-menu` | `Menu` | 0.958 | 0.67 | 1.76 | 2.9% | 2.9% | +0.0 pp | FAIL |
| 50 | `37-calendar` | `Calendar` | 0.949 | 0.96 | 2.49 | 2.9% | 2.9% | +0.0 pp | FAIL |
| 51 | `70-tree` | `Tree` | 0.909 | 1.35 | 3.52 | 3.5% | 3.5% | +0.0 pp | FAIL |
| 52 | `77-attachment` | `Attachment` | 0.979 | 0.71 | 1.53 | 3.7% | 4.0% | -0.3 pp | FAIL |
| 53 | `57-group-box` | `GroupBox` | 0.933 | 1.03 | 2.70 | 3.8% | 3.8% | +0.0 pp | FAIL |
| 54 | `55-dock` | `Dock` | 0.871 | 1.84 | 4.82 | 4.5% | 4.5% | +0.0 pp | FAIL |
| 55 | `64-separator` | `Separator` | 0.878 | 1.02 | 2.81 | 4.6% | 5.6% | -1.0 pp | FAIL |
| 56 | `58-layout-direction` | `LayoutDirection` | 0.872 | 1.52 | 4.01 | 4.6% | 4.6% | +0.0 pp | FAIL |
| 57 | `29-textarea` | `Textarea` | 0.948 | 1.50 | 3.85 | 4.8% | 6.8% | -2.0 pp | FAIL |
| 58 | `10-switch` | `Switch` | 0.878 | 1.33 | 3.58 | 4.9% | 5.0% | -0.1 pp | FAIL |
| 59 | `103-icon` | `Icon` | 0.859 | 1.24 | 3.32 | 4.9% | 4.9% | +0.0 pp | FAIL |
| 60 | `30-input-group` | `InputGroup` | 0.844 | 1.18 | 3.24 | 4.9% | 4.9% | +0.0 pp | FAIL |
| 61 | `36-questionnaire` | `Questionnaire` | 0.874 | 1.66 | 4.46 | 5.0% | 5.0% | +0.0 pp | FAIL |
| 62 | `28-input` | `Input` | 0.843 | 1.27 | 3.45 | 5.1% | 5.1% | +0.0 pp | FAIL |
| 63 | `13-stepper` | `Stepper` | 0.836 | 1.87 | 4.95 | 5.1% | 5.1% | +0.0 pp | FAIL |
| 64 | `83-message-scroller` | `MessageScroller` | 0.875 | 2.49 | 6.52 | 5.2% | 5.2% | +0.0 pp | FAIL |
| 65 | `59-list` | `List` | 0.870 | 2.48 | 6.34 | 5.2% | 5.2% | +0.0 pp | FAIL |
| 66 | `81-hover-card` | `HoverCard` | 0.860 | 1.35 | 3.62 | 5.3% | 5.3% | +0.0 pp | FAIL |
| 67 | `35-form` | `Form` | 0.839 | 1.55 | 4.03 | 5.4% | 5.4% | +0.0 pp | FAIL |
| 68 | `66-status-bar` | `StatusBar` | 0.827 | 1.25 | 3.45 | 5.4% | 5.4% | +0.0 pp | FAIL |
| 69 | `56-grid-layout` | `GridLayout` | 0.905 | 1.62 | 4.25 | 5.5% | 5.7% | -0.2 pp | FAIL |
| 70 | `67-table` | `Table` | 0.897 | 1.52 | 3.78 | 5.5% | 5.7% | -0.2 pp | FAIL |
| 71 | `75-alert` | `Alert` | 0.956 | 1.61 | 2.95 | 5.7% | 5.6% | +0.1 pp | FAIL |
| 72 | `65-sidebar` | `Sidebar` | 0.871 | 2.29 | 5.92 | 5.7% | 5.6% | +0.1 pp | FAIL |
| 73 | `33-editor` | `Editor` | 0.921 | 1.90 | 3.75 | 5.9% | 5.8% | +0.1 pp | FAIL |
| 74 | `107-theme-colors` | `ThemeColors` | 0.859 | 2.97 | 7.80 | 6.2% | 6.2% | +0.0 pp | FAIL |
| 75 | `68-data-table` | `DataTable` | 0.949 | 2.05 | 4.45 | 6.3% | 6.5% | -0.2 pp | FAIL |
| 76 | `60-virtual-list` | `VirtualList` | 0.903 | 1.31 | 3.42 | 7.1% | 7.1% | +0.0 pp | FAIL |
| 77 | `80-diff` | `Diff` | 0.840 | 3.00 | 6.61 | 7.3% | 7.3% | +0.0 pp | FAIL |
| 78 | `69-tabs` | `Tabs` | 0.803 | 2.13 | 5.66 | 7.7% | 8.5% | -0.8 pp | FAIL |
| 79 | `26-settings` | `Settings` | 0.789 | 3.10 | 8.37 | 7.8% | 8.6% | -0.8 pp | FAIL |
| 80 | `106-tag` | `Tag` | 0.880 | 1.76 | 3.38 | 8.0% | 6.3% | +1.7 pp | FAIL |
| 81 | `102-chart` | `Chart` | 0.916 | 2.45 | 4.25 | 9.2% | 9.4% | -0.2 pp | FAIL |
| 82 | `34-editor-diff` | `EditorDiff` | 0.742 | 4.53 | 9.30 | 11.4% | 12.9% | -1.5 pp | FAIL |
| 83 | `108-shell` | `Shell` | 0.746 | 3.64 | 9.31 | 11.5% | 11.4% | +0.1 pp | FAIL |

## Complete Dark Baseline Results

| Story | Capture | SSIM | DeltaE | MeanDiff | DiffPct | Wave-10 DiffPct | Delta | Status |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `79-dialog` | `Dialog` | 0.993 | 0.25 | 0.62 | 0.9% | 0.9% | +0.0 pp | PASS |
| `07-checkbox` | `Checkbox` | 0.995 | 0.21 | 0.53 | 1.1% | 1.1% | +0.0 pp | FAIL |
| `82-message` | `Message` | 0.994 | 0.27 | 0.62 | 1.4% | 1.3% | +0.1 pp | FAIL |
| `02-button` | `Button` | 0.981 | 0.58 | 1.31 | 1.9% | 1.8% | +0.1 pp | FAIL |
| `37-calendar` | `Calendar` | 0.948 | 1.07 | 2.65 | 3.0% | 3.0% | +0.0 pp | FAIL |
| `77-attachment` | `Attachment` | 0.975 | 0.74 | 1.50 | 3.6% | 3.9% | -0.3 pp | FAIL |
| `10-switch` | `Switch` | 0.885 | 1.52 | 3.61 | 5.0% | 5.1% | -0.1 pp | FAIL |
| `75-alert` | `Alert` | 0.961 | 1.64 | 2.88 | 5.7% | 5.3% | +0.4 pp | FAIL |
| `35-form` | `Form` | 0.816 | 2.08 | 4.93 | 5.8% | 5.8% | +0.0 pp | FAIL |
| `26-settings` | `Settings` | 0.795 | 3.17 | 7.55 | 8.1% | 9.0% | -0.9 pp | FAIL |
| `102-chart` | `Chart` | 0.903 | 3.57 | 5.11 | 11.1% | 12.2% | -1.1 pp | FAIL |
| `68-data-table` | `DataTable` | 0.527 | 9.25 | 19.99 | 19.1% | 18.9% | +0.2 pp | FAIL |

## Complete Interactive State Results

| Story | Capture | StageCrop | SSIM | DeltaE | MeanDiff | DiffPct | Status |
| --- | --- | --- | ---: | ---: | ---: | ---: | --- |
| `76-alert-dialog` | `default` | `896x299 -> 896x299` | 0.982 | 0.48 | 0.94 | 2.1% | FAIL |
| `76-alert-dialog` | `sync` | `896x302 -> 896x302` | 0.943 | 1.30 | 3.41 | 3.1% | FAIL |
| `02-button` | `pressed` | `1772x1376 (no ref)` | - | - | - | - | INFO |
| `02-button` | `loading` | `1772x1376 (no ref)` | - | - | - | - | INFO |
| `16-combobox` | `open-default` | `1772x1376 (no ref)` | - | - | - | - | INFO |
| `16-combobox` | `open-groups` | `1772x1376 (no ref)` | - | - | - | - | INFO |
| `16-combobox` | `open-footer` | `1772x1376 (no ref)` | - | - | - | - | INFO |
| `24-toolbar` | `size-menu` | `1772x1376 (no ref)` | - | - | - | - | INFO |
| `24-toolbar` | `font-open` | `1772x1376 (no ref)` | - | - | - | - | INFO |
| `70-tree` | `expanded-selected` | `1772x1376 (no ref)` | - | - | - | - | INFO |
