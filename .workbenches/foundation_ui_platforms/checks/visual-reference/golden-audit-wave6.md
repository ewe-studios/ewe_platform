# Post-Wave-6 Golden Visual Audit Against GPUI Kit

**Recorded**: `2026-12-26 03:58 CET (+0100)`
**Worktree**: `foundation_ui` (`foundation-ui/consolidated-parity-and-ci` at `5c1f443f3`, uncommitted Wave 6 changes)
**Wave-5 Baseline**: `18 / 83` Light strict passes, `0 / 12` Dark strict passes (`golden-audit-wave5.md`)
**Wave-4 Baseline**: `15 / 83` Light strict passes, `0 / 12` Dark strict passes (`golden-audit-wave4.md`)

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

Strict Light passes rise from `18 / 83` (`21.7%`) in Wave 5 to `19 / 83` (`22.9%`) in Wave 6.
Two Light stories gain strict pass status (`61-resizable` and `79-dialog`), while `12-rating` regresses from `0.6%` to `2.5%`.
Strict Dark passes rise from `0 / 12` (`0.0%`) in Wave 5 to `1 / 12` (`8.3%`) in Wave 6.
`79-dialog` becomes the first Dark strict pass at `SSIM 0.993` and `DiffPct 0.9%`.
`50-description-list` drops by `6.2 pp`, `75-alert` drops by `3.9 pp` in Light and `4.1 pp` in Dark, and `67-table` drops by `3.4 pp`.

## Strict Pass Counts Across Modes

The visual gate passes when `SSIM >= 0.990` and unrounded `DiffPct < 1.00%`.

| Mode | Total | Completed | Strict Pass | Share of Completed | Wave-5 Pass | Net Delta |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Light Gallery | 83 | 83 | 19 | 22.9% | 18 | +1 |
| Dark Baseline | 12 | 12 | 1 | 8.3% | 0 | +1 |
| Interactive State | 10 | 10 | 0 | 0.0% | 0 | 0 |
| **All Modes** | **105** | **105** | **20** | **19.0%** | **18** | **+2** |

Eight interactive state captures run without Kit reference images and receive `INFO` status.
Only `97` completed captures (`83` Light, `12` Dark, `2` State) compare against golden Kit images.

## Bucketed Breakdown

### 83-Story Light Breakdown

| Bucket | Count | Share of 83 | Wave-5 | Notes |
| --- | ---: | ---: | ---: | --- |
| Strict Pass (`< 1.00%` and `SSIM >= 0.990`) | 19 | 22.9% | 18 | `89-skeleton`, `63-scrollbar`, `53-breadcrumb`, `46-clipboard`, `04-dropdown-button`, `101-carousel`, `61-resizable`, `32-otp-input`, `51-live-region`, `16-combobox`, `18-kbd`, `23-native-menu`, `90-spinner`, `31-number-input`, `39-time-field`, `42-speech`, `54-collapsible`, `76-alert-dialog`, `79-dialog` |
| Sub-1% Low-`SSIM` (`< 1.00%`, `SSIM < 0.990`) | 1 | 1.2% | 2 | `62-reveal-tab-focus` (`0.8%`, `SSIM 0.986`) |
| Near Miss (`1.0%–3.0%`) | 20 | 24.1% | 18 | Unrounded `DiffPct` from `1.0%` (`FAIL`) to `< 3.0%` |
| Medium (`3.0%–10.0%`) | 40 | 48.2% | 43 | `DiffPct` from `3.0%` through `10.0%` |
| High (`> 10.0%`) | 3 | 3.6% | 2 | `108-shell` (`12.6%`), `34-editor-diff` (`12.2%`), `102-chart` (`10.4%`) |
| **Total** | **83** | **100.0%** | **83** | **19 PASS, 64 FAIL** |

Note that `54-collapsible`, `76-alert-dialog`, and `79-dialog` round to `1.0%` at one decimal place while remaining below `1.00%` unrounded.

### Newly Passing Stories Since Wave 5

| Mode | Story | Wave-6 SSIM | Wave-6 DeltaE | Wave-6 DiffPct | Wave-5 DiffPct | Delta |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Light | `61-resizable` | 0.994 | 0.19 | 0.6% | 0.7% | -0.1 pp |
| Light | `79-dialog` | 0.992 | 0.25 | 1.0% | 1.1% | -0.1 pp |
| Dark | `79-dialog` | 0.993 | 0.25 | 0.9% | 1.1% | -0.2 pp |

### Dark Baseline and State Breakdown

