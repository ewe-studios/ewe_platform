# Post-Wave-4 Golden Visual Audit Against GPUI Kit

**Recorded**: `2026-12-26 03:02 CET (+0100)`
**Worktree**: `foundation_ui` (`foundation-ui/consolidated-parity-and-ci` at `abc7548f0`, uncommitted Wave 4 changes)
**Wave-1 Baseline**: `8 / 84` strict passes (`golden-audit-wave1.md`)
**Pre-Wave-1 Baseline**: `7 / 84` strict passes (`golden-audit.md`)

## Glossary

- **CIELAB Color Difference (`DeltaE`)**: Perceptual color distance metric between the rendered image and the golden reference.
- **Component Explorer (`Explorer`)**: Native desktop showcase binary that renders all Foundation User Interface (`UI`) panels.
- **Percentage Points (`pp`)**: Arithmetic difference between two percentage values.
- **Pixel Difference Percentage (`DiffPct`)**: Share of compared pixels whose Red-Green-Blue (`RGB`) channels differ beyond tolerance.
- **Simplified Technical English (`STE`)**: Controlled technical writing standard using short active sentences and one idea per sentence.
- **Structural Similarity Index Measure (`SSIM`)**: Luminance, contrast, and structure similarity score where `1.000` is identical.
- **User Interface (`UI`)**: Visual controls, overlays, text, and layouts presented in the application window.

## Executive Summary

The unfiltered `desktop_visual_compare` command (`EWE_VISUAL_ENFORCE=0`) stops on `98-welcome` because the desktop sidebar excludes `Welcome` and rejects `gallery-side-Welcome`.
A filtered run executes all `83` openable Light stories, all `12` Dark baselines, and all `10` interactive state captures.
All `105` captures complete without panics or surface errors.

Strict Light passes rise from `8 / 84` (`9.5%`) in Wave 1 to `15 / 84` (`17.9%`, or `15 / 83` completed).
Seven stories gain strict pass status with zero regressions: `89-skeleton`, `63-scrollbar`, `12-rating`, `51-live-region`, `23-native-menu`, `90-spinner`, `42-speech`.
High-difference stories (`> 10.0%`) drop from `19` in Wave 1 to `5` in Wave 4.
Both previous blockers (`77-attachment` and `55-dock`) now render cleanly.

## Strict Pass Counts Across Modes

The visual gate passes when `SSIM >= 0.990` and unrounded `DiffPct < 1.00%`.

| Mode | Total | Completed | Strict Pass | Share of Total | Wave-1 Pass | Net Delta |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Light Gallery | 84 | 83 | 15 | 17.9% | 8 | +7 |
| Dark Baseline | 12 | 12 | 0 | 0.0% | 0 | 0 |
| Interactive State | 10 | 10 | 0 | 0.0% | 0 | 0 |
| **All Modes** | **106** | **105** | **15** | **14.2%** | **8** | **+7** |

Eight interactive state captures run without Kit reference images and receive `INFO` status.
Only `97` completed captures (`83` Light, `12` Dark, `2` State) compare against golden Kit images.

## Bucketed Breakdown

### 84-Story Light Breakdown

