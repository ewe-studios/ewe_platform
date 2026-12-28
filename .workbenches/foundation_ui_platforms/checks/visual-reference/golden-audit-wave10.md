# Post-Wave-10 Golden Visual Audit Against GPUI Kit

**Recorded**: `2026-12-26 06:39 WAT (+0100)`
**Worktree**: `foundation_ui` (`foundation-ui/consolidated-parity-and-ci` at `6e0b3e73b`, uncommitted Wave 10 changes)
**Wave-8 Baseline**: `22 / 83` Light strict passes, `1 / 12` Dark strict passes (`golden-audit-wave8.md`)
**Wave-7 Baseline**: `22 / 83` Light strict passes, `1 / 12` Dark strict passes (`golden-audit-wave7.md`)

## Glossary

- **CIELAB Color Difference (`DeltaE`)**: Perceptual color distance metric between the rendered image and the golden reference.
- **Component Explorer (`Explorer`)**: Native desktop showcase binary that renders all Foundation User Interface (`UI`) panels.
- **Percentage Points (`pp`)**: Arithmetic difference between two percentage values.
- **Pixel Difference Percentage (`DiffPct`)**: Share of compared pixels whose Red-Green-Blue (`RGB`) channels differ beyond tolerance.
- **Simplified Technical English (`STE`)**: Controlled technical writing standard using short active sentences and one idea per sentence.
- **Structural Similarity Index Measure (`SSIM`)**: Luminance, contrast, and structure similarity score where `1.000` is identical.
- **User Interface (`UI`)**: Visual controls, overlays, text, and layouts presented in the application window.

## Executive Summary

The full unfiltered `desktop_visual_compare` command (`EWE_VISUAL_ENFORCE=0`) completes all `83` Light stories, `12` Dark baselines, and `10` interactive state captures.
All `105` captures complete without panics or surface errors.

Strict Light passes remain at `22 / 83` (`26.5%`), with zero newly passing stories and zero strict-pass regressions.
Strict Dark passes remain at `1 / 12` (`8.3%`), with `79-dialog` passing at `SSIM 0.993` and `DiffPct 0.9%`.
Three Light stories move from Medium into the Near-Miss bucket (`1.0%–3.0%`): `52-accordion` (`-4.2 pp`), `86-progress` (`-1.4 pp`), and `37-calendar` (`-1.2 pp`).
Other Light improvements include `10-switch` (`-0.9 pp`), `08-radio` (`-0.8 pp`), `29-textarea` (`-0.8 pp`), `59-list` (`-0.7 pp`), and `57-group-box` (`-0.5 pp`).
Small Light gains also land on `14-pagination` (`-0.2 pp`), `38-date-picker` (`-0.1 pp`), `84-notification` (`-0.1 pp`), and `17-command` (`-0.1 pp`).
Four Light stories regress in Wave 10: `64-separator` (`+1.5 pp`), `19-menu` (`+0.3 pp`), `11-slider` (`+0.1 pp`), and `82-message` (`+0.1 pp`).
In Dark mode, `37-calendar` improves by `-1.2 pp` (`4.2%` to `3.0%`) and `82-message` improves by `-0.1 pp` (`1.4%` to `1.3%`).
No Dark baseline regresses in Wave 10.

## Strict Pass Counts Across Modes

The visual gate passes when `SSIM >= 0.990` and unrounded `DiffPct < 1.00%`.

| Mode | Total | Completed | Strict Pass | Share of Completed | Wave-8 Pass | Net Delta |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Light Gallery | 83 | 83 | 22 | 26.5% | 22 | +0 |
| Dark Baseline | 12 | 12 | 1 | 8.3% | 1 | +0 |
| Interactive State | 10 | 10 | 0 | 0.0% | 0 | +0 |
| **All Modes** | **105** | **105** | **23** | **21.9%** | **23** | **+0** |

Eight interactive state captures run without Kit reference images and receive `INFO` status.
Only `97` completed captures (`83` Light, `12` Dark, `2` State) compare against golden Kit images.

## Bucketed Breakdown

### 83-Story Light Breakdown

