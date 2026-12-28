# Post-Wave-7 Golden Visual Audit Against GPUI Kit

**Recorded**: `2026-12-26 04:37 CET (+0100)`
**Worktree**: `foundation_ui` (`foundation-ui/consolidated-parity-and-ci` at `7a20a99e3`, uncommitted Wave 7 changes)
**Wave-6 Baseline**: `19 / 83` Light strict passes, `1 / 12` Dark strict passes (`golden-audit-wave6.md`)
**Wave-5 Baseline**: `18 / 83` Light strict passes, `0 / 12` Dark strict passes (`golden-audit-wave5.md`)

## Glossary

- **Cascading Style Sheets (`CSS`)**: Style rule format that applies shorthand properties before specific side overrides.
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

Strict Light passes rise from `19 / 83` (`22.9%`) in Wave 6 to `22 / 83` (`26.5%`) in Wave 7.
Three Light stories gain strict pass status (`12-rating`, `62-reveal-tab-focus`, and `87-sheet`), with zero strict-pass regressions.
Strict Dark passes stay at `1 / 12` (`8.3%`), with `79-dialog` passing at `SSIM 0.993` and `DiffPct 0.9%`.
Dark `82-message` drops by `5.2 pp` from `6.6%` to `1.4%` (`SSIM 0.993`).
In Light mode, `52-accordion` drops by `5.0 pp`, `15-select` drops by `3.6 pp`, `86-progress` drops by `2.5 pp`, and `05-toggle` drops by `2.3 pp`.
Four Light stories regress by `0.7 pp` or more: `107-theme-colors` (`+12.0 pp`), `106-tag` (`+2.4 pp`), `60-virtual-list` (`+1.1 pp`), and `85-popover` (`+0.7 pp`).

## Strict Pass Counts Across Modes

The visual gate passes when `SSIM >= 0.990` and unrounded `DiffPct < 1.00%`.

| Mode | Total | Completed | Strict Pass | Share of Completed | Wave-6 Pass | Net Delta |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Light Gallery | 83 | 83 | 22 | 26.5% | 19 | +3 |
| Dark Baseline | 12 | 12 | 1 | 8.3% | 1 | +0 |
| Interactive State | 10 | 10 | 0 | 0.0% | 0 | 0 |
| **All Modes** | **105** | **105** | **23** | **21.9%** | **20** | **+3** |

Eight interactive state captures run without Kit reference images and receive `INFO` status.
Only `97` completed captures (`83` Light, `12` Dark, `2` State) compare against golden Kit images.

## Bucketed Breakdown

### 83-Story Light Breakdown

| Bucket | Count | Share of 83 | Wave-6 | Notes |
| --- | ---: | ---: | ---: | --- |
| Strict Pass (`< 1.00%` and `SSIM >= 0.990`) | 22 | 26.5% | 19 | `89-skeleton`, `63-scrollbar`, `53-breadcrumb`, `46-clipboard`, `04-dropdown-button`, `12-rating`, `62-reveal-tab-focus`, `101-carousel`, `61-resizable`, `32-otp-input`, `51-live-region`, `16-combobox`, `18-kbd`, `23-native-menu`, `90-spinner`, `31-number-input`, `39-time-field`, `42-speech`, `54-collapsible`, `76-alert-dialog`, `79-dialog`, `87-sheet` |
| Sub-1% Low-`SSIM` (`< 1.00%`, `SSIM < 0.990`) | 0 | 0.0% | 1 | None (`62-reveal-tab-focus` moved to Strict Pass) |
| Near Miss (`1.0%–3.0%`) | 23 | 27.7% | 20 | Unrounded `DiffPct` from `1.0%` (`FAIL`) to `< 3.0%` |
| Medium (`3.0%–10.0%`) | 35 | 42.2% | 40 | `DiffPct` from `3.0%` through `10.0%` |
| High (`> 10.0%`) | 3 | 3.6% | 3 | `107-theme-colors` (`18.3%`), `108-shell` (`10.9%`), `34-editor-diff` (`10.9%`) |
| **Total** | **83** | **100.0%** | **83** | **22 PASS, 61 FAIL** |