| Mode | Total | Strict Pass (`< 1.0%`) | Near Miss (`1.0%–3.0%`) | Medium (`3.0%–10.0%`) | High (`> 10.0%`) | Info (No Ref) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Dark Baseline | 12 | 1 | 2 | 7 | 2 | 0 |
| Interactive State | 10 | 0 | 0 | 0 | 2 | 8 |

## Top 15 Remaining Highest-`DiffPct` Light Stories

| Rank | Story | SSIM | DeltaE | MeanDiff | DiffPct | Wave-5 DiffPct | Delta |
| ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | `108-shell` | 0.685 | 4.20 | 10.93 | 12.6% | 12.7% | -0.1 pp |
| 2 | `34-editor-diff` | 0.772 | 4.06 | 8.52 | 12.2% | 13.4% | -1.2 pp |
| 3 | `102-chart` | 0.898 | 3.95 | 6.25 | 10.4% | 9.4% | +1.0 pp |
| 4 | `69-tabs` | 0.756 | 2.55 | 6.78 | 8.9% | 8.8% | +0.1 pp |
| 5 | `26-settings` | 0.780 | 3.26 | 8.82 | 8.6% | 9.6% | -1.0 pp |
| 6 | `40-color-picker` | 0.992 | 0.99 | 1.35 | 7.5% | 7.5% | +0.0 pp |
| 7 | `80-diff` | 0.833 | 2.98 | 6.71 | 7.4% | 7.4% | +0.0 pp |
| 8 | `52-accordion` | 0.823 | 2.26 | 5.99 | 7.3% | 4.0% | +3.3 pp |
| 9 | `60-virtual-list` | 0.903 | 1.34 | 3.50 | 7.2% | 7.3% | -0.1 pp |
| 10 | `56-grid-layout` | 0.847 | 2.58 | 6.84 | 7.1% | 7.1% | +0.0 pp |
| 11 | `66-status-bar` | 0.745 | 1.93 | 5.38 | 6.8% | 6.8% | +0.0 pp |
| 12 | `107-theme-colors` | 0.855 | 3.00 | 7.89 | 6.3% | 6.3% | +0.0 pp |
| 13 | `106-tag` | 0.880 | 1.68 | 3.17 | 6.3% | 6.4% | -0.1 pp |
| 14 | `29-textarea` | 0.897 | 2.43 | 6.31 | 6.3% | 8.6% | -2.3 pp |
| 15 | `67-table` | 0.862 | 1.83 | 4.66 | 6.1% | 9.5% | -3.4 pp |

## Complete 83-Story Light Results

Rows are ordered by pass status first and then from lowest `DiffPct` to highest `DiffPct`.