| Bucket | Count | Share of 84 | Wave-1 | Notes |
| --- | ---: | ---: | ---: | --- |
| Strict Pass (`< 1.00%` and `SSIM >= 0.990`) | 15 | 17.9% | 8 | `89-skeleton`, `63-scrollbar`, `46-clipboard`, `04-dropdown-button`, `53-breadcrumb`, `12-rating`, `101-carousel`, `51-live-region`, `16-combobox`, `18-kbd`, `23-native-menu`, `90-spinner`, `42-speech`, `54-collapsible`, `76-alert-dialog` |
| Sub-1% Low-`SSIM` (`< 1.00%`, `SSIM < 0.990`) | 2 | 2.4% | 0 | `62-reveal-tab-focus` (`0.8%`, `SSIM 0.984`), `61-resizable` (`0.9%`, `SSIM 0.975`) |
| Near Miss (`1.0%–3.0%`) | 20 | 23.8% | 15 | Unrounded `DiffPct` from `1.0%` (`FAIL`) to `< 3.0%` |
| Medium (`3.0%–10.0%`) | 41 | 48.8% | 40 | `DiffPct` from `3.0%` through `10.0%` |
| High (`> 10.0%`) | 5 | 6.0% | 19 | `102-chart` (`28.4%`), `60-virtual-list` (`20.9%`), `108-shell` (`15.7%`), `80-diff` (`14.5%`), `34-editor-diff` (`12.8%`) |
| Excluded / Blocked | 1 | 1.2% | 2 | `98-welcome` (excluded from desktop sidebar) |
| **Total** | **84** | **100.0%** | **84** | **15 PASS, 68 FAIL, 1 Excluded** |

Note that `54-collapsible` and `76-alert-dialog` both round to `1.0%` at one decimal place while remaining below `1.00%` unrounded.

### Newly Passing Light Stories Since Wave 1

| Story | Wave-4 SSIM | Wave-4 DeltaE | Wave-4 DiffPct | Wave-1 DiffPct | Delta |
| --- | ---: | ---: | ---: | ---: | ---: |
| `89-skeleton` | 0.998 | 0.11 | 0.3% | 1.7% | -1.4 pp |
| `63-scrollbar` | 0.995 | 0.15 | 0.4% | 69.2% | -68.8 pp |
| `12-rating` | 0.996 | 0.16 | 0.6% | 2.5% | -1.9 pp |
| `51-live-region` | 0.991 | 0.19 | 0.7% | 1.7% | -1.0 pp |
| `23-native-menu` | 0.993 | 0.19 | 0.8% | 1.3% | -0.5 pp |
| `90-spinner` | 0.992 | 0.22 | 0.8% | 4.6% | -3.8 pp |
| `42-speech` | 0.993 | 0.18 | 0.9% | 2.9% | -2.0 pp |

### Dark Baseline and State Breakdown

| Mode | Total | Strict Pass (`< 1.0%`) | Near Miss (`1.0%–3.0%`) | Medium (`3.0%–10.0%`) | High (`> 10.0%`) | Info (No Ref) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Dark Baseline | 12 | 0 | 3 | 7 | 2 | 0 |
| Interactive State | 10 | 0 | 0 | 0 | 2 | 8 |

## Top 15 Remaining Highest-`DiffPct` Light Stories

| Rank | Story | SSIM | DeltaE | MeanDiff | DiffPct | Wave-1 DiffPct | Delta |
| ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | `102-chart` | 0.622 | 8.43 | 14.21 | 28.4% | 23.3% | +5.1 pp |
| 2 | `60-virtual-list` | 0.611 | 3.74 | 10.29 | 20.9% | 69.9% | -49.0 pp |
| 3 | `108-shell` | 0.555 | 5.16 | 13.56 | 15.7% | 15.0% | +0.7 pp |
| 4 | `80-diff` | 0.712 | 4.70 | 9.99 | 14.5% | 9.4% | +5.1 pp |
| 5 | `34-editor-diff` | 0.687 | 5.07 | 10.47 | 12.8% | 15.7% | -2.9 pp |
| 6 | `33-editor` | 0.728 | 4.69 | 9.51 | 9.8% | 6.3% | +3.5 pp |
| 7 | `26-settings` | 0.741 | 3.58 | 9.68 | 9.6% | 9.4% | +0.2 pp |
| 8 | `67-table` | 0.740 | 2.82 | 7.24 | 9.5% | 10.7% | -1.2 pp |
| 9 | `75-alert` | 0.773 | 3.18 | 6.94 | 9.5% | 5.6% | +3.9 pp |
| 10 | `69-tabs` | 0.765 | 2.54 | 6.73 | 8.8% | 56.4% | -47.6 pp |
| 11 | `50-description-list` | 0.744 | 4.34 | 11.37 | 8.7% | 8.7% | +0.0 pp |
| 12 | `29-textarea` | 0.761 | 4.42 | 11.59 | 8.6% | 10.2% | -1.6 pp |
| 13 | `65-sidebar` | 0.784 | 3.08 | 8.03 | 8.5% | 19.3% | -10.8 pp |
| 14 | `40-color-picker` | 0.992 | 0.99 | 1.35 | 7.5% | 7.5% | +0.0 pp |
| 15 | `56-grid-layout` | 0.847 | 2.58 | 6.84 | 7.1% | 9.8% | -2.7 pp |