| Bucket | Count | Share of 83 | Wave-8 | Notes |
| --- | ---: | ---: | ---: | --- |
| Strict Pass (`< 1.00%` and `SSIM >= 0.990`) | 22 | 26.5% | 22 | `89-skeleton`, `63-scrollbar`, `53-breadcrumb`, `46-clipboard`, `04-dropdown-button`, `12-rating`, `62-reveal-tab-focus`, `101-carousel`, `61-resizable`, `32-otp-input`, `51-live-region`, `16-combobox`, `18-kbd`, `23-native-menu`, `90-spinner`, `31-number-input`, `39-time-field`, `42-speech`, `54-collapsible`, `76-alert-dialog`, `79-dialog`, `87-sheet` |
| Sub-1% Low-`SSIM` (`< 1.00%`, `SSIM < 0.990`) | 0 | 0.0% | 0 | None |
| Near Miss (`1.0%–3.0%`) | 26 | 31.3% | 23 | Unrounded `DiffPct` from `1.0%` (`FAIL`) to `< 3.0%` |
| Medium (`3.0%–10.0%`) | 33 | 39.8% | 36 | `DiffPct` from `3.0%` through `10.0%` |
| High (`> 10.0%`) | 2 | 2.4% | 2 | `34-editor-diff` (`12.9%`), `108-shell` (`11.4%`) |
| **Total** | **83** | **100.0%** | **83** | **22 PASS, 61 FAIL** |

Note that `54-collapsible`, `76-alert-dialog`, `79-dialog`, and `87-sheet` round to `1.0%` while remaining below `1.00%` unrounded (`PASS`).
By contrast, `38-date-picker` (`SSIM 0.994`) and `14-pagination` (`SSIM 0.981`) round to `1.0%` while remaining at or above `1.00%` unrounded (`FAIL`).

### Newly Passing Stories Since Wave 8

None. All `22` Light strict passes and `1` Dark strict pass from Wave 8 remain passing with zero regressions.

### Dark Baseline and State Breakdown

| Mode | Total | Strict Pass (`< 1.0%`) | Near Miss (`1.0%–3.0%`) | Medium (`3.0%–10.0%`) | High (`> 10.0%`) | Info (No Ref) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Dark Baseline | 12 | 1 | 3 | 6 | 2 | 0 |
| Interactive State | 10 | 0 | 0 | 0 | 2 | 8 |

## Top 15 Remaining Highest-`DiffPct` Light Stories

| Rank | Story | SSIM | DeltaE | MeanDiff | DiffPct | Wave-8 DiffPct | Delta |
| ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | `34-editor-diff` | 0.696 | 5.10 | 10.37 | 12.9% | 12.9% | +0.0 pp |
| 2 | `108-shell` | 0.735 | 3.66 | 9.42 | 11.4% | 11.4% | +0.0 pp |
| 3 | `102-chart` | 0.904 | 3.09 | 4.99 | 9.4% | 9.4% | +0.0 pp |
| 4 | `26-settings` | 0.765 | 3.33 | 9.00 | 8.6% | 8.6% | +0.0 pp |
| 5 | `69-tabs` | 0.771 | 2.31 | 6.14 | 8.5% | 8.5% | +0.0 pp |
| 6 | `40-color-picker` | 0.992 | 0.99 | 1.35 | 7.5% | 7.5% | +0.0 pp |
| 7 | `80-diff` | 0.840 | 2.93 | 6.53 | 7.3% | 7.3% | +0.0 pp |
| 8 | `60-virtual-list` | 0.903 | 1.31 | 3.42 | 7.1% | 7.1% | +0.0 pp |
| 9 | `29-textarea` | 0.854 | 2.58 | 6.73 | 6.8% | 7.6% | -0.8 pp |
| 10 | `68-data-table` | 0.939 | 2.23 | 4.67 | 6.5% | 6.5% | +0.0 pp |
| 11 | `106-tag` | 0.880 | 1.67 | 3.13 | 6.3% | 6.3% | +0.0 pp |
| 12 | `107-theme-colors` | 0.859 | 2.97 | 7.80 | 6.2% | 6.2% | +0.0 pp |
| 13 | `33-editor` | 0.921 | 1.91 | 3.76 | 5.8% | 5.8% | +0.0 pp |
| 14 | `67-table` | 0.881 | 1.65 | 4.18 | 5.7% | 5.7% | +0.0 pp |
| 15 | `56-grid-layout` | 0.901 | 1.72 | 4.51 | 5.7% | 5.7% | +0.0 pp |

## Complete 83-Story Light Results

Rows follow pass status first and then ascend from lowest `DiffPct` to highest `DiffPct`.

