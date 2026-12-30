# Post-Wave-1 Golden Visual Audit Against GPUI Kit

**Recorded**: `2026-12-25 21:43 CET (+0100)`
**Worktree**: `foundation_ui` (`foundation-ui/stories-embedded-media` at `e779b3b9d`)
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

The un-filtered `desktop_visual_compare` command (`EWE_VISUAL_ENFORCE=0`) stops on two blocking failures before finishing all `84` stories.
First, `77-attachment` panics inside `interactive::group` because two hover listeners attach to one element.
Second, `55-dock` returns a surface error because desktop view cannot display control or data messages.
Four filtered batch runs execute the remaining `82` Light stories, `11` Dark baselines, and `10` interactive state captures.
All `103` completed captures produce non-blank comparisons.

Strict Light passes rise from `7 / 84` (`8.3%`) to `8 / 84` (`9.5%`).
Two stories gain strict pass status: `18-kbd` (`2.0%` to `0.8%`) and `54-collapsible` (`1.3%` to `1.0%`).
One story leaves strict pass status: `12-rating` (`0.8%` to `2.5%`).
Nine legacy-stage stories show large layout drops, including `11-slider` (`-87.3 pp`), `13-stepper` (`-86.9 pp`), `05-toggle` (`-85.3 pp`), and `104-image` (`-85.1 pp`).
However, five migrated stories (`79-dialog`, `85-popover`, `31-number-input`, `38-date-picker`, `28-input`) retain a light blue-gray canvas tint, keeping `DiffPct` above `80%`.

## Strict Pass Counts Across Modes

The visual gate passes when `SSIM >= 0.990` and unrounded `DiffPct < 1.00%`.

| Mode | Total | Completed | Strict Pass | Share of Total | Baseline Pass | Net Delta |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Light Gallery | 84 | 82 | 8 | 9.5% | 7 | +1 |
| Dark Baseline | 12 | 11 | 0 | 0.0% | 0 | 0 |
| Interactive State | 10 | 10 | 0 | 0.0% | 0 | 0 |
| **All Modes** | **106** | **103** | **8** | **7.5%** | **7** | **+1** |

Eight interactive state captures run without Kit reference images and receive `INFO` status.
Only `95` completed captures (`82` Light, `11` Dark, `2` State) compare against golden Kit images.

## Bucketed Breakdown

### 84-Story Light Breakdown

| Bucket | Count | Share of 84 | Pre-Wave-1 | Notes |
| --- | ---: | ---: | ---: | --- |
| Strict Pass (`< 1.0%` and `SSIM >= 0.990`) | 8 | 9.5% | 7 | `46-clipboard`, `04-dropdown-button`, `53-breadcrumb`, `101-carousel`, `16-combobox`, `18-kbd`, `54-collapsible`, `76-alert-dialog` |
| Near Miss (`1.0%–3.0%`) | 15 | 17.9% | 15 | Spans `1.2%` (`17-command`, `24-toolbar`) to `3.0%` (`19-menu`); includes `12-rating` (`2.5%`) and `23-native-menu` (`1.3%`) |
| Medium (`3.0%–10.0%`) | 40 | 47.6% | 39 | Spans `3.1%` (`37-calendar`, `104-image`) to `9.8%` (`56-grid-layout`) |
| High (`> 10.0%`) | 19 | 22.6% | 23 | Spans `10.2%` (`29-textarea`) to `97.1%` (`79-dialog`) |
| Crashes / Errors | 2 | 2.4% | 0 | `77-attachment` (panic) and `55-dock` (surface error) |
| **Total** | **84** | **100.0%** | **84** | **8 PASS, 74 FAIL, 2 Blocked** |

Note that `54-collapsible` and `76-alert-dialog` both round to `1.0%` at one decimal place while remaining below `1.00%` unrounded.
Zero Light stories fall below `1.00%` `DiffPct` with `SSIM < 0.990`.

### Dark Baseline and State Breakdown

| Mode | Total | Strict Pass (`< 1.0%`) | Near Miss (`1.0%–3.0%`) | Medium (`3.0%–10.0%`) | High (`> 10.0%`) | Info (No Ref) | Crashes / Errors |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Dark Baseline | 12 | 0 | 2 | 5 | 4 | 0 | 1 |
| Interactive State | 10 | 0 | 0 | 0 | 2 | 8 | 0 |

