# Post-Wave-5 Golden Visual Audit Against GPUI Kit

**Recorded**: `2026-12-26 03:30 CET (+0100)`
**Worktree**: `foundation_ui` (`foundation-ui/consolidated-parity-and-ci` at `0a61de2d6`, uncommitted Wave 5 changes)
**Wave-4 Baseline**: `15 / 83` Light strict passes, `0 / 12` Dark strict passes (`golden-audit-wave4.md`)
**Wave-1 Baseline**: `8 / 84` Light strict passes (`golden-audit-wave1.md`)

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

Strict Light passes rise from `15 / 83` (`18.1%`) in Wave 4 to `18 / 83` (`21.7%`) in Wave 5.
Three stories gain strict pass status with zero regressions: `32-otp-input`, `31-number-input`, and `39-time-field`.
High-difference Light stories (`> 10.0%`) drop from `5` in Wave 4 to `2` in Wave 5.
Strict Dark passes stay at `0 / 12`, while `102-chart` drops by `15.2 pp` and `79-dialog` reaches `SSIM 0.990` at `1.1%`.

## Strict Pass Counts Across Modes

The visual gate passes when `SSIM >= 0.990` and unrounded `DiffPct < 1.00%`.

| Mode | Total | Completed | Strict Pass | Share of Completed | Wave-4 Pass | Net Delta |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Light Gallery | 83 | 83 | 18 | 21.7% | 15 | +3 |
| Dark Baseline | 12 | 12 | 0 | 0.0% | 0 | 0 |
| Interactive State | 10 | 10 | 0 | 0.0% | 0 | 0 |
| **All Modes** | **105** | **105** | **18** | **17.1%** | **15** | **+3** |

Eight interactive state captures run without Kit reference images and receive `INFO` status.
Only `97` completed captures (`83` Light, `12` Dark, `2` State) compare against golden Kit images.

## Bucketed Breakdown

### 83-Story Light Breakdown

| Bucket | Count | Share of 83 | Wave-4 | Notes |
| --- | ---: | ---: | ---: | --- |
| Strict Pass (`< 1.00%` and `SSIM >= 0.990`) | 18 | 21.7% | 15 | `89-skeleton`, `63-scrollbar`, `46-clipboard`, `04-dropdown-button`, `53-breadcrumb`, `12-rating`, `101-carousel`, `32-otp-input`, `51-live-region`, `16-combobox`, `18-kbd`, `23-native-menu`, `31-number-input`, `90-spinner`, `39-time-field`, `42-speech`, `54-collapsible`, `76-alert-dialog` |
| Sub-1% Low-`SSIM` (`< 1.00%`, `SSIM < 0.990`) | 2 | 2.4% | 2 | `61-resizable` (`0.7%`, `SSIM 0.986`), `62-reveal-tab-focus` (`0.8%`, `SSIM 0.984`) |
| Near Miss (`1.0%–3.0%`) | 18 | 21.7% | 20 | Unrounded `DiffPct` from `1.0%` (`FAIL`) to `< 3.0%` |
| Medium (`3.0%–10.0%`) | 43 | 51.8% | 41 | `DiffPct` from `3.0%` through `10.0%` |
| High (`> 10.0%`) | 2 | 2.4% | 5 | `34-editor-diff` (`13.4%`), `108-shell` (`12.7%`) |
| **Total** | **83** | **100.0%** | **83** | **18 PASS, 65 FAIL** |

Note that `54-collapsible` and `76-alert-dialog` both round to `1.0%` at one decimal place while remaining below `1.00%` unrounded.

### Newly Passing Light Stories Since Wave 4

| Story | Wave-5 SSIM | Wave-5 DeltaE | Wave-5 DiffPct | Wave-4 DiffPct | Delta |
| --- | ---: | ---: | ---: | ---: | ---: |
| `32-otp-input` | 0.993 | 0.20 | 0.7% | 1.3% | -0.6 pp |
| `31-number-input` | 0.992 | 0.22 | 0.8% | 1.6% | -0.8 pp |
| `39-time-field` | 0.993 | 0.20 | 0.9% | 2.4% | -1.5 pp |

### Dark Baseline and State Breakdown

| Mode | Total | Strict Pass (`< 1.0%`) | Near Miss (`1.0%–3.0%`) | Medium (`3.0%–10.0%`) | High (`> 10.0%`) | Info (No Ref) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Dark Baseline | 12 | 0 | 3 | 7 | 2 | 0 |
| Interactive State | 10 | 0 | 0 | 0 | 2 | 8 |