| Rank | Story | Capture | SSIM | DeltaE | MeanDiff | DiffPct | Wave-8 DiffPct | Delta | Status |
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
| 19 | `54-collapsible` | `Collapsible` | 0.995 | 0.20 | 0.49 | 1.0% | 1.0% | +0.0 pp | PASS |
| 20 | `76-alert-dialog` | `AlertDialog` | 0.993 | 0.23 | 0.54 | 1.0% | 1.0% | +0.0 pp | PASS |
| 21 | `79-dialog` | `Dialog` | 0.992 | 0.25 | 0.64 | 1.0% | 1.0% | +0.0 pp | PASS |
| 22 | `87-sheet` | `Sheet` | 0.992 | 0.26 | 0.68 | 1.0% | 1.0% | +0.0 pp | PASS |
| 23 | `38-date-picker` | `DatePicker` | 0.994 | 0.19 | 0.51 | 1.0% | 1.1% | -0.1 pp | FAIL |
| 24 | `14-pagination` | `Pagination` | 0.981 | 0.33 | 0.87 | 1.0% | 1.2% | -0.2 pp | FAIL |
| 25 | `17-command` | `Command` | 0.994 | 0.22 | 0.60 | 1.1% | 1.2% | -0.1 pp | FAIL |
| 26 | `24-toolbar` | `Toolbar` | 0.986 | 0.29 | 0.77 | 1.1% | 1.1% | +0.0 pp | FAIL |
| 27 | `100-badge` | `Badge` | 0.997 | 0.25 | 0.43 | 1.2% | 1.2% | +0.0 pp | FAIL |
| 28 | `07-checkbox` | `Checkbox` | 0.995 | 0.21 | 0.55 | 1.2% | 1.2% | +0.0 pp | FAIL |
| 29 | `85-popover` | `Popover` | 0.992 | 0.26 | 0.67 | 1.2% | 1.2% | +0.0 pp | FAIL |
| 30 | `05-toggle` | `Toggle` | 0.984 | 0.33 | 0.88 | 1.2% | 1.2% | +0.0 pp | FAIL |
| 31 | `78-bubble` | `Bubble` | 0.995 | 0.26 | 0.60 | 1.3% | 1.3% | +0.0 pp | FAIL |
| 32 | `47-label` | `Label` | 0.992 | 0.27 | 0.71 | 1.3% | 1.3% | +0.0 pp | FAIL |
| 33 | `15-select` | `Select` | 0.986 | 0.32 | 0.86 | 1.3% | 1.3% | +0.0 pp | FAIL |
| 34 | `104-image` | `Image` | 0.991 | 0.31 | 0.52 | 1.6% | 1.6% | +0.0 pp | FAIL |
| 35 | `91-tooltip` | `Tooltip` | 0.982 | 0.46 | 1.20 | 1.6% | 1.6% | +0.0 pp | FAIL |
| 36 | `08-radio` | `Radio` | 0.970 | 0.46 | 1.23 | 1.7% | 2.5% | -0.8 pp | FAIL |
| 37 | `99-avatar` | `Avatar` | 0.994 | 0.34 | 0.68 | 1.8% | 1.8% | +0.0 pp | FAIL |
| 38 | `02-button` | `Button` | 0.981 | 0.54 | 1.30 | 1.8% | 1.8% | +0.0 pp | FAIL |
| 39 | `88-shimmer` | `Shimmer` | 0.989 | 0.43 | 1.08 | 1.9% | 1.9% | +0.0 pp | FAIL |
| 40 | `86-progress` | `Progress` | 0.959 | 0.73 | 1.92 | 1.9% | 3.3% | -1.4 pp | FAIL |
| 41 | `105-marker` | `Marker` | 0.981 | 0.37 | 0.99 | 2.0% | 2.0% | +0.0 pp | FAIL |
| 42 | `84-notification` | `Notification` | 0.969 | 0.62 | 1.41 | 2.1% | 2.2% | -0.1 pp | FAIL |
| 43 | `92-empty` | `Empty` | 0.968 | 0.54 | 1.44 | 2.2% | 2.2% | +0.0 pp | FAIL |
| 44 | `50-description-list` | `DescriptionList` | 0.986 | 0.59 | 1.51 | 2.3% | 2.3% | +0.0 pp | FAIL |
| 45 | `52-accordion` | `Accordion` | 0.976 | 0.60 | 1.55 | 2.3% | 6.5% | -4.2 pp | FAIL |
| 46 | `11-slider` | `Slider` | 0.956 | 0.65 | 1.73 | 2.3% | 2.2% | +0.1 pp | FAIL |
| 47 | `19-menu` | `Menu` | 0.958 | 0.67 | 1.76 | 2.9% | 2.6% | +0.3 pp | FAIL |
| 48 | `37-calendar` | `Calendar` | 0.949 | 0.96 | 2.49 | 2.9% | 4.1% | -1.2 pp | FAIL |
| 49 | `70-tree` | `Tree` | 0.909 | 1.35 | 3.52 | 3.5% | 3.5% | +0.0 pp | FAIL |
| 50 | `57-group-box` | `GroupBox` | 0.933 | 1.03 | 2.70 | 3.8% | 4.3% | -0.5 pp | FAIL |
| 51 | `77-attachment` | `Attachment` | 0.979 | 0.73 | 1.57 | 4.0% | 4.0% | +0.0 pp | FAIL |
| 52 | `55-dock` | `Dock` | 0.871 | 1.84 | 4.82 | 4.5% | 4.5% | +0.0 pp | FAIL |
| 53 | `82-message` | `Message` | 0.877 | 1.81 | 4.70 | 4.6% | 4.5% | +0.1 pp | FAIL |
| 54 | `58-layout-direction` | `LayoutDirection` | 0.872 | 1.52 | 4.01 | 4.6% | 4.6% | +0.0 pp | FAIL |
| 55 | `103-icon` | `Icon` | 0.859 | 1.24 | 3.32 | 4.9% | 4.9% | +0.0 pp | FAIL |
| 56 | `30-input-group` | `InputGroup` | 0.844 | 1.18 | 3.24 | 4.9% | 4.9% | +0.0 pp | FAIL |
| 57 | `10-switch` | `Switch` | 0.878 | 1.34 | 3.62 | 5.0% | 5.9% | -0.9 pp | FAIL |
| 58 | `36-questionnaire` | `Questionnaire` | 0.874 | 1.66 | 4.46 | 5.0% | 5.0% | +0.0 pp | FAIL |
| 59 | `28-input` | `Input` | 0.843 | 1.27 | 3.45 | 5.1% | 5.1% | +0.0 pp | FAIL |
| 60 | `13-stepper` | `Stepper` | 0.836 | 1.87 | 4.95 | 5.1% | 5.1% | +0.0 pp | FAIL |
| 61 | `83-message-scroller` | `MessageScroller` | 0.875 | 2.49 | 6.52 | 5.2% | 5.2% | +0.0 pp | FAIL |
| 62 | `59-list` | `List` | 0.863 | 2.49 | 6.40 | 5.2% | 5.9% | -0.7 pp | FAIL |
| 63 | `81-hover-card` | `HoverCard` | 0.860 | 1.35 | 3.62 | 5.3% | 5.3% | +0.0 pp | FAIL |
| 64 | `35-form` | `Form` | 0.839 | 1.55 | 4.04 | 5.4% | 5.4% | +0.0 pp | FAIL |
| 65 | `66-status-bar` | `StatusBar` | 0.827 | 1.25 | 3.44 | 5.4% | 5.4% | +0.0 pp | FAIL |
| 66 | `75-alert` | `Alert` | 0.956 | 1.53 | 2.90 | 5.6% | 5.6% | +0.0 pp | FAIL |
| 67 | `65-sidebar` | `Sidebar` | 0.871 | 2.28 | 5.90 | 5.6% | 5.6% | +0.0 pp | FAIL |
| 68 | `64-separator` | `Separator` | 0.809 | 1.55 | 4.25 | 5.6% | 4.1% | +1.5 pp | FAIL |
| 69 | `56-grid-layout` | `GridLayout` | 0.901 | 1.72 | 4.51 | 5.7% | 5.7% | +0.0 pp | FAIL |
| 70 | `67-table` | `Table` | 0.881 | 1.65 | 4.18 | 5.7% | 5.7% | +0.0 pp | FAIL |
| 71 | `33-editor` | `Editor` | 0.921 | 1.91 | 3.76 | 5.8% | 5.8% | +0.0 pp | FAIL |
| 72 | `107-theme-colors` | `ThemeColors` | 0.859 | 2.97 | 7.80 | 6.2% | 6.2% | +0.0 pp | FAIL |
| 73 | `106-tag` | `Tag` | 0.880 | 1.67 | 3.13 | 6.3% | 6.3% | +0.0 pp | FAIL |
| 74 | `68-data-table` | `DataTable` | 0.939 | 2.23 | 4.67 | 6.5% | 6.5% | +0.0 pp | FAIL |
| 75 | `29-textarea` | `Textarea` | 0.854 | 2.58 | 6.73 | 6.8% | 7.6% | -0.8 pp | FAIL |
| 76 | `60-virtual-list` | `VirtualList` | 0.903 | 1.31 | 3.42 | 7.1% | 7.1% | +0.0 pp | FAIL |
| 77 | `80-diff` | `Diff` | 0.840 | 2.93 | 6.53 | 7.3% | 7.3% | +0.0 pp | FAIL |
| 78 | `40-color-picker` | `ColorPicker` | 0.992 | 0.99 | 1.35 | 7.5% | 7.5% | +0.0 pp | FAIL |
| 79 | `69-tabs` | `Tabs` | 0.771 | 2.31 | 6.14 | 8.5% | 8.5% | +0.0 pp | FAIL |
| 80 | `26-settings` | `Settings` | 0.765 | 3.33 | 9.00 | 8.6% | 8.6% | +0.0 pp | FAIL |
| 81 | `102-chart` | `Chart` | 0.904 | 3.09 | 4.99 | 9.4% | 9.4% | +0.0 pp | FAIL |
| 82 | `108-shell` | `Shell` | 0.735 | 3.66 | 9.42 | 11.4% | 11.4% | +0.0 pp | FAIL |
| 83 | `34-editor-diff` | `EditorDiff` | 0.696 | 5.10 | 10.37 | 12.9% | 12.9% | +0.0 pp | FAIL |