Note that `54-collapsible`, `76-alert-dialog`, `79-dialog`, and `87-sheet` round to `1.0%` at one decimal place while remaining below `1.00%` unrounded.

### Newly Passing Stories Since Wave 6

| Mode | Story | Wave-7 SSIM | Wave-7 DeltaE | Wave-7 DiffPct | Wave-6 DiffPct | Delta |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Light | `12-rating` | 0.997 | 0.12 | 0.6% | 2.5% | -1.9 pp |
| Light | `62-reveal-tab-focus` | 0.996 | 0.10 | 0.6% | 0.8% | -0.2 pp |
| Light | `87-sheet` | 0.992 | 0.26 | 1.0% | 1.1% | -0.1 pp |

### Dark Baseline and State Breakdown

| Mode | Total | Strict Pass (`< 1.0%`) | Near Miss (`1.0%–3.0%`) | Medium (`3.0%–10.0%`) | High (`> 10.0%`) | Info (No Ref) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Dark Baseline | 12 | 1 | 3 | 6 | 2 | 0 |
| Interactive State | 10 | 0 | 0 | 0 | 2 | 8 |

## Top 15 Remaining Highest-`DiffPct` Light Stories

| Rank | Story | SSIM | DeltaE | MeanDiff | DiffPct | Wave-6 DiffPct | Delta |
| ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | `107-theme-colors` | 0.713 | 3.77 | 10.06 | 18.3% | 6.3% | +12.0 pp |
| 2 | `108-shell` | 0.756 | 3.57 | 9.16 | 10.9% | 12.6% | -1.7 pp |
| 3 | `34-editor-diff` | 0.770 | 4.16 | 8.64 | 10.9% | 12.2% | -1.3 pp |
| 4 | `102-chart` | 0.907 | 2.83 | 4.64 | 9.1% | 10.4% | -1.3 pp |
| 5 | `106-tag` | 0.793 | 2.42 | 4.75 | 8.7% | 6.3% | +2.4 pp |
| 6 | `69-tabs` | 0.769 | 2.30 | 6.13 | 8.5% | 8.9% | -0.4 pp |
| 7 | `60-virtual-list` | 0.880 | 1.25 | 3.29 | 8.3% | 7.2% | +1.1 pp |
| 8 | `26-settings` | 0.780 | 3.20 | 8.65 | 8.2% | 8.6% | -0.4 pp |
| 9 | `40-color-picker` | 0.992 | 0.99 | 1.35 | 7.5% | 7.5% | +0.0 pp |
| 10 | `80-diff` | 0.854 | 2.81 | 6.25 | 6.9% | 7.4% | -0.5 pp |
| 11 | `29-textarea` | 0.897 | 2.43 | 6.31 | 6.3% | 6.3% | +0.0 pp |
| 12 | `67-table` | 0.862 | 1.82 | 4.64 | 6.1% | 6.1% | +0.0 pp |
| 13 | `68-data-table` | 0.952 | 2.01 | 4.28 | 6.1% | 6.1% | +0.0 pp |
| 14 | `64-separator` | 0.799 | 1.58 | 4.32 | 6.0% | 6.0% | +0.0 pp |
| 15 | `11-slider` | 0.833 | 2.20 | 5.80 | 6.0% | 6.0% | +0.0 pp |

## Complete 83-Story Light Results

Rows are ordered by pass status first and then from lowest `DiffPct` to highest `DiffPct`.