In Dark mode, `10-switch` improves from `96.9%` to `6.3%` (`-90.6 pp`), and `68-data-table` improves from `72.1%` to `28.1%` (`-44.0 pp`).
In State mode, `76-alert-dialog` `default` rises from `15.0%` to `91.0%` (`+76.0 pp`) because the dialog is not visible in the capture.

## Blocking Crashes and Errors

1. **`77-attachment` (Light and Dark blocked)**:
   - Panics during Light render in `gpui::elements::div::Interactivity::on_hover` (`crates/gpui/src/elements/div.rs:702:9`).
   - Panic message: `calling on_hover more than once on the same element is not supported`.
   - Call site: `foundation_ui_native::desktop::host::interactive::group` (`backends/foundation_ui_native/src/desktop/host/interactive.rs:79:10`).
   - The crash also blocks `77-attachment` Dark baseline capture (`4.1%` Light and `4.0%` Dark in pre-Wave-1 baseline).

2. **`55-dock` (Light blocked)**:
   - Returns surface error on panel open.
   - Error message: `Surface error opening Dock: Unsupported desktop view operation: Desktop view cannot display control or data messages`.
   - Pre-Wave-1 baseline for `55-dock` was `4.8%` `DiffPct` (`SSIM 0.859`).

## Top 15 Remaining Highest-`DiffPct` Light Stories

All 15 entries come from verified Wave-1 triptych captures.

| Rank | Story | SSIM | DeltaE | DiffPct | Pre-Wave-1 | Verified Visual Root Cause |
| ---: | --- | ---: | ---: | ---: | ---: | --- |
| 1 | `79-dialog` | 0.807 | 6.29 | 97.1% | 91.4% | Kit sections render cleanly, but entire stage canvas keeps light blue-gray tint instead of pure white `#FFFFFF` |
| 2 | `85-popover` | 0.770 | 6.62 | 94.1% | 67.2% | Kit popover sections render, but stage canvas uses light blue-gray tint and dark-bordered open popover shifts sections down |
| 3 | `31-number-input` | 0.746 | 5.86 | 92.1% | 80.3% | Kit number-input cards render cleanly, but stage canvas keeps light blue-gray tint across the full background |
| 4 | `38-date-picker` | 0.775 | 6.18 | 90.7% | 82.6% | Framed pickers render, but stage keeps light blue-gray tint, date shows `2026/12/16` vs `2026/12/15`, and top bar shifts rows |
| 5 | `28-input` | 0.736 | 5.91 | 82.0% | 84.4% | Kit input cards render, but stage keeps light blue-gray tint and taller cards push lower `Content type` rows below crop |
| 6 | `60-virtual-list` | 0.627 | 6.62 | 69.9% | 24.8% | Virtual rows double in height (only `0..16` fit vs `0..32`), row striping washes out, and label shows `0..34` vs `0..0` |
| 7 | `63-scrollbar` | 0.857 | 5.07 | 69.2% | 1.7% | Rows `Item 0..12` lose alternating `#EFEFEF` fill and double in vertical height so `Item 13..22` clip off bottom |
| 8 | `69-tabs` | 0.645 | 6.60 | 56.4% | 81.3% | Kit tab strips render, but stage keeps light blue-gray tint and larger inter-section gaps push `Folder Tabs` off bottom |
| 9 | `86-progress` | 0.732 | 6.40 | 56.3% | 56.8% | Still renders legacy blue-tinted stage with inline percentage pills, size pills, and action buttons below circular ring |
| 10 | `68-data-table` | 0.429 | 8.35 | 28.6% | 57.9% | Uses full `5000 rows · 45 columns` table now, but wider `Name`/`Symbol`/`Chg` columns and taller rows fit only `0..15` vs `0..31` |
| 11 | `102-chart` | 0.677 | 7.94 | 23.3% | 23.3% | Initial frame at `t=0` shows blank `Visitors` area plot and blank `Traffic Sources` and `Browser Share` pie plots |
| 12 | `65-sidebar` | 0.712 | 4.04 | 19.3% | 77.8% | Renders two-pane Kit shell now, but defaults to `Home` instead of `Playground` and adds extra `Research` sidebar items |
| 13 | `107-theme-colors` | 0.708 | 3.92 | 18.6% | 19.9% | Right swatch checkerboard uses coarser tile pitch than Kit, and left tree row spacing shifts token groups slightly |
| 14 | `106-tag` | 0.658 | 6.26 | 18.0% | 8.6% | Section boxes gain shaded fill tint, vertical gaps expand, and an extra `Reset` button appears below `Colors` |
| 15 | `34-editor-diff` | 0.604 | 6.60 | 15.7% | 17.9% | Two-pane diff narrows code columns (clipping lines), uses different font metrics, and shifts `+`/`-` diff highlights vertically |