## Complete Dark Baseline Results

| Story | Capture | SSIM | DeltaE | MeanDiff | DiffPct | Wave-8 DiffPct | Delta | Status |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `79-dialog` | `Dialog` | 0.993 | 0.25 | 0.62 | 0.9% | 0.9% | +0.0 pp | PASS |
| `07-checkbox` | `Checkbox` | 0.995 | 0.21 | 0.53 | 1.1% | 1.1% | +0.0 pp | FAIL |
| `82-message` | `Message` | 0.995 | 0.25 | 0.57 | 1.3% | 1.4% | -0.1 pp | FAIL |
| `02-button` | `Button` | 0.981 | 0.57 | 1.30 | 1.8% | 1.8% | +0.0 pp | FAIL |
| `37-calendar` | `Calendar` | 0.948 | 1.07 | 2.65 | 3.0% | 4.2% | -1.2 pp | FAIL |
| `77-attachment` | `Attachment` | 0.975 | 0.75 | 1.54 | 3.9% | 3.9% | +0.0 pp | FAIL |
| `10-switch` | `Switch` | 0.884 | 1.53 | 3.62 | 5.1% | 5.1% | +0.0 pp | FAIL |
| `75-alert` | `Alert` | 0.961 | 1.57 | 2.81 | 5.3% | 5.3% | +0.0 pp | FAIL |
| `35-form` | `Form` | 0.816 | 2.09 | 4.93 | 5.8% | 5.8% | +0.0 pp | FAIL |
| `26-settings` | `Settings` | 0.771 | 3.48 | 8.28 | 9.0% | 9.0% | +0.0 pp | FAIL |
| `102-chart` | `Chart` | 0.892 | 4.17 | 5.83 | 12.2% | 12.2% | +0.0 pp | FAIL |
| `68-data-table` | `DataTable` | 0.525 | 9.16 | 19.89 | 18.9% | 18.9% | +0.0 pp | FAIL |