## Top 15 Remaining Highest-`DiffPct` Light Stories

| Rank | Story | SSIM | DeltaE | MeanDiff | DiffPct | Wave-4 DiffPct | Delta |
| ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | `34-editor-diff` | 0.700 | 5.01 | 10.33 | 13.4% | 12.8% | +0.6 pp |
| 2 | `108-shell` | 0.684 | 4.22 | 10.96 | 12.7% | 15.7% | -3.0 pp |
| 3 | `26-settings` | 0.741 | 3.58 | 9.68 | 9.6% | 9.6% | +0.0 pp |
| 4 | `67-table` | 0.740 | 2.82 | 7.24 | 9.5% | 9.5% | +0.0 pp |
| 5 | `75-alert` | 0.773 | 3.18 | 6.94 | 9.5% | 9.5% | +0.0 pp |
| 6 | `102-chart` | 0.901 | 3.08 | 5.01 | 9.4% | 28.4% | -19.0 pp |
| 7 | `69-tabs` | 0.765 | 2.54 | 6.73 | 8.8% | 8.8% | +0.0 pp |
| 8 | `50-description-list` | 0.744 | 4.34 | 11.37 | 8.7% | 8.7% | +0.0 pp |
| 9 | `29-textarea` | 0.761 | 4.42 | 11.59 | 8.6% | 8.6% | +0.0 pp |
| 10 | `65-sidebar` | 0.784 | 3.08 | 8.03 | 8.5% | 8.5% | +0.0 pp |
| 11 | `40-color-picker` | 0.992 | 0.99 | 1.35 | 7.5% | 7.5% | +0.0 pp |
| 12 | `80-diff` | 0.833 | 2.97 | 6.71 | 7.4% | 14.5% | -7.1 pp |
| 13 | `60-virtual-list` | 0.898 | 1.36 | 3.55 | 7.3% | 20.9% | -13.6 pp |
| 14 | `56-grid-layout` | 0.847 | 2.58 | 6.84 | 7.1% | 7.1% | +0.0 pp |
| 15 | `66-status-bar` | 0.745 | 1.93 | 5.38 | 6.8% | 6.8% | +0.0 pp |

## Complete 83-Story Light Results

Rows are ordered by pass status first and then from lowest `DiffPct` to highest `DiffPct`.