## Key Wave-1 Improvements and Regressions

### Largest Light Improvements

| Story | Pre-Wave-1 | Post-Wave-1 | Delta | Outcome |
| --- | ---: | ---: | ---: | --- |
| `11-slider` | 93.8% | 6.5% | -87.3 pp | Replaced legacy stage with Kit slider cards |
| `13-stepper` | 92.5% | 5.6% | -86.9 pp | Replaced legacy radio controls with numbered steppers |
| `05-toggle` | 90.2% | 4.9% | -85.3 pp | Replaced legacy blue stage with Kit toggle groups |
| `104-image` | 88.2% | 3.1% | -85.1 pp | Replaced local chart with Kit Rust/Python vector panels |
| `10-switch` | 79.4% | 6.2% | -73.2 pp | Replaced legacy blue tracks with Kit neutral switches |
| `65-sidebar` | 77.8% | 19.3% | -58.5 pp | Replaced flat buttons with two-pane sidebar shell |
| `08-radio` | 57.2% | 3.3% | -53.9 pp | Replaced legacy stage with Kit radio cards |
| `68-data-table` | 57.9% | 28.6% | -29.3 pp | Replaced 4-row table with 5000-row Stock DataTable |
| `69-tabs` | 81.3% | 56.4% | -24.9 pp | Replaced legacy bar with Kit tab sections |
| `18-kbd` | 2.0% | 0.8% | -1.2 pp | Reached Strict Pass (`SSIM 0.995`) |
| `54-collapsible` | 1.3% | 1.0% | -0.3 pp | Reached Strict Pass (`SSIM 0.995`) |

### Notable Regressions

| Story / State | Mode | Pre-Wave-1 | Post-Wave-1 | Delta | Observed Cause |
| --- | --- | ---: | ---: | ---: | --- |
| `76-alert-dialog` (`default`) | state | 15.0% | 91.0% | +76.0 pp | Modal does not appear in capture (`actual` shows closed page) |
| `63-scrollbar` | light | 1.7% | 69.2% | +67.5 pp | Rows lose `#EFEFEF` fill and double in vertical height |
| `60-virtual-list` | light | 24.8% | 69.9% | +45.1 pp | Virtual rows double in height and striping washes out |
| `85-popover` | light | 67.2% | 94.1% | +26.9 pp | Migrated layout exposes light blue-gray stage tint across 94% of pixels |
| `31-number-input` | light | 80.3% | 92.1% | +11.8 pp | Migrated layout exposes light blue-gray stage tint across 92% of pixels |
| `106-tag` | light | 8.6% | 18.0% | +9.4 pp | Section cards add tinted background, taller spacing, and `Reset` button |
| `38-date-picker` | light | 82.6% | 90.7% | +8.1 pp | Migrated layout exposes light blue-gray stage tint across 91% of pixels |
| `79-dialog` | light | 91.4% | 97.1% | +5.7 pp | Migrated layout exposes light blue-gray stage tint across 97% of pixels |
| `12-rating` | light | 0.8% (PASS) | 2.5% (FAIL) | +1.7 pp | Star row position shifts slightly and drops `SSIM` to `0.931` |

## Full Ranked Table of 82 Completed Light Stories

Rows sort from highest `DiffPct` to lowest `DiffPct`, then lowest `SSIM` first.
`77-attachment` and `55-dock` are omitted from this ranked table because both failed before capture completion.