## Complete Interactive State Results

| Story | Capture | StageCrop | SSIM | DeltaE | MeanDiff | DiffPct | Status |
| --- | --- | --- | ---: | ---: | ---: | ---: | --- |
| `76-alert-dialog` | `default` | `1772x1376 -> 2000x1553` | 0.852 | 5.80 | 16.08 | 91.0% | FAIL |
| `76-alert-dialog` | `sync` | `1456x1356 -> 1456x1356` | 0.806 | 4.13 | 11.12 | 28.6% | FAIL |
| `02-button` | `pressed` | `1772x1376 (no ref)` | - | - | - | - | INFO |
| `02-button` | `loading` | `1772x1376 (no ref)` | - | - | - | - | INFO |
| `16-combobox` | `open-default` | `1772x1376 (no ref)` | - | - | - | - | INFO |
| `16-combobox` | `open-groups` | `1772x1376 (no ref)` | - | - | - | - | INFO |
| `16-combobox` | `open-footer` | `1772x1376 (no ref)` | - | - | - | - | INFO |
| `24-toolbar` | `size-menu` | `1772x1376 (no ref)` | - | - | - | - | INFO |
| `24-toolbar` | `font-open` | `1772x1376 (no ref)` | - | - | - | - | INFO |
| `70-tree` | `expanded-selected` | `1772x1376 (no ref)` | - | - | - | - | INFO |