## Complete 84-Story Light Results

Rows are ordered from lowest `DiffPct` to highest `DiffPct`.

| Rank | Story | Capture | SSIM | DeltaE | MeanDiff | DiffPct | Wave-1 DiffPct | Delta | Status |
| ---: | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | `89-skeleton` | `Skeleton` | 0.998 | 0.11 | 0.30 | 0.3% | 1.7% | -1.4 pp | PASS |
| 2 | `63-scrollbar` | `Scrollbar` | 0.995 | 0.15 | 0.38 | 0.4% | 69.2% | -68.8 pp | PASS |
| 3 | `46-clipboard` | `Clipboard` | 0.996 | 0.14 | 0.36 | 0.5% | 0.5% | +0.0 pp | PASS |
| 4 | `04-dropdown-button` | `DropdownButton` | 0.994 | 0.16 | 0.41 | 0.5% | 0.5% | +0.0 pp | PASS |
| 5 | `53-breadcrumb` | `Breadcrumb` | 0.997 | 0.11 | 0.29 | 0.6% | 0.6% | +0.0 pp | PASS |
| 6 | `12-rating` | `Rating` | 0.996 | 0.16 | 0.35 | 0.6% | 2.5% | -1.9 pp | PASS |
| 7 | `101-carousel` | `Carousel` | 0.994 | 0.15 | 0.39 | 0.6% | 0.6% | +0.0 pp | PASS |
| 8 | `51-live-region` | `LiveRegion` | 0.991 | 0.19 | 0.51 | 0.7% | 1.7% | -1.0 pp | PASS |
| 9 | `16-combobox` | `Combobox` | 0.995 | 0.15 | 0.41 | 0.8% | 0.8% | +0.0 pp | PASS |
| 10 | `18-kbd` | `Kbd` | 0.995 | 0.14 | 0.39 | 0.8% | 0.8% | +0.0 pp | PASS |
| 11 | `23-native-menu` | `NativeMenu` | 0.993 | 0.19 | 0.51 | 0.8% | 1.3% | -0.5 pp | PASS |
| 12 | `90-spinner` | `Spinner` | 0.992 | 0.22 | 0.57 | 0.8% | 4.6% | -3.8 pp | PASS |
| 13 | `42-speech` | `Speech` | 0.993 | 0.18 | 0.50 | 0.9% | 2.9% | -2.0 pp | PASS |
| 14 | `54-collapsible` | `Collapsible` | 0.995 | 0.20 | 0.49 | 1.0% | 1.0% | +0.0 pp | PASS |
| 15 | `76-alert-dialog` | `AlertDialog` | 0.993 | 0.23 | 0.54 | 1.0% | 1.0% | +0.0 pp | PASS |
| 16 | `62-reveal-tab-focus` | `RevealTabFocus` | 0.984 | 0.23 | 0.63 | 0.8% | 2.8% | -2.0 pp | FAIL |
| 17 | `61-resizable` | `Resizable` | 0.975 | 0.15 | 0.40 | 0.9% | 2.4% | -1.5 pp | FAIL |
| 18 | `24-toolbar` | `Toolbar` | 0.983 | 0.34 | 0.91 | 1.1% | 1.2% | -0.1 pp | FAIL |
| 19 | `07-checkbox` | `Checkbox` | 0.994 | 0.24 | 0.64 | 1.2% | 1.3% | -0.1 pp | FAIL |
| 20 | `17-command` | `Command` | 0.990 | 0.27 | 0.71 | 1.2% | 1.2% | +0.0 pp | FAIL |
| 21 | `100-badge` | `Badge` | 0.995 | 0.29 | 0.53 | 1.3% | 1.3% | +0.0 pp | FAIL |
| 22 | `79-dialog` | `Dialog` | 0.982 | 0.40 | 1.05 | 1.3% | 97.1% | -95.8 pp | FAIL |
| 23 | `32-otp-input` | `OtpInput` | 0.967 | 0.43 | 1.16 | 1.3% | 5.5% | -4.2 pp | FAIL |
| 24 | `78-bubble` | `Bubble` | 0.995 | 0.30 | 0.65 | 1.4% | 1.4% | +0.0 pp | FAIL |
| 25 | `87-sheet` | `Sheet` | 0.972 | 0.50 | 1.31 | 1.5% | 3.3% | -1.8 pp | FAIL |
| 26 | `15-select` | `Select` | 0.977 | 0.49 | 1.29 | 1.6% | 4.8% | -3.2 pp | FAIL |
| 27 | `31-number-input` | `NumberInput` | 0.967 | 0.54 | 1.48 | 1.6% | 92.1% | -90.5 pp | FAIL |
| 28 | `91-tooltip` | `Tooltip` | 0.982 | 0.48 | 1.25 | 1.7% | 3.4% | -1.7 pp | FAIL |
| 29 | `88-shimmer` | `Shimmer` | 0.989 | 0.43 | 1.08 | 1.9% | 6.6% | -4.7 pp | FAIL |
| 30 | `99-avatar` | `Avatar` | 0.992 | 0.39 | 0.80 | 2.0% | 2.2% | -0.2 pp | FAIL |
| 31 | `47-label` | `Label` | 0.965 | 0.86 | 2.24 | 2.1% | 5.8% | -3.7 pp | FAIL |
| 32 | `85-popover` | `Popover` | 0.969 | 0.71 | 1.87 | 2.2% | 94.1% | -91.9 pp | FAIL |
| 33 | `38-date-picker` | `DatePicker` | 0.955 | 0.70 | 1.90 | 2.2% | 90.7% | -88.5 pp | FAIL |
| 34 | `84-notification` | `Notification` | 0.963 | 0.74 | 1.69 | 2.4% | 9.7% | -7.3 pp | FAIL |
| 35 | `39-time-field` | `TimeField` | 0.938 | 0.60 | 1.63 | 2.4% | 5.4% | -3.0 pp | FAIL |
| 36 | `19-menu` | `Menu` | 0.971 | 0.59 | 1.53 | 2.6% | 3.0% | -0.4 pp | FAIL |
| 37 | `02-button` | `Button` | 0.951 | 1.00 | 2.47 | 2.7% | 1.8% | +0.9 pp | FAIL |
| 38 | `08-radio` | `Radio` | 0.919 | 0.88 | 2.36 | 3.0% | 3.3% | -0.3 pp | FAIL |
| 39 | `104-image` | `Image` | 0.935 | 1.02 | 1.70 | 3.1% | 3.1% | +0.0 pp | FAIL |
| 40 | `37-calendar` | `Calendar` | 0.937 | 1.10 | 2.87 | 3.2% | 3.1% | +0.1 pp | FAIL |
| 41 | `14-pagination` | `Pagination` | 0.899 | 0.76 | 2.05 | 3.2% | 5.0% | -1.8 pp | FAIL |
| 42 | `105-marker` | `Marker` | 0.931 | 0.68 | 1.81 | 3.3% | 5.9% | -2.6 pp | FAIL |
| 43 | `05-toggle` | `Toggle` | 0.893 | 0.88 | 2.34 | 3.5% | 4.9% | -1.4 pp | FAIL |
| 44 | `70-tree` | `Tree` | 0.901 | 1.36 | 3.54 | 3.6% | 4.1% | -0.5 pp | FAIL |
| 45 | `57-group-box` | `GroupBox` | 0.934 | 1.07 | 2.80 | 3.8% | 8.8% | -5.0 pp | FAIL |
| 46 | `52-accordion` | `Accordion` | 0.915 | 1.13 | 2.95 | 4.0% | 6.4% | -2.4 pp | FAIL |
| 47 | `77-attachment` | `Attachment` | 0.978 | 0.76 | 1.66 | 4.1% | - | - | FAIL |
| 48 | `92-empty` | `Empty` | 0.886 | 1.34 | 3.62 | 4.3% | 4.6% | -0.3 pp | FAIL |
| 49 | `86-progress` | `Progress` | 0.870 | 1.40 | 3.74 | 4.4% | 56.3% | -51.9 pp | FAIL |
| 50 | `55-dock` | `Dock` | 0.871 | 1.84 | 4.82 | 4.5% | - | - | FAIL |
| 51 | `82-message` | `Message` | 0.878 | 1.75 | 4.56 | 4.6% | 5.6% | -1.0 pp | FAIL |
| 52 | `58-layout-direction` | `LayoutDirection` | 0.869 | 1.69 | 4.25 | 4.7% | 5.4% | -0.7 pp | FAIL |
| 53 | `103-icon` | `Icon` | 0.859 | 1.24 | 3.32 | 4.9% | 6.0% | -1.1 pp | FAIL |
| 54 | `30-input-group` | `InputGroup` | 0.844 | 1.18 | 3.24 | 4.9% | 5.7% | -0.8 pp | FAIL |
| 55 | `36-questionnaire` | `Questionnaire` | 0.873 | 1.68 | 4.49 | 5.1% | 7.7% | -2.6 pp | FAIL |
| 56 | `28-input` | `Input` | 0.843 | 1.27 | 3.45 | 5.1% | 82.0% | -76.9 pp | FAIL |
| 57 | `13-stepper` | `Stepper` | 0.835 | 1.87 | 4.95 | 5.1% | 5.6% | -0.5 pp | FAIL |
| 58 | `83-message-scroller` | `MessageScroller` | 0.875 | 2.49 | 6.53 | 5.2% | 5.2% | +0.0 pp | FAIL |
| 59 | `81-hover-card` | `HoverCard` | 0.860 | 1.34 | 3.61 | 5.3% | 7.6% | -2.3 pp | FAIL |
| 60 | `35-form` | `Form` | 0.839 | 1.57 | 4.10 | 5.4% | 7.1% | -1.7 pp | FAIL |
| 61 | `10-switch` | `Switch` | 0.823 | 1.87 | 5.05 | 5.9% | 6.2% | -0.3 pp | FAIL |
| 62 | `59-list` | `List` | 0.841 | 2.72 | 6.99 | 6.0% | 6.1% | -0.1 pp | FAIL |
| 63 | `11-slider` | `Slider` | 0.830 | 2.41 | 5.80 | 6.0% | 6.5% | -0.5 pp | FAIL |
| 64 | `64-separator` | `Separator` | 0.799 | 1.58 | 4.32 | 6.0% | 6.0% | +0.0 pp | FAIL |
| 65 | `68-data-table` | `DataTable` | 0.952 | 2.01 | 4.28 | 6.1% | 28.6% | -22.5 pp | FAIL |
| 66 | `107-theme-colors` | `ThemeColors` | 0.855 | 3.00 | 7.89 | 6.3% | 18.6% | -12.3 pp | FAIL |
| 67 | `106-tag` | `Tag` | 0.879 | 1.69 | 3.19 | 6.4% | 18.0% | -11.6 pp | FAIL |
| 68 | `66-status-bar` | `StatusBar` | 0.745 | 1.93 | 5.38 | 6.8% | 7.2% | -0.4 pp | FAIL |
| 69 | `56-grid-layout` | `GridLayout` | 0.847 | 2.58 | 6.84 | 7.1% | 9.8% | -2.7 pp | FAIL |
| 70 | `40-color-picker` | `ColorPicker` | 0.992 | 0.99 | 1.35 | 7.5% | 7.5% | +0.0 pp | FAIL |
| 71 | `65-sidebar` | `Sidebar` | 0.784 | 3.08 | 8.03 | 8.5% | 19.3% | -10.8 pp | FAIL |
| 72 | `29-textarea` | `Textarea` | 0.761 | 4.42 | 11.59 | 8.6% | 10.2% | -1.6 pp | FAIL |
| 73 | `50-description-list` | `DescriptionList` | 0.744 | 4.34 | 11.37 | 8.7% | 8.7% | +0.0 pp | FAIL |
| 74 | `69-tabs` | `Tabs` | 0.765 | 2.54 | 6.73 | 8.8% | 56.4% | -47.6 pp | FAIL |
| 75 | `75-alert` | `Alert` | 0.773 | 3.18 | 6.94 | 9.5% | 5.6% | +3.9 pp | FAIL |
| 76 | `67-table` | `Table` | 0.740 | 2.82 | 7.24 | 9.5% | 10.7% | -1.2 pp | FAIL |
| 77 | `26-settings` | `Settings` | 0.741 | 3.58 | 9.68 | 9.6% | 9.4% | +0.2 pp | FAIL |
| 78 | `33-editor` | `Editor` | 0.728 | 4.69 | 9.51 | 9.8% | 6.3% | +3.5 pp | FAIL |
| 79 | `34-editor-diff` | `EditorDiff` | 0.687 | 5.07 | 10.47 | 12.8% | 15.7% | -2.9 pp | FAIL |
| 80 | `80-diff` | `Diff` | 0.712 | 4.70 | 9.99 | 14.5% | 9.4% | +5.1 pp | FAIL |
| 81 | `108-shell` | `Shell` | 0.555 | 5.16 | 13.56 | 15.7% | 15.0% | +0.7 pp | FAIL |
| 82 | `60-virtual-list` | `VirtualList` | 0.611 | 3.74 | 10.29 | 20.9% | 69.9% | -49.0 pp | FAIL |
| 83 | `102-chart` | `Chart` | 0.622 | 8.43 | 14.21 | 28.4% | 23.3% | +5.1 pp | FAIL |
| 84 | `98-welcome` | `Welcome` | - | - | - | - | 15.1% | - | EXCLUDED |