| Rank | Story | Capture | SSIM | DeltaE | MeanDiff | DiffPct | Wave-4 DiffPct | Delta | Status |
| ---: | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | `89-skeleton` | `Skeleton` | 0.998 | 0.11 | 0.30 | 0.3% | 0.3% | +0.0 pp | PASS |
| 2 | `63-scrollbar` | `Scrollbar` | 0.995 | 0.15 | 0.38 | 0.4% | 0.4% | +0.0 pp | PASS |
| 3 | `46-clipboard` | `Clipboard` | 0.996 | 0.14 | 0.36 | 0.5% | 0.5% | +0.0 pp | PASS |
| 4 | `04-dropdown-button` | `DropdownButton` | 0.994 | 0.16 | 0.42 | 0.5% | 0.5% | +0.0 pp | PASS |
| 5 | `53-breadcrumb` | `Breadcrumb` | 0.997 | 0.11 | 0.29 | 0.6% | 0.6% | +0.0 pp | PASS |
| 6 | `12-rating` | `Rating` | 0.996 | 0.14 | 0.31 | 0.6% | 0.6% | +0.0 pp | PASS |
| 7 | `101-carousel` | `Carousel` | 0.994 | 0.15 | 0.39 | 0.6% | 0.6% | +0.0 pp | PASS |
| 8 | `32-otp-input` | `OtpInput` | 0.993 | 0.20 | 0.53 | 0.7% | 1.3% | -0.6 pp | PASS |
| 9 | `51-live-region` | `LiveRegion` | 0.991 | 0.19 | 0.51 | 0.7% | 0.7% | +0.0 pp | PASS |
| 10 | `16-combobox` | `Combobox` | 0.995 | 0.15 | 0.41 | 0.8% | 0.8% | +0.0 pp | PASS |
| 11 | `18-kbd` | `Kbd` | 0.995 | 0.14 | 0.39 | 0.8% | 0.8% | +0.0 pp | PASS |
| 12 | `23-native-menu` | `NativeMenu` | 0.993 | 0.19 | 0.51 | 0.8% | 0.8% | +0.0 pp | PASS |
| 13 | `31-number-input` | `NumberInput` | 0.992 | 0.22 | 0.62 | 0.8% | 1.6% | -0.8 pp | PASS |
| 14 | `90-spinner` | `Spinner` | 0.992 | 0.22 | 0.57 | 0.8% | 0.8% | +0.0 pp | PASS |
| 15 | `39-time-field` | `TimeField` | 0.993 | 0.20 | 0.52 | 0.9% | 2.4% | -1.5 pp | PASS |
| 16 | `42-speech` | `Speech` | 0.993 | 0.18 | 0.50 | 0.9% | 0.9% | +0.0 pp | PASS |
| 17 | `54-collapsible` | `Collapsible` | 0.995 | 0.20 | 0.49 | 1.0% | 1.0% | +0.0 pp | PASS |
| 18 | `76-alert-dialog` | `AlertDialog` | 0.993 | 0.23 | 0.54 | 1.0% | 1.0% | +0.0 pp | PASS |
| 19 | `61-resizable` | `Resizable` | 0.986 | 0.17 | 0.45 | 0.7% | 0.9% | -0.2 pp | FAIL |
| 20 | `62-reveal-tab-focus` | `RevealTabFocus` | 0.984 | 0.23 | 0.63 | 0.8% | 0.8% | +0.0 pp | FAIL |
| 21 | `79-dialog` | `Dialog` | 0.990 | 0.29 | 0.76 | 1.1% | 1.3% | -0.2 pp | FAIL |
| 22 | `24-toolbar` | `Toolbar` | 0.985 | 0.29 | 0.77 | 1.1% | 1.1% | +0.0 pp | FAIL |
| 23 | `07-checkbox` | `Checkbox` | 0.994 | 0.24 | 0.62 | 1.2% | 1.2% | +0.0 pp | FAIL |
| 24 | `17-command` | `Command` | 0.990 | 0.27 | 0.73 | 1.2% | 1.2% | +0.0 pp | FAIL |
| 25 | `38-date-picker` | `DatePicker` | 0.989 | 0.29 | 0.76 | 1.2% | 2.2% | -1.0 pp | FAIL |
| 26 | `100-badge` | `Badge` | 0.995 | 0.28 | 0.51 | 1.3% | 1.3% | +0.0 pp | FAIL |
| 27 | `87-sheet` | `Sheet` | 0.979 | 0.49 | 1.28 | 1.3% | 1.5% | -0.2 pp | FAIL |
| 28 | `78-bubble` | `Bubble` | 0.995 | 0.28 | 0.62 | 1.4% | 1.4% | +0.0 pp | FAIL |
| 29 | `15-select` | `Select` | 0.986 | 0.33 | 0.86 | 1.4% | 1.6% | -0.2 pp | FAIL |
| 30 | `85-popover` | `Popover` | 0.983 | 0.44 | 1.15 | 1.5% | 2.2% | -0.7 pp | FAIL |
| 31 | `104-image` | `Image` | 0.991 | 0.31 | 0.52 | 1.6% | 3.1% | -1.5 pp | FAIL |
| 32 | `91-tooltip` | `Tooltip` | 0.982 | 0.48 | 1.25 | 1.7% | 1.7% | +0.0 pp | FAIL |
| 33 | `88-shimmer` | `Shimmer` | 0.989 | 0.43 | 1.08 | 1.9% | 1.9% | +0.0 pp | FAIL |
| 34 | `99-avatar` | `Avatar` | 0.992 | 0.38 | 0.78 | 2.0% | 2.0% | +0.0 pp | FAIL |
| 35 | `84-notification` | `Notification` | 0.970 | 0.63 | 1.42 | 2.1% | 2.4% | -0.3 pp | FAIL |
| 36 | `47-label` | `Label` | 0.965 | 0.86 | 2.24 | 2.1% | 2.1% | +0.0 pp | FAIL |
| 37 | `19-menu` | `Menu` | 0.966 | 0.60 | 1.56 | 2.7% | 2.6% | +0.1 pp | FAIL |
| 38 | `02-button` | `Button` | 0.952 | 0.98 | 2.43 | 2.7% | 2.7% | +0.0 pp | FAIL |
| 39 | `37-calendar` | `Calendar` | 0.941 | 1.06 | 2.74 | 3.1% | 3.2% | -0.1 pp | FAIL |
| 40 | `105-marker` | `Marker` | 0.936 | 0.64 | 1.72 | 3.2% | 3.3% | -0.1 pp | FAIL |
| 41 | `14-pagination` | `Pagination` | 0.904 | 0.68 | 1.83 | 3.2% | 3.2% | +0.0 pp | FAIL |
| 42 | `08-radio` | `Radio` | 0.899 | 1.09 | 2.93 | 3.4% | 3.0% | +0.4 pp | FAIL |
| 43 | `05-toggle` | `Toggle` | 0.893 | 0.88 | 2.34 | 3.5% | 3.5% | +0.0 pp | FAIL |
| 44 | `70-tree` | `Tree` | 0.901 | 1.36 | 3.54 | 3.6% | 3.6% | +0.0 pp | FAIL |
| 45 | `57-group-box` | `GroupBox` | 0.934 | 1.07 | 2.80 | 3.8% | 3.8% | +0.0 pp | FAIL |
| 46 | `52-accordion` | `Accordion` | 0.915 | 1.13 | 2.95 | 4.0% | 4.0% | +0.0 pp | FAIL |
| 47 | `77-attachment` | `Attachment` | 0.978 | 0.75 | 1.63 | 4.1% | 4.1% | +0.0 pp | FAIL |
| 48 | `92-empty` | `Empty` | 0.886 | 1.34 | 3.62 | 4.3% | 4.3% | +0.0 pp | FAIL |
| 49 | `86-progress` | `Progress` | 0.869 | 1.41 | 3.76 | 4.4% | 4.4% | +0.0 pp | FAIL |
| 50 | `55-dock` | `Dock` | 0.871 | 1.84 | 4.82 | 4.5% | 4.5% | +0.0 pp | FAIL |
| 51 | `82-message` | `Message` | 0.878 | 1.74 | 4.55 | 4.6% | 4.6% | +0.0 pp | FAIL |
| 52 | `58-layout-direction` | `LayoutDirection` | 0.872 | 1.52 | 4.01 | 4.6% | 4.7% | -0.1 pp | FAIL |
| 53 | `103-icon` | `Icon` | 0.859 | 1.24 | 3.32 | 4.9% | 4.9% | +0.0 pp | FAIL |
| 54 | `30-input-group` | `InputGroup` | 0.844 | 1.18 | 3.24 | 4.9% | 4.9% | +0.0 pp | FAIL |
| 55 | `36-questionnaire` | `Questionnaire` | 0.873 | 1.68 | 4.49 | 5.1% | 5.1% | +0.0 pp | FAIL |
| 56 | `28-input` | `Input` | 0.843 | 1.27 | 3.45 | 5.1% | 5.1% | +0.0 pp | FAIL |
| 57 | `13-stepper` | `Stepper` | 0.835 | 1.87 | 4.95 | 5.1% | 5.1% | +0.0 pp | FAIL |
| 58 | `83-message-scroller` | `MessageScroller` | 0.875 | 2.49 | 6.53 | 5.2% | 5.2% | +0.0 pp | FAIL |
| 59 | `81-hover-card` | `HoverCard` | 0.860 | 1.34 | 3.61 | 5.3% | 5.3% | +0.0 pp | FAIL |
| 60 | `35-form` | `Form` | 0.839 | 1.58 | 4.13 | 5.4% | 5.4% | +0.0 pp | FAIL |
| 61 | `33-editor` | `Editor` | 0.921 | 1.91 | 3.76 | 5.8% | 9.8% | -4.0 pp | FAIL |
| 62 | `10-switch` | `Switch` | 0.823 | 1.87 | 5.05 | 5.9% | 5.9% | +0.0 pp | FAIL |
| 63 | `59-list` | `List` | 0.841 | 2.72 | 6.99 | 6.0% | 6.0% | +0.0 pp | FAIL |
| 64 | `11-slider` | `Slider` | 0.832 | 2.21 | 5.82 | 6.0% | 6.0% | +0.0 pp | FAIL |
| 65 | `64-separator` | `Separator` | 0.799 | 1.58 | 4.32 | 6.0% | 6.0% | +0.0 pp | FAIL |
| 66 | `68-data-table` | `DataTable` | 0.952 | 2.01 | 4.28 | 6.1% | 6.1% | +0.0 pp | FAIL |
| 67 | `107-theme-colors` | `ThemeColors` | 0.855 | 3.00 | 7.89 | 6.3% | 6.3% | +0.0 pp | FAIL |
| 68 | `106-tag` | `Tag` | 0.879 | 1.69 | 3.19 | 6.4% | 6.4% | +0.0 pp | FAIL |
| 69 | `66-status-bar` | `StatusBar` | 0.745 | 1.93 | 5.38 | 6.8% | 6.8% | +0.0 pp | FAIL |
| 70 | `56-grid-layout` | `GridLayout` | 0.847 | 2.58 | 6.84 | 7.1% | 7.1% | +0.0 pp | FAIL |
| 71 | `60-virtual-list` | `VirtualList` | 0.898 | 1.36 | 3.55 | 7.3% | 20.9% | -13.6 pp | FAIL |
| 72 | `80-diff` | `Diff` | 0.833 | 2.97 | 6.71 | 7.4% | 14.5% | -7.1 pp | FAIL |
| 73 | `40-color-picker` | `ColorPicker` | 0.992 | 0.99 | 1.35 | 7.5% | 7.5% | +0.0 pp | FAIL |
| 74 | `65-sidebar` | `Sidebar` | 0.784 | 3.08 | 8.03 | 8.5% | 8.5% | +0.0 pp | FAIL |
| 75 | `29-textarea` | `Textarea` | 0.761 | 4.42 | 11.59 | 8.6% | 8.6% | +0.0 pp | FAIL |
| 76 | `50-description-list` | `DescriptionList` | 0.744 | 4.34 | 11.37 | 8.7% | 8.7% | +0.0 pp | FAIL |
| 77 | `69-tabs` | `Tabs` | 0.765 | 2.54 | 6.73 | 8.8% | 8.8% | +0.0 pp | FAIL |
| 78 | `102-chart` | `Chart` | 0.901 | 3.08 | 5.01 | 9.4% | 28.4% | -19.0 pp | FAIL |
| 79 | `75-alert` | `Alert` | 0.773 | 3.18 | 6.94 | 9.5% | 9.5% | +0.0 pp | FAIL |
| 80 | `67-table` | `Table` | 0.740 | 2.82 | 7.24 | 9.5% | 9.5% | +0.0 pp | FAIL |
| 81 | `26-settings` | `Settings` | 0.741 | 3.58 | 9.68 | 9.6% | 9.6% | +0.0 pp | FAIL |
| 82 | `108-shell` | `Shell` | 0.684 | 4.22 | 10.96 | 12.7% | 15.7% | -3.0 pp | FAIL |
| 83 | `34-editor-diff` | `EditorDiff` | 0.700 | 5.01 | 10.33 | 13.4% | 12.8% | +0.6 pp | FAIL |