| Rank | Story | Mode | SSIM | DeltaE | DiffPct | Pre-Wave-1 | Delta | Status |
| ---: | --- | --- | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | `79-dialog` | light | 0.807 | 6.29 | 97.1% | 91.4% | +5.7 pp | FAIL |
| 2 | `85-popover` | light | 0.770 | 6.62 | 94.1% | 67.2% | +26.9 pp | FAIL |
| 3 | `31-number-input` | light | 0.746 | 5.86 | 92.1% | 80.3% | +11.8 pp | FAIL |
| 4 | `38-date-picker` | light | 0.775 | 6.18 | 90.7% | 82.6% | +8.1 pp | FAIL |
| 5 | `28-input` | light | 0.736 | 5.91 | 82.0% | 84.4% | -2.4 pp | FAIL |
| 6 | `60-virtual-list` | light | 0.627 | 6.62 | 69.9% | 24.8% | +45.1 pp | FAIL |
| 7 | `63-scrollbar` | light | 0.857 | 5.07 | 69.2% | 1.7% | +67.5 pp | FAIL |
| 8 | `69-tabs` | light | 0.645 | 6.60 | 56.4% | 81.3% | -24.9 pp | FAIL |
| 9 | `86-progress` | light | 0.732 | 6.40 | 56.3% | 56.8% | -0.5 pp | FAIL |
| 10 | `68-data-table` | light | 0.429 | 8.35 | 28.6% | 57.9% | -29.3 pp | FAIL |
| 11 | `102-chart` | light | 0.677 | 7.94 | 23.3% | 23.3% | +0.0 pp | FAIL |
| 12 | `65-sidebar` | light | 0.712 | 4.04 | 19.3% | 77.8% | -58.5 pp | FAIL |
| 13 | `107-theme-colors` | light | 0.708 | 3.92 | 18.6% | 19.9% | -1.3 pp | FAIL |
| 14 | `106-tag` | light | 0.658 | 6.26 | 18.0% | 8.6% | +9.4 pp | FAIL |
| 15 | `34-editor-diff` | light | 0.604 | 6.60 | 15.7% | 17.9% | -2.2 pp | FAIL |
| 16 | `98-welcome` | light | 0.681 | 8.04 | 15.1% | 15.1% | +0.0 pp | FAIL |
| 17 | `108-shell` | light | 0.579 | 4.77 | 15.0% | 16.2% | -1.2 pp | FAIL |
| 18 | `67-table` | light | 0.682 | 3.57 | 10.7% | 9.7% | +1.0 pp | FAIL |
| 19 | `29-textarea` | light | 0.707 | 4.97 | 10.2% | 9.2% | +1.0 pp | FAIL |
| 20 | `56-grid-layout` | light | 0.735 | 3.02 | 9.8% | 9.3% | +0.5 pp | FAIL |
| 21 | `84-notification` | light | 0.775 | 2.36 | 9.7% | 7.9% | +1.8 pp | FAIL |
| 22 | `26-settings` | light | 0.744 | 3.55 | 9.4% | 7.8% | +1.6 pp | FAIL |
| 23 | `80-diff` | light | 0.780 | 3.39 | 9.4% | 12.1% | -2.7 pp | FAIL |
| 24 | `57-group-box` | light | 0.816 | 4.96 | 8.8% | 12.2% | -3.4 pp | FAIL |
| 25 | `50-description-list` | light | 0.744 | 4.34 | 8.7% | 8.7% | +0.0 pp | FAIL |
| 26 | `36-questionnaire` | light | 0.776 | 2.97 | 7.7% | 7.7% | +0.0 pp | FAIL |
| 27 | `81-hover-card` | light | 0.739 | 2.36 | 7.6% | 7.5% | +0.1 pp | FAIL |
| 28 | `40-color-picker` | light | 0.992 | 0.99 | 7.5% | 7.5% | +0.0 pp | FAIL |
| 29 | `66-status-bar` | light | 0.716 | 2.59 | 7.2% | 6.4% | +0.8 pp | FAIL |
| 30 | `35-form` | light | 0.744 | 2.21 | 7.1% | 6.7% | +0.4 pp | FAIL |
| 31 | `88-shimmer` | light | 0.788 | 2.20 | 6.6% | 6.6% | +0.0 pp | FAIL |
| 32 | `11-slider` | light | 0.814 | 2.64 | 6.5% | 93.8% | -87.3 pp | FAIL |
| 33 | `52-accordion` | light | 0.853 | 1.76 | 6.4% | 6.4% | +0.0 pp | FAIL |
| 34 | `33-editor` | light | 0.868 | 2.65 | 6.3% | 6.7% | -0.4 pp | FAIL |
| 35 | `10-switch` | light | 0.812 | 1.93 | 6.2% | 79.4% | -73.2 pp | FAIL |
| 36 | `59-list` | light | 0.831 | 2.77 | 6.1% | 7.3% | -1.2 pp | FAIL |
| 37 | `64-separator` | light | 0.799 | 1.58 | 6.0% | 6.0% | +0.0 pp | FAIL |
| 38 | `103-icon` | light | 0.807 | 1.65 | 6.0% | 6.3% | -0.3 pp | FAIL |
| 39 | `105-marker` | light | 0.823 | 1.71 | 5.9% | 6.3% | -0.4 pp | FAIL |
| 40 | `47-label` | light | 0.807 | 2.06 | 5.8% | 5.1% | +0.7 pp | FAIL |
| 41 | `30-input-group` | light | 0.803 | 1.46 | 5.7% | 5.3% | +0.4 pp | FAIL |
| 42 | `13-stepper` | light | 0.813 | 2.13 | 5.6% | 92.5% | -86.9 pp | FAIL |
| 43 | `82-message` | light | 0.846 | 2.29 | 5.6% | 6.5% | -0.9 pp | FAIL |
| 44 | `75-alert` | light | 0.955 | 1.55 | 5.6% | 5.6% | +0.0 pp | FAIL |
| 45 | `32-otp-input` | light | 0.796 | 1.26 | 5.5% | 5.1% | +0.4 pp | FAIL |
| 46 | `39-time-field` | light | 0.801 | 1.27 | 5.4% | 5.4% | +0.0 pp | FAIL |
| 47 | `58-layout-direction` | light | 0.847 | 2.09 | 5.4% | 5.9% | -0.5 pp | FAIL |
| 48 | `83-message-scroller` | light | 0.874 | 2.50 | 5.2% | 6.5% | -1.3 pp | FAIL |
| 49 | `14-pagination` | light | 0.790 | 1.51 | 5.0% | 4.0% | +1.0 pp | FAIL |
| 50 | `05-toggle` | light | 0.832 | 1.40 | 4.9% | 90.2% | -85.3 pp | FAIL |
| 51 | `15-select` | light | 0.851 | 0.90 | 4.8% | 3.3% | +1.5 pp | FAIL |
| 52 | `90-spinner` | light | 0.827 | 1.32 | 4.6% | 4.3% | +0.3 pp | FAIL |
| 53 | `92-empty` | light | 0.872 | 1.52 | 4.6% | 5.5% | -0.9 pp | FAIL |
| 54 | `70-tree` | light | 0.888 | 1.43 | 4.1% | 4.2% | -0.1 pp | FAIL |
| 55 | `91-tooltip` | light | 0.932 | 1.50 | 3.4% | 3.9% | -0.5 pp | FAIL |
| 56 | `87-sheet` | light | 0.889 | 0.80 | 3.3% | 4.2% | -0.9 pp | FAIL |
| 57 | `08-radio` | light | 0.903 | 1.03 | 3.3% | 57.2% | -53.9 pp | FAIL |
| 58 | `104-image` | light | 0.935 | 1.02 | 3.1% | 88.2% | -85.1 pp | FAIL |
| 59 | `37-calendar` | light | 0.940 | 1.07 | 3.1% | 3.1% | +0.0 pp | FAIL |
| 60 | `19-menu` | light | 0.957 | 0.85 | 3.0% | 3.1% | -0.1 pp | FAIL |
| 61 | `42-speech` | light | 0.909 | 0.72 | 2.9% | 3.3% | -0.4 pp | FAIL |
| 62 | `62-reveal-tab-focus` | light | 0.902 | 0.55 | 2.8% | 2.8% | +0.0 pp | FAIL |
| 63 | `12-rating` | light | 0.931 | 0.41 | 2.5% | 0.8% | +1.7 pp | FAIL |
| 64 | `61-resizable` | light | 0.934 | 0.62 | 2.4% | 2.4% | +0.0 pp | FAIL |
| 65 | `99-avatar` | light | 0.988 | 0.46 | 2.2% | 2.2% | +0.0 pp | FAIL |
| 66 | `02-button` | light | 0.981 | 0.55 | 1.8% | 1.8% | +0.0 pp | FAIL |
| 67 | `89-skeleton` | light | 0.923 | 0.88 | 1.7% | 1.9% | -0.2 pp | FAIL |
| 68 | `51-live-region` | light | 0.947 | 0.40 | 1.7% | 2.1% | -0.4 pp | FAIL |
| 69 | `78-bubble` | light | 0.995 | 0.33 | 1.4% | 1.4% | +0.0 pp | FAIL |
| 70 | `23-native-menu` | light | 0.976 | 0.28 | 1.3% | 0.9% | +0.4 pp | FAIL |
| 71 | `07-checkbox` | light | 0.993 | 0.25 | 1.3% | 1.3% | +0.0 pp | FAIL |
| 72 | `100-badge` | light | 0.995 | 0.29 | 1.3% | 1.3% | +0.0 pp | FAIL |
| 73 | `24-toolbar` | light | 0.982 | 0.36 | 1.2% | 1.1% | +0.1 pp | FAIL |
| 74 | `17-command` | light | 0.990 | 0.26 | 1.2% | 1.2% | +0.0 pp | FAIL |
| 75 | `76-alert-dialog` | light | 0.993 | 0.23 | 1.0% | 1.0% | +0.0 pp | PASS |
| 76 | `54-collapsible` | light | 0.995 | 0.20 | 1.0% | 1.3% | -0.3 pp | PASS |
| 77 | `16-combobox` | light | 0.995 | 0.15 | 0.8% | 0.8% | +0.0 pp | PASS |
| 78 | `18-kbd` | light | 0.995 | 0.14 | 0.8% | 2.0% | -1.2 pp | PASS |
| 79 | `101-carousel` | light | 0.994 | 0.15 | 0.6% | 0.6% | +0.0 pp | PASS |
| 80 | `53-breadcrumb` | light | 0.997 | 0.11 | 0.6% | 0.6% | +0.0 pp | PASS |
| 81 | `04-dropdown-button` | light | 0.995 | 0.15 | 0.5% | 0.5% | +0.0 pp | PASS |
| 82 | `46-clipboard` | light | 0.996 | 0.14 | 0.5% | 0.5% | +0.0 pp | PASS |