## Complete Dark Baseline Results

| Story | Capture | SSIM | DeltaE | MeanDiff | DiffPct | Status |
| --- | --- | ---: | ---: | ---: | ---: | --- |
| `07-checkbox` | `Checkbox` | 0.991 | 0.33 | 0.81 | 1.4% | FAIL |
| `79-dialog` | `Dialog` | 0.980 | 0.49 | 1.20 | 1.4% | FAIL |
| `02-button` | `Button` | 0.950 | 1.12 | 2.65 | 2.8% | FAIL |
| `37-calendar` | `Calendar` | 0.934 | 1.32 | 3.24 | 3.4% | FAIL |
| `77-attachment` | `Attachment` | 0.973 | 0.82 | 1.71 | 4.0% | FAIL |
| `10-switch` | `Switch` | 0.823 | 2.46 | 5.82 | 6.1% | FAIL |
| `82-message` | `Message` | 0.865 | 2.16 | 5.09 | 6.7% | FAIL |
| `35-form` | `Form` | 0.767 | 3.17 | 7.75 | 7.0% | FAIL |
| `75-alert` | `Alert` | 0.773 | 3.87 | 7.31 | 9.3% | FAIL |
| `26-settings` | `Settings` | 0.730 | 4.17 | 10.24 | 9.9% | FAIL |
| `68-data-table` | `DataTable` | 0.510 | 9.55 | 21.20 | 19.0% | FAIL |
| `102-chart` | `Chart` | 0.611 | 9.21 | 13.93 | 27.4% | FAIL |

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