| Rank | Story | Capture | SSIM | DeltaE | MeanDiff | DiffPct | Wave-5 DiffPct | Delta | Status |
| ---: | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | `89-skeleton` | `Skeleton` | 0.998 | 0.11 | 0.30 | 0.3% | 0.3% | +0.0 pp | PASS |
| 2 | `63-scrollbar` | `Scrollbar` | 0.996 | 0.15 | 0.38 | 0.4% | 0.4% | +0.0 pp | PASS |
| 3 | `53-breadcrumb` | `Breadcrumb` | 0.997 | 0.10 | 0.27 | 0.5% | 0.6% | -0.1 pp | PASS |
| 4 | `46-clipboard` | `Clipboard` | 0.996 | 0.14 | 0.36 | 0.5% | 0.5% | +0.0 pp | PASS |
| 5 | `04-dropdown-button` | `DropdownButton` | 0.995 | 0.15 | 0.39 | 0.5% | 0.5% | +0.0 pp | PASS |
| 6 | `101-carousel` | `Carousel` | 0.994 | 0.15 | 0.39 | 0.6% | 0.6% | +0.0 pp | PASS |
| 7 | `61-resizable` | `Resizable` | 0.994 | 0.19 | 0.50 | 0.6% | 0.7% | -0.1 pp | PASS |
| 8 | `32-otp-input` | `OtpInput` | 0.993 | 0.20 | 0.53 | 0.7% | 0.7% | +0.0 pp | PASS |
| 9 | `51-live-region` | `LiveRegion` | 0.991 | 0.19 | 0.51 | 0.7% | 0.7% | +0.0 pp | PASS |
| 10 | `16-combobox` | `Combobox` | 0.995 | 0.15 | 0.41 | 0.8% | 0.8% | +0.0 pp | PASS |
| 11 | `18-kbd` | `Kbd` | 0.995 | 0.14 | 0.39 | 0.8% | 0.8% | +0.0 pp | PASS |
| 12 | `23-native-menu` | `NativeMenu` | 0.993 | 0.19 | 0.51 | 0.8% | 0.8% | +0.0 pp | PASS |
| 13 | `90-spinner` | `Spinner` | 0.993 | 0.22 | 0.56 | 0.8% | 0.8% | +0.0 pp | PASS |
| 14 | `31-number-input` | `NumberInput` | 0.992 | 0.22 | 0.62 | 0.8% | 0.8% | +0.0 pp | PASS |
| 15 | `39-time-field` | `TimeField` | 0.994 | 0.19 | 0.51 | 0.9% | 0.9% | +0.0 pp | PASS |
| 16 | `42-speech` | `Speech` | 0.993 | 0.18 | 0.50 | 0.9% | 0.9% | +0.0 pp | PASS |
| 17 | `54-collapsible` | `Collapsible` | 0.995 | 0.20 | 0.49 | 1.0% | 1.0% | +0.0 pp | PASS |
| 18 | `76-alert-dialog` | `AlertDialog` | 0.993 | 0.23 | 0.54 | 1.0% | 1.0% | +0.0 pp | PASS |
| 19 | `79-dialog` | `Dialog` | 0.992 | 0.25 | 0.66 | 1.0% | 1.1% | -0.1 pp | PASS |
| 20 | `62-reveal-tab-focus` | `RevealTabFocus` | 0.986 | 0.21 | 0.56 | 0.8% | 0.8% | +0.0 pp | FAIL |
| 21 | `38-date-picker` | `DatePicker` | 0.990 | 0.28 | 0.74 | 1.1% | 1.2% | -0.1 pp | FAIL |
| 22 | `87-sheet` | `Sheet` | 0.988 | 0.33 | 0.85 | 1.1% | 1.3% | -0.2 pp | FAIL |
| 23 | `24-toolbar` | `Toolbar` | 0.987 | 0.27 | 0.71 | 1.1% | 1.1% | +0.0 pp | FAIL |
| 24 | `07-checkbox` | `Checkbox` | 0.994 | 0.24 | 0.63 | 1.2% | 1.2% | +0.0 pp | FAIL |
| 25 | `85-popover` | `Popover` | 0.992 | 0.26 | 0.67 | 1.2% | 1.5% | -0.3 pp | FAIL |
| 26 | `17-command` | `Command` | 0.990 | 0.27 | 0.73 | 1.2% | 1.2% | +0.0 pp | FAIL |
| 27 | `14-pagination` | `Pagination` | 0.972 | 0.43 | 1.14 | 1.2% | 3.2% | -2.0 pp | FAIL |
| 28 | `100-badge` | `Badge` | 0.995 | 0.28 | 0.50 | 1.3% | 1.3% | +0.0 pp | FAIL |
| 29 | `78-bubble` | `Bubble` | 0.995 | 0.27 | 0.60 | 1.3% | 1.4% | -0.1 pp | FAIL |
| 30 | `47-label` | `Label` | 0.989 | 0.32 | 0.86 | 1.4% | 2.1% | -0.7 pp | FAIL |
| 31 | `104-image` | `Image` | 0.991 | 0.31 | 0.52 | 1.6% | 1.6% | +0.0 pp | FAIL |
| 32 | `91-tooltip` | `Tooltip` | 0.982 | 0.46 | 1.20 | 1.6% | 1.7% | -0.1 pp | FAIL |
| 33 | `99-avatar` | `Avatar` | 0.992 | 0.38 | 0.77 | 1.9% | 2.0% | -0.1 pp | FAIL |
| 34 | `88-shimmer` | `Shimmer` | 0.989 | 0.43 | 1.08 | 1.9% | 1.9% | +0.0 pp | FAIL |
| 35 | `02-button` | `Button` | 0.981 | 0.54 | 1.31 | 1.9% | 2.7% | -0.8 pp | FAIL |
| 36 | `105-marker` | `Marker` | 0.980 | 0.39 | 1.04 | 2.1% | 3.2% | -1.1 pp | FAIL |
| 37 | `84-notification` | `Notification` | 0.968 | 0.64 | 1.45 | 2.1% | 2.1% | +0.0 pp | FAIL |
| 38 | `50-description-list` | `DescriptionList` | 0.986 | 0.58 | 1.45 | 2.5% | 8.7% | -6.2 pp | FAIL |
| 39 | `12-rating` | `Rating` | 0.927 | 0.41 | 1.07 | 2.5% | 0.6% | +1.9 pp | FAIL |
| 40 | `19-menu` | `Menu` | 0.971 | 0.59 | 1.53 | 2.6% | 2.7% | -0.1 pp | FAIL |
| 41 | `37-calendar` | `Calendar` | 0.943 | 1.04 | 2.71 | 3.1% | 3.1% | +0.0 pp | FAIL |
| 42 | `08-radio` | `Radio` | 0.900 | 1.08 | 2.91 | 3.4% | 3.4% | +0.0 pp | FAIL |
| 43 | `05-toggle` | `Toggle` | 0.895 | 0.85 | 2.31 | 3.5% | 3.5% | +0.0 pp | FAIL |
| 44 | `70-tree` | `Tree` | 0.901 | 1.37 | 3.56 | 3.7% | 3.6% | +0.1 pp | FAIL |
| 45 | `77-attachment` | `Attachment` | 0.979 | 0.73 | 1.57 | 4.0% | 4.1% | -0.1 pp | FAIL |
| 46 | `92-empty` | `Empty` | 0.886 | 1.34 | 3.62 | 4.3% | 4.3% | +0.0 pp | FAIL |
| 47 | `86-progress` | `Progress` | 0.870 | 1.40 | 3.76 | 4.4% | 4.4% | +0.0 pp | FAIL |
| 48 | `82-message` | `Message` | 0.878 | 1.74 | 4.55 | 4.5% | 4.6% | -0.1 pp | FAIL |
| 49 | `55-dock` | `Dock` | 0.871 | 1.84 | 4.82 | 4.5% | 4.5% | +0.0 pp | FAIL |
| 50 | `58-layout-direction` | `LayoutDirection` | 0.872 | 1.52 | 4.01 | 4.6% | 4.6% | +0.0 pp | FAIL |
| 51 | `15-select` | `Select` | 0.843 | 0.93 | 2.55 | 4.8% | 1.4% | +3.4 pp | FAIL |
| 52 | `103-icon` | `Icon` | 0.859 | 1.24 | 3.32 | 4.9% | 4.9% | +0.0 pp | FAIL |
| 53 | `30-input-group` | `InputGroup` | 0.844 | 1.18 | 3.24 | 4.9% | 4.9% | +0.0 pp | FAIL |
| 54 | `36-questionnaire` | `Questionnaire` | 0.874 | 1.67 | 4.47 | 5.1% | 5.1% | +0.0 pp | FAIL |
| 55 | `28-input` | `Input` | 0.843 | 1.27 | 3.45 | 5.1% | 5.1% | +0.0 pp | FAIL |
| 56 | `13-stepper` | `Stepper` | 0.836 | 1.88 | 4.97 | 5.1% | 5.1% | +0.0 pp | FAIL |
| 57 | `83-message-scroller` | `MessageScroller` | 0.875 | 2.49 | 6.52 | 5.2% | 5.2% | +0.0 pp | FAIL |
| 58 | `81-hover-card` | `HoverCard` | 0.860 | 1.35 | 3.62 | 5.3% | 5.3% | +0.0 pp | FAIL |
| 59 | `35-form` | `Form` | 0.839 | 1.55 | 4.05 | 5.4% | 5.4% | +0.0 pp | FAIL |
| 60 | `75-alert` | `Alert` | 0.956 | 1.54 | 2.91 | 5.6% | 9.5% | -3.9 pp | FAIL |
| 61 | `65-sidebar` | `Sidebar` | 0.871 | 2.28 | 5.90 | 5.6% | 8.5% | -2.9 pp | FAIL |
| 62 | `33-editor` | `Editor` | 0.921 | 1.91 | 3.76 | 5.8% | 5.8% | +0.0 pp | FAIL |
| 63 | `57-group-box` | `GroupBox` | 0.852 | 2.30 | 5.97 | 5.8% | 3.8% | +2.0 pp | FAIL |
| 64 | `59-list` | `List` | 0.842 | 2.71 | 6.98 | 5.9% | 6.0% | -0.1 pp | FAIL |
| 65 | `10-switch` | `Switch` | 0.823 | 1.87 | 5.04 | 5.9% | 5.9% | +0.0 pp | FAIL |
| 66 | `11-slider` | `Slider` | 0.833 | 2.20 | 5.81 | 6.0% | 6.0% | +0.0 pp | FAIL |
| 67 | `64-separator` | `Separator` | 0.799 | 1.58 | 4.32 | 6.0% | 6.0% | +0.0 pp | FAIL |
| 68 | `68-data-table` | `DataTable` | 0.952 | 2.01 | 4.28 | 6.1% | 6.1% | +0.0 pp | FAIL |
| 69 | `67-table` | `Table` | 0.862 | 1.83 | 4.66 | 6.1% | 9.5% | -3.4 pp | FAIL |
| 70 | `29-textarea` | `Textarea` | 0.897 | 2.43 | 6.31 | 6.3% | 8.6% | -2.3 pp | FAIL |
| 71 | `106-tag` | `Tag` | 0.880 | 1.68 | 3.17 | 6.3% | 6.4% | -0.1 pp | FAIL |
| 72 | `107-theme-colors` | `ThemeColors` | 0.855 | 3.00 | 7.89 | 6.3% | 6.3% | +0.0 pp | FAIL |
| 73 | `66-status-bar` | `StatusBar` | 0.745 | 1.93 | 5.38 | 6.8% | 6.8% | +0.0 pp | FAIL |
| 74 | `56-grid-layout` | `GridLayout` | 0.847 | 2.58 | 6.84 | 7.1% | 7.1% | +0.0 pp | FAIL |
| 75 | `60-virtual-list` | `VirtualList` | 0.903 | 1.34 | 3.50 | 7.2% | 7.3% | -0.1 pp | FAIL |
| 76 | `52-accordion` | `Accordion` | 0.823 | 2.26 | 5.99 | 7.3% | 4.0% | +3.3 pp | FAIL |
| 77 | `80-diff` | `Diff` | 0.833 | 2.98 | 6.71 | 7.4% | 7.4% | +0.0 pp | FAIL |
| 78 | `40-color-picker` | `ColorPicker` | 0.992 | 0.99 | 1.35 | 7.5% | 7.5% | +0.0 pp | FAIL |
| 79 | `26-settings` | `Settings` | 0.780 | 3.26 | 8.82 | 8.6% | 9.6% | -1.0 pp | FAIL |
| 80 | `69-tabs` | `Tabs` | 0.756 | 2.55 | 6.78 | 8.9% | 8.8% | +0.1 pp | FAIL |
| 81 | `102-chart` | `Chart` | 0.898 | 3.95 | 6.25 | 10.4% | 9.4% | +1.0 pp | FAIL |
| 82 | `34-editor-diff` | `EditorDiff` | 0.772 | 4.06 | 8.52 | 12.2% | 13.4% | -1.2 pp | FAIL |
| 83 | `108-shell` | `Shell` | 0.685 | 4.20 | 10.93 | 12.6% | 12.7% | -0.1 pp | FAIL |