## Complete Dark Baseline Results

| Story | Capture | SSIM | DeltaE | MeanDiff | DiffPct | Wave-4 DiffPct | Delta | Status |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `79-dialog` | `Dialog` | 0.990 | 0.32 | 0.79 | 1.1% | 1.4% | -0.3 pp | FAIL |
| `07-checkbox` | `Checkbox` | 0.993 | 0.29 | 0.73 | 1.4% | 1.4% | +0.0 pp | FAIL |
| `02-button` | `Button` | 0.952 | 1.07 | 2.52 | 2.8% | 2.8% | +0.0 pp | FAIL |
| `37-calendar` | `Calendar` | 0.939 | 1.22 | 3.03 | 3.3% | 3.4% | -0.1 pp | FAIL |
| `77-attachment` | `Attachment` | 0.976 | 0.78 | 1.62 | 4.0% | 4.0% | +0.0 pp | FAIL |
| `35-form` | `Form` | 0.835 | 2.11 | 4.97 | 5.8% | 7.0% | -1.2 pp | FAIL |
| `10-switch` | `Switch` | 0.836 | 2.20 | 5.19 | 6.1% | 6.1% | +0.0 pp | FAIL |
| `82-message` | `Message` | 0.871 | 2.05 | 4.86 | 6.7% | 6.7% | +0.0 pp | FAIL |
| `26-settings` | `Settings` | 0.747 | 3.76 | 8.93 | 9.2% | 9.9% | -0.7 pp | FAIL |
| `75-alert` | `Alert` | 0.773 | 3.84 | 7.29 | 9.4% | 9.3% | +0.1 pp | FAIL |
| `102-chart` | `Chart` | 0.889 | 4.17 | 5.86 | 12.2% | 27.4% | -15.2 pp | FAIL |
| `68-data-table` | `DataTable` | 0.529 | 9.12 | 19.79 | 18.8% | 19.0% | -0.2 pp | FAIL |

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