| Rank | Story | Capture | SSIM | DeltaE | MeanDiff | DiffPct | Wave-6 DiffPct | Delta | Status |
| ---: | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | `89-skeleton` | `Skeleton` | 0.998 | 0.11 | 0.30 | 0.3% | 0.3% | +0.0 pp | PASS |
| 2 | `63-scrollbar` | `Scrollbar` | 0.996 | 0.14 | 0.37 | 0.4% | 0.4% | +0.0 pp | PASS |
| 3 | `53-breadcrumb` | `Breadcrumb` | 0.997 | 0.10 | 0.27 | 0.5% | 0.5% | +0.0 pp | PASS |
| 4 | `46-clipboard` | `Clipboard` | 0.996 | 0.14 | 0.36 | 0.5% | 0.5% | +0.0 pp | PASS |
| 5 | `04-dropdown-button` | `DropdownButton` | 0.995 | 0.15 | 0.39 | 0.5% | 0.5% | +0.0 pp | PASS |
| 6 | `12-rating` | `Rating` | 0.997 | 0.12 | 0.27 | 0.6% | 2.5% | -1.9 pp | PASS |
| 7 | `62-reveal-tab-focus` | `RevealTabFocus` | 0.996 | 0.10 | 0.29 | 0.6% | 0.8% | -0.2 pp | PASS |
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
| 22 | `87-sheet` | `Sheet` | 0.992 | 0.26 | 0.68 | 1.0% | 1.1% | -0.1 pp | PASS |
| 23 | `38-date-picker` | `DatePicker` | 0.991 | 0.25 | 0.67 | 1.1% | 1.1% | +0.0 pp | FAIL |
| 24 | `24-toolbar` | `Toolbar` | 0.984 | 0.31 | 0.81 | 1.1% | 1.1% | +0.0 pp | FAIL |
| 25 | `07-checkbox` | `Checkbox` | 0.995 | 0.21 | 0.55 | 1.2% | 1.2% | +0.0 pp | FAIL |
| 26 | `15-select` | `Select` | 0.988 | 0.28 | 0.75 | 1.2% | 4.8% | -3.6 pp | FAIL |
| 27 | `05-toggle` | `Toggle` | 0.984 | 0.34 | 0.89 | 1.2% | 3.5% | -2.3 pp | FAIL |
| 28 | `14-pagination` | `Pagination` | 0.972 | 0.42 | 1.12 | 1.2% | 1.2% | +0.0 pp | FAIL |
| 29 | `100-badge` | `Badge` | 0.995 | 0.27 | 0.48 | 1.3% | 1.3% | +0.0 pp | FAIL |
| 30 | `78-bubble` | `Bubble` | 0.995 | 0.27 | 0.60 | 1.3% | 1.3% | +0.0 pp | FAIL |
| 31 | `17-command` | `Command` | 0.990 | 0.28 | 0.74 | 1.3% | 1.2% | +0.1 pp | FAIL |
| 32 | `47-label` | `Label` | 0.989 | 0.32 | 0.86 | 1.4% | 1.4% | +0.0 pp | FAIL |
| 33 | `104-image` | `Image` | 0.991 | 0.31 | 0.52 | 1.6% | 1.6% | +0.0 pp | FAIL |
| 34 | `91-tooltip` | `Tooltip` | 0.982 | 0.46 | 1.20 | 1.6% | 1.6% | +0.0 pp | FAIL |
| 35 | `02-button` | `Button` | 0.981 | 0.54 | 1.30 | 1.8% | 1.9% | -0.1 pp | FAIL |
| 36 | `99-avatar` | `Avatar` | 0.992 | 0.37 | 0.75 | 1.9% | 1.9% | +0.0 pp | FAIL |
| 37 | `88-shimmer` | `Shimmer` | 0.989 | 0.43 | 1.08 | 1.9% | 1.9% | +0.0 pp | FAIL |
| 38 | `84-notification` | `Notification` | 0.972 | 0.59 | 1.34 | 1.9% | 2.1% | -0.2 pp | FAIL |
| 39 | `85-popover` | `Popover` | 0.972 | 0.54 | 1.43 | 1.9% | 1.2% | +0.7 pp | FAIL |
| 40 | `86-progress` | `Progress` | 0.959 | 0.72 | 1.90 | 1.9% | 4.4% | -2.5 pp | FAIL |
| 41 | `105-marker` | `Marker` | 0.980 | 0.38 | 1.01 | 2.0% | 2.1% | -0.1 pp | FAIL |
| 42 | `92-empty` | `Empty` | 0.968 | 0.54 | 1.43 | 2.2% | 4.3% | -2.1 pp | FAIL |
| 43 | `52-accordion` | `Accordion` | 0.976 | 0.60 | 1.55 | 2.3% | 7.3% | -5.0 pp | FAIL |
| 44 | `50-description-list` | `DescriptionList` | 0.986 | 0.58 | 1.45 | 2.5% | 2.5% | +0.0 pp | FAIL |
| 45 | `19-menu` | `Menu` | 0.971 | 0.60 | 1.56 | 2.6% | 2.6% | +0.0 pp | FAIL |
| 46 | `37-calendar` | `Calendar` | 0.947 | 1.00 | 2.58 | 3.0% | 3.1% | -0.1 pp | FAIL |
| 47 | `08-radio` | `Radio` | 0.905 | 1.00 | 2.70 | 3.2% | 3.4% | -0.2 pp | FAIL |
| 48 | `70-tree` | `Tree` | 0.909 | 1.35 | 3.52 | 3.5% | 3.7% | -0.2 pp | FAIL |
| 49 | `57-group-box` | `GroupBox` | 0.934 | 1.07 | 2.80 | 3.8% | 5.8% | -2.0 pp | FAIL |
| 50 | `77-attachment` | `Attachment` | 0.979 | 0.73 | 1.57 | 4.0% | 4.0% | +0.0 pp | FAIL |
| 51 | `82-message` | `Message` | 0.878 | 1.74 | 4.55 | 4.5% | 4.5% | +0.0 pp | FAIL |
| 52 | `55-dock` | `Dock` | 0.871 | 1.84 | 4.82 | 4.5% | 4.5% | +0.0 pp | FAIL |
| 53 | `58-layout-direction` | `LayoutDirection` | 0.872 | 1.52 | 4.01 | 4.6% | 4.6% | +0.0 pp | FAIL |
| 54 | `103-icon` | `Icon` | 0.859 | 1.24 | 3.32 | 4.9% | 4.9% | +0.0 pp | FAIL |
| 55 | `30-input-group` | `InputGroup` | 0.844 | 1.18 | 3.24 | 4.9% | 4.9% | +0.0 pp | FAIL |
| 56 | `36-questionnaire` | `Questionnaire` | 0.874 | 1.66 | 4.46 | 5.0% | 5.1% | -0.1 pp | FAIL |
| 57 | `28-input` | `Input` | 0.843 | 1.27 | 3.45 | 5.1% | 5.1% | +0.0 pp | FAIL |
| 58 | `13-stepper` | `Stepper` | 0.836 | 1.87 | 4.95 | 5.1% | 5.1% | +0.0 pp | FAIL |
| 59 | `83-message-scroller` | `MessageScroller` | 0.875 | 2.49 | 6.52 | 5.2% | 5.2% | +0.0 pp | FAIL |
| 60 | `81-hover-card` | `HoverCard` | 0.860 | 1.35 | 3.62 | 5.3% | 5.3% | +0.0 pp | FAIL |
| 61 | `35-form` | `Form` | 0.839 | 1.55 | 4.04 | 5.4% | 5.4% | +0.0 pp | FAIL |
| 62 | `66-status-bar` | `StatusBar` | 0.827 | 1.25 | 3.44 | 5.4% | 6.8% | -1.4 pp | FAIL |
| 63 | `75-alert` | `Alert` | 0.956 | 1.53 | 2.90 | 5.6% | 5.6% | +0.0 pp | FAIL |
| 64 | `65-sidebar` | `Sidebar` | 0.871 | 2.28 | 5.90 | 5.6% | 5.6% | +0.0 pp | FAIL |
| 65 | `56-grid-layout` | `GridLayout` | 0.901 | 1.72 | 4.51 | 5.7% | 7.1% | -1.4 pp | FAIL |
| 66 | `33-editor` | `Editor` | 0.921 | 1.91 | 3.76 | 5.8% | 5.8% | +0.0 pp | FAIL |
| 67 | `59-list` | `List` | 0.842 | 2.71 | 6.96 | 5.9% | 5.9% | +0.0 pp | FAIL |
| 68 | `10-switch` | `Switch` | 0.823 | 1.86 | 5.02 | 5.9% | 5.9% | +0.0 pp | FAIL |
| 69 | `11-slider` | `Slider` | 0.833 | 2.20 | 5.80 | 6.0% | 6.0% | +0.0 pp | FAIL |
| 70 | `64-separator` | `Separator` | 0.799 | 1.58 | 4.32 | 6.0% | 6.0% | +0.0 pp | FAIL |
| 71 | `68-data-table` | `DataTable` | 0.952 | 2.01 | 4.28 | 6.1% | 6.1% | +0.0 pp | FAIL |
| 72 | `67-table` | `Table` | 0.862 | 1.82 | 4.64 | 6.1% | 6.1% | +0.0 pp | FAIL |
| 73 | `29-textarea` | `Textarea` | 0.897 | 2.43 | 6.31 | 6.3% | 6.3% | +0.0 pp | FAIL |
| 74 | `80-diff` | `Diff` | 0.854 | 2.81 | 6.25 | 6.9% | 7.4% | -0.5 pp | FAIL |
| 75 | `40-color-picker` | `ColorPicker` | 0.992 | 0.99 | 1.35 | 7.5% | 7.5% | +0.0 pp | FAIL |
| 76 | `26-settings` | `Settings` | 0.780 | 3.20 | 8.65 | 8.2% | 8.6% | -0.4 pp | FAIL |
| 77 | `60-virtual-list` | `VirtualList` | 0.880 | 1.25 | 3.29 | 8.3% | 7.2% | +1.1 pp | FAIL |
| 78 | `69-tabs` | `Tabs` | 0.769 | 2.30 | 6.13 | 8.5% | 8.9% | -0.4 pp | FAIL |
| 79 | `106-tag` | `Tag` | 0.793 | 2.42 | 4.75 | 8.7% | 6.3% | +2.4 pp | FAIL |
| 80 | `102-chart` | `Chart` | 0.907 | 2.83 | 4.64 | 9.1% | 10.4% | -1.3 pp | FAIL |
| 81 | `34-editor-diff` | `EditorDiff` | 0.770 | 4.16 | 8.64 | 10.9% | 12.2% | -1.3 pp | FAIL |
| 82 | `108-shell` | `Shell` | 0.756 | 3.57 | 9.16 | 10.9% | 12.6% | -1.7 pp | FAIL |
| 83 | `107-theme-colors` | `ThemeColors` | 0.713 | 3.77 | 10.06 | 18.3% | 6.3% | +12.0 pp | FAIL |