## Complete Dark Baseline Results

| Story | Capture | SSIM | DeltaE | MeanDiff | DiffPct | Wave-5 DiffPct | Delta | Status |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `79-dialog` | `Dialog` | 0.993 | 0.25 | 0.63 | 0.9% | 1.1% | -0.2 pp | PASS |
| `07-checkbox` | `Checkbox` | 0.993 | 0.24 | 0.60 | 1.1% | 1.4% | -0.3 pp | FAIL |
| `02-button` | `Button` | 0.981 | 0.57 | 1.30 | 1.8% | 2.8% | -1.0 pp | FAIL |
| `37-calendar` | `Calendar` | 0.943 | 1.12 | 2.77 | 3.1% | 3.3% | -0.2 pp | FAIL |
| `77-attachment` | `Attachment` | 0.975 | 0.75 | 1.53 | 3.9% | 4.0% | -0.1 pp | FAIL |
| `75-alert` | `Alert` | 0.961 | 1.58 | 2.83 | 5.3% | 9.4% | -4.1 pp | FAIL |
| `35-form` | `Form` | 0.843 | 1.93 | 4.50 | 5.5% | 5.8% | -0.3 pp | FAIL |
| `10-switch` | `Switch` | 0.837 | 2.15 | 5.07 | 6.0% | 6.1% | -0.1 pp | FAIL |
| `82-message` | `Message` | 0.871 | 2.02 | 4.78 | 6.6% | 6.7% | -0.1 pp | FAIL |
| `26-settings` | `Settings` | 0.783 | 3.32 | 7.91 | 8.1% | 9.2% | -1.1 pp | FAIL |
| `102-chart` | `Chart` | 0.883 | 4.94 | 6.82 | 13.0% | 12.2% | +0.8 pp | FAIL |
| `68-data-table` | `DataTable` | 0.529 | 9.12 | 19.79 | 18.8% | 18.8% | +0.0 pp | FAIL |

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