## Companion Table: 11 Dark Baselines and 10 State Captures

`77-attachment` Dark baseline did not run because the story panicked during Light capture.

| Story | Capture | Mode | SSIM | DeltaE | DiffPct | Pre-Wave-1 | Delta | Status |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | --- |
| `79-dialog` | `Dialog` | dark | 0.697 | 6.60 | 96.0% | 96.2% | -0.2 pp | FAIL |
| `68-data-table` | `DataTable` | dark | 0.427 | 10.07 | 28.1% | 72.1% | -44.0 pp | FAIL |
| `102-chart` | `Chart` | dark | 0.651 | 8.09 | 22.7% | 22.7% | +0.0 pp | FAIL |
| `26-settings` | `Settings` | dark | 0.729 | 4.24 | 10.7% | 8.8% | +1.9 pp | FAIL |
| `82-message` | `Message` | dark | 0.829 | 2.84 | 9.3% | 13.2% | -3.9 pp | FAIL |
| `35-form` | `Form` | dark | 0.690 | 4.00 | 8.2% | 8.0% | +0.2 pp | FAIL |
| `10-switch` | `Switch` | dark | 0.811 | 2.55 | 6.3% | 96.9% | -90.6 pp | FAIL |
| `75-alert` | `Alert` | dark | 0.960 | 1.62 | 5.3% | 5.3% | +0.0 pp | FAIL |
| `37-calendar` | `Calendar` | dark | 0.934 | 1.30 | 3.9% | 3.9% | +0.0 pp | FAIL |
| `02-button` | `Button` | dark | 0.980 | 0.63 | 2.0% | 2.0% | +0.0 pp | FAIL |
| `07-checkbox` | `Checkbox` | dark | 0.989 | 0.34 | 1.4% | 1.4% | +0.0 pp | FAIL |
| `76-alert-dialog` | `default` | state | 0.852 | 5.80 | 91.0% | 15.0% | +76.0 pp | FAIL |
| `76-alert-dialog` | `sync` | state | 0.806 | 4.13 | 28.6% | 28.5% | +0.1 pp | FAIL |
| `02-button` | `loading` | state | - | - | - | - | - | INFO |
| `02-button` | `pressed` | state | - | - | - | - | - | INFO |
| `16-combobox` | `open-default` | state | - | - | - | New | - | INFO |
| `16-combobox` | `open-footer` | state | - | - | - | New | - | INFO |
| `16-combobox` | `open-groups` | state | - | - | - | New | - | INFO |
| `24-toolbar` | `font-open` | state | - | - | - | - | - | INFO |
| `24-toolbar` | `size-menu` | state | - | - | - | - | - | INFO |
| `70-tree` | `expanded-selected` | state | - | - | - | - | - | INFO |