## Complete Dark Baseline Results

| Story | Capture | SSIM | DeltaE | MeanDiff | DiffPct | Wave-6 DiffPct | Delta | Status |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `79-dialog` | `Dialog` | 0.993 | 0.25 | 0.62 | 0.9% | 0.9% | +0.0 pp | PASS |
| `07-checkbox` | `Checkbox` | 0.995 | 0.21 | 0.52 | 1.1% | 1.1% | +0.0 pp | FAIL |
| `82-message` | `Message` | 0.993 | 0.30 | 0.69 | 1.4% | 6.6% | -5.2 pp | FAIL |
| `02-button` | `Button` | 0.980 | 0.60 | 1.36 | 1.9% | 1.8% | +0.1 pp | FAIL |
| `37-calendar` | `Calendar` | 0.948 | 1.07 | 2.65 | 3.0% | 3.1% | -0.1 pp | FAIL |
| `77-attachment` | `Attachment` | 0.975 | 0.75 | 1.53 | 3.9% | 3.9% | +0.0 pp | FAIL |
| `10-switch` | `Switch` | 0.884 | 1.53 | 3.62 | 5.1% | 6.0% | -0.9 pp | FAIL |
| `75-alert` | `Alert` | 0.961 | 1.57 | 2.81 | 5.3% | 5.3% | +0.0 pp | FAIL |
| `35-form` | `Form` | 0.816 | 2.09 | 4.93 | 5.8% | 5.5% | +0.3 pp | FAIL |
| `26-settings` | `Settings` | 0.787 | 3.30 | 7.86 | 8.5% | 8.1% | +0.4 pp | FAIL |
| `102-chart` | `Chart` | 0.894 | 3.94 | 5.57 | 11.9% | 13.0% | -1.1 pp | FAIL |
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
