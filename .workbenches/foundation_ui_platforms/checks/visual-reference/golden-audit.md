# Golden Visual Audit Against GPUI Kit

## Glossary

- **CIELAB Color Difference (`DeltaE`)**: Perceptual color distance metric between the rendered image and the golden reference.
- **Component Explorer (`Explorer`)**: Native desktop showcase binary that renders all Foundation User Interface (`UI`) panels.
- **Pixel Difference Percentage (`DiffPct`)**: Share of compared pixels whose Red-Green-Blue (`RGB`) channels differ beyond tolerance.
- **Right-to-Left (`RTL`)**: Reading direction that places trailing controls on the physical left edge.
- **Scalable Vector Graphics (`SVG`)**: Vector icon and illustration format rasterized on load.
- **Structural Similarity Index Measure (`SSIM`)**: Luminance, contrast, and structure similarity score where `1.000` is identical.
- **Simplified Technical English (`STE`)**: Controlled technical writing standard using short active sentences and one idea per sentence.
- **User Interface (`UI`)**: Visual controls, overlays, text, and layouts presented in the application window.

## Visual Baseline Summary

The full un-filtered baseline run executes `desktop_visual_compare` with `EWE_VISUAL_ENFORCE=0` against all `84` Gallery stories.
All `84` light captures, `12` dark captures, and `7` interactive state captures finish with zero crashes or missing targets.

### 84-Story Light Baseline Counts

The visual gate passes when `SSIM >= 0.990` and unrounded `DiffPct < 1.00%`.

| Bucket | Count | Share of 84 | Notes |
| --- | ---: | ---: | --- |
| Strict Pass (`DiffPct < 1.00%` and `SSIM >= 0.990`) | 7 | 8.3% | Includes `76-alert-dialog` (rounds to `1.0%` at one decimal) |
| Near Miss (`DiffPct < 1.00%`, `SSIM < 0.990`) | 1 | 1.2% | `23-native-menu` (`0.9%`, `SSIM 0.990` rounded below threshold) |
| `1.00%` to `2.99%` (`1-3%`) | 14 | 16.7% | Range spans `1.1%` (`24-toolbar`) to `2.8%` (`62-reveal-tab-focus`) |
| `3.00%` to `10.00%` (`3-10%`) | 39 | 46.4% | Range spans `3.1%` (`19-menu`) to `9.7%` (`67-table`) |
| Above `10.00%` (`> 10%`) | 23 | 27.4% | Range spans `12.1%` (`80-diff`) to `93.8%` (`11-slider`) |
| Missing or Errored | 0 | 0.0% | All `84` Gallery stories render and compare cleanly |
| **Total Gallery Stories** | **84** | **100.0%** | `7 PASS`, `77 FAIL` |

### Dark and Interactive State Counts

| Mode | Total | Strict Pass | `1-3%` | `3-10%` | `> 10%` | Info (No Ref) | Missing |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Dark baseline | 12 | 0 | 2 | 5 | 5 | 0 | 0 |
| Interactive state | 7 | 0 | 0 | 0 | 2 | 5 | 0 |

## Full Ranked Table of All 84 Stories

Rows sort from highest `DiffPct` to lowest `DiffPct`, then lowest `SSIM` first.

| Rank | Story | Mode | SSIM | DeltaE | DiffPct | Status | Primary visual defect |
| ---: | --- | --- | ---: | ---: | ---: | --- | --- |
| 1 | `11-slider` | light | 0.755 | 9.15 | 93.8% | FAIL | Legacy blue-tinted stage uses blue tracks instead of black and stacks inline controls |
| 2 | `13-stepper` | light | 0.777 | 7.67 | 92.5% | FAIL | Legacy blue-tinted stage renders plain radio controls instead of numbered circular steps |
| 3 | `79-dialog` | light | 0.796 | 6.38 | 91.4% | FAIL | Legacy blue-tinted stage shows raw draft input and stacked buttons instead of Kit cards |
| 4 | `05-toggle` | light | 0.786 | 7.09 | 90.2% | FAIL | Legacy blue-tinted stage adds inline size bar and shows all sections with blue fills |
| 5 | `104-image` | light | 0.858 | 8.37 | 88.2% | FAIL | Legacy blue-tinted stage replaces Kit Rust/Python SVG box with local icon and bar chart |
| 6 | `28-input` | light | 0.742 | 6.76 | 84.4% | FAIL | Legacy blue-tinted stage replaces Kit section cards with stacked raw input demo rows |
| 7 | `38-date-picker` | light | 0.756 | 7.07 | 82.6% | FAIL | Legacy blue-tinted stage renders inline buttons and raw draft text instead of framed pickers |
| 8 | `69-tabs` | light | 0.647 | 9.51 | 81.3% | FAIL | Legacy blue-tinted stage adds inline size/width pill bar above shifted tab strips |
| 9 | `31-number-input` | light | 0.742 | 6.07 | 80.3% | FAIL | Legacy blue-tinted stage renders external `Decrease` and `Increase` buttons outside inputs |
| 10 | `10-switch` | light | 0.752 | 6.79 | 79.4% | FAIL | Legacy blue-tinted stage uses blue pill tracks and adds inline size selector above cards |
| 11 | `65-sidebar` | light | 0.690 | 11.79 | 77.8% | FAIL | Legacy blue-tinted stage uses flat buttons and different layout instead of full sidebar shell |
| 12 | `85-popover` | light | 0.694 | 5.92 | 67.2% | FAIL | Legacy blue-tinted stage replaces sections with top button strip and bordered popup |
| 13 | `68-data-table` | light | 0.477 | 9.16 | 57.9% | FAIL | Renders 4-row custom demo table instead of 5000-row 45-column Kit Stock DataTable |
| 14 | `08-radio` | light | 0.817 | 4.79 | 57.2% | FAIL | Legacy blue-tinted stage adds inline size pills, `Reset example` button, and unboxed groups |
| 15 | `86-progress` | light | 0.709 | 6.56 | 56.8% | FAIL | Legacy blue-tinted stage adds inline percentage pills and `Start upload` action buttons |
| 16 | `60-virtual-list` | light | 0.562 | 4.18 | 24.8% | FAIL | Displays `Visible: 0..34` and thinner row borders so later rows shift upward |
| 17 | `102-chart` | light | 0.677 | 7.94 | 23.3% | FAIL | Initial capture shows blank `Visitors` area and blank `Traffic Sources` and `Browser Share` pies |
| 18 | `107-theme-colors` | light | 0.685 | 4.04 | 19.9% | FAIL | Left tree skips row borders and right checkerboard uses coarser tile pitch |
| 19 | `34-editor-diff` | light | 0.574 | 7.35 | 17.9% | FAIL | Different font metrics and diff gutter layout shift wrapped lines and bottom bar |
| 20 | `108-shell` | light | 0.544 | 5.37 | 16.2% | FAIL | Live quote data diverges (`AAPL.US` 214.29 vs 218.07) and scripts report `0/s` |
| 21 | `98-welcome` | light | 0.681 | 8.04 | 15.1% | FAIL | Heading size, badge style, and paragraph wrapping shift text blocks vertically downward |
| 22 | `57-group-box` | light | 0.762 | 7.96 | 12.2% | FAIL | `Filled` group box uses solid dark-gray card fill instead of light muted gray fill |
| 23 | `80-diff` | light | 0.763 | 4.17 | 12.1% | FAIL | Line wrapping inside code blocks and review comment position shift diff rows down |
| 24 | `67-table` | light | 0.734 | 2.71 | 9.7% | FAIL | Table column spacing, `Status` tag widths, and wrapped text rows shift height |
| 25 | `56-grid-layout` | light | 0.725 | 3.34 | 9.3% | FAIL | Top toolbar renders as full-row box above grid and cards split differently |
| 26 | `29-textarea` | light | 0.715 | 4.32 | 9.2% | FAIL | Different textarea height and inner toolbar padding shift `No Wrap` section down |
| 27 | `50-description-list` | light | 0.744 | 4.34 | 8.7% | FAIL | Cell text wrapping and row heights differ inside bordered description grid |
| 28 | `106-tag` | light | 0.906 | 2.21 | 8.6% | FAIL | Semantic tag background tints and `Colors` row wrapping width differ slightly |
| 29 | `84-notification` | light | 0.769 | 1.92 | 7.9% | FAIL | Top toolbar aligns left instead of right and type buttons use different background opacity |
| 30 | `26-settings` | light | 0.784 | 3.26 | 7.8% | FAIL | Top breadcrumb row alignment, left sidebar spacing, and row heights shift settings panel |
| 31 | `36-questionnaire` | light | 0.774 | 3.05 | 7.7% | FAIL | Radio option card wrapping and font size shift step heights and `Validation` card down |
| 32 | `81-hover-card` | light | 0.742 | 2.24 | 7.5% | FAIL | Section frame heights and underline/button padding shift trigger rows vertically |
| 33 | `40-color-picker` | light | 0.990 | 1.01 | 7.5% | FAIL | Preview slab and trigger square use shifted indigo color hue (`DeltaE 1.01`) |
| 34 | `59-list` | light | 0.817 | 3.18 | 7.3% | FAIL | Search input renders outside card border and row spacing compresses later sections |
| 35 | `35-form` | light | 0.767 | 2.04 | 6.7% | FAIL | `DatePicker` lacks trailing calendar icon and `ColorSelect` shrinks to half width |
| 36 | `33-editor` | light | 0.854 | 2.81 | 6.7% | FAIL | Editor code font spacing and bottom `Open related story` bar differ from Kit |
| 37 | `88-shimmer` | light | 0.783 | 2.16 | 6.6% | FAIL | Section box heights and shimmer text contrast/sweep phase differ slightly |
| 38 | `82-message` | light | 0.837 | 3.03 | 6.5% | FAIL | Bubble width limits cause multi-line wrap and shift sender/status rows vertically |
| 39 | `83-message-scroller` | light | 0.840 | 3.13 | 6.5% | FAIL | Top toolbar renders full-width buttons and `New Chat` box height shifts messages |
| 40 | `66-status-bar` | light | 0.776 | 1.97 | 6.4% | FAIL | Center alignment rule and spacing inside `Alignment` status bars differ from Kit |
| 41 | `52-accordion` | light | 0.853 | 1.75 | 6.4% | FAIL | Inner line height of expanded `Account Settings` copy shifts lower rows slightly |
| 42 | `103-icon` | light | 0.786 | 1.79 | 6.3% | FAIL | Button group spacing and card heights shift lower icon rows vertically |
| 43 | `105-marker` | light | 0.813 | 1.83 | 6.3% | FAIL | Marker rule wrapping, center alignment, and spinner glyph stroke thickness differ |
| 44 | `64-separator` | light | 0.799 | 1.58 | 6.0% | FAIL | Section card padding and dashed divider pitch shift lower cards vertically |
| 45 | `58-layout-direction` | light | 0.827 | 2.30 | 5.9% | FAIL | RTL `Arabic Form` slider uses blue track and action buttons sit higher |
| 46 | `75-alert` | light | 0.955 | 1.55 | 5.6% | FAIL | `Unable to process your payment` card text wraps differently and shifts `Banner` |
| 47 | `92-empty` | light | 0.859 | 2.13 | 5.5% | FAIL | `Outline` empty box renders extra `"Hard drive"` heading and dark-filled primary button |
| 48 | `39-time-field` | light | 0.801 | 1.27 | 5.4% | FAIL | `Invalid` state shows neutral border without red focus/error border and minor box shifts |
| 49 | `30-input-group` | light | 0.824 | 1.33 | 5.3% | FAIL | Inner block padding inside `Alignment` cards shifts `Block start` and `Block end` |
| 50 | `32-otp-input` | light | 0.814 | 1.16 | 5.1% | FAIL | Cell width and vertical margin inside `Grouping` and `Custom size` shift rows |
| 51 | `47-label` | light | 0.857 | 1.72 | 5.1% | FAIL | Right column alignment and missing checkbox fill on `Highlighting` shift section height |
| 52 | `55-dock` | light | 0.859 | 2.09 | 4.8% | FAIL | Font rendering and border divider widths create slight text offset across dock panes |
| 53 | `90-spinner` | light | 0.839 | 1.14 | 4.3% | FAIL | Custom spinner SVG stroke angles and colored glyph tint differ slightly from Kit |
| 54 | `87-sheet` | light | 0.840 | 1.39 | 4.2% | FAIL | Adds full-width `Reset sample` button below `Focus back test` and shifts cards |
| 55 | `70-tree` | light | 0.884 | 1.52 | 4.2% | FAIL | Displays static `gpui-component` sample nodes instead of live Kit repo directory entries |
| 56 | `77-attachment` | light | 0.978 | 0.76 | 4.1% | FAIL | `design-assets.zip` shows spinner while reference shows neutral circle and card height shifts |
| 57 | `14-pagination` | light | 0.940 | 0.93 | 4.0% | FAIL | `Visible Pages` and `Disabled` render light-blue button fills instead of muted neutral fills |
| 58 | `91-tooltip` | light | 0.919 | 1.93 | 3.9% | FAIL | `Search` uses outline style instead of black primary and controls use blue check fills |
| 59 | `42-speech` | light | 0.900 | 0.86 | 3.3% | FAIL | Card spacing and vertical padding push second input section slightly downward |
| 60 | `15-select` | light | 0.960 | 0.72 | 3.3% | FAIL | `Search and clear` trigger shrinks by `32px` and `Disabled` trigger has blue fill |
| 61 | `37-calendar` | light | 0.940 | 1.07 | 3.1% | FAIL | Highlighted date is `Dec 16, 2026` (`CalendarToday`) instead of `Dec 15, 2026` |
| 62 | `19-menu` | light | 0.950 | 0.86 | 3.1% | FAIL | Button group spacing inside `Popup Menu` and card padding shift triggers slightly |
| 63 | `62-reveal-tab-focus` | light | 0.902 | 0.55 | 2.8% | FAIL | Label and input horizontal alignment inside scroll box differs by several pixels |
| 64 | `61-resizable` | light | 0.934 | 0.62 | 2.4% | FAIL | Pane label vertical offsets inside nested split rectangles differ by a few pixels |
| 65 | `99-avatar` | light | 0.988 | 0.46 | 2.2% | FAIL | Subpixel image scaling and badge/avatar circle antialiasing create edge deltas |
| 66 | `51-live-region` | light | 0.935 | 0.57 | 2.1% | FAIL | Button group center offset inside `Polite` and `Assertive` cards differs slightly |
| 67 | `18-kbd` | light | 0.955 | 0.82 | 2.0% | FAIL | Keycap pill widths and subtle border contrast shift centered shortcut rows |
| 68 | `89-skeleton` | light | 0.919 | 0.82 | 1.9% | FAIL | `Card` skeleton box sizing shifts slightly and extra `Reset sample` button appears below |
| 69 | `02-button` | light | 0.981 | 0.55 | 1.8% | FAIL | `Progress` dark button contrast and icon spacing vary slightly across button groups |
| 70 | `63-scrollbar` | light | 0.987 | 0.32 | 1.7% | FAIL | Alternating row background stripe cadence and right scrollbar thumb visibility differ |
| 71 | `78-bubble` | light | 0.995 | 0.33 | 1.4% | FAIL | Subpixel font shaping and reaction pill widths cause minor border edge differences |
| 72 | `54-collapsible` | light | 0.990 | 0.30 | 1.3% | FAIL | Font rasterization and chevron stroke antialiasing sit just above `1.00%` `DiffPct` |
| 73 | `07-checkbox` | light | 0.993 | 0.25 | 1.3% | FAIL | Font shaping and link underline offset push `DiffPct` above `1.00%` |
| 74 | `100-badge` | light | 0.995 | 0.29 | 1.3% | FAIL | Badge overlay circle borders and numeric counter rasterization differ at subpixel edges |
| 75 | `17-command` | light | 0.992 | 0.23 | 1.2% | FAIL | Shortcut key text hints lack `<Kbd>` pill boxes and list item spacing shifts |
| 76 | `24-toolbar` | light | 0.984 | 0.30 | 1.1% | FAIL | Toolbar item icon padding and font hinting exceed `1.00%` `DiffPct` slightly |
| 77 | `76-alert-dialog` | light | 0.993 | 0.23 | 1.0% | PASS | Closed gallery layout matches Kit closely (`DiffPct < 1.00%` unrounded); open states fail |
| 78 | `23-native-menu` | light | 0.990 | 0.24 | 0.9% | FAIL | Subpixel font kerning and section height difference put `SSIM` just under `0.990` |
| 79 | `12-rating` | light | 0.992 | 0.21 | 0.8% | PASS | Disabled middle green stars are slightly lighter than Kit reference |
| 80 | `16-combobox` | light | 0.995 | 0.15 | 0.8% | PASS | Closed gallery matches Kit within subpixel rasterization margins |
| 81 | `101-carousel` | light | 0.994 | 0.15 | 0.6% | PASS | Visible `Basic` section matches Kit; lower `Custom controls` clips past viewport |
| 82 | `53-breadcrumb` | light | 0.997 | 0.11 | 0.6% | PASS | Subpixel font kerning only |
| 83 | `04-dropdown-button` | light | 0.995 | 0.15 | 0.5% | PASS | Subpixel font kerning only |
| 84 | `46-clipboard` | light | 0.996 | 0.14 | 0.5% | PASS | Subpixel font kerning only |

### Companion Table: 12 Dark Baselines and 7 Interactive State Captures

| Story | Capture | Mode | SSIM | DeltaE | DiffPct | Status | Primary visual defect |
| --- | --- | --- | ---: | ---: | ---: | --- | --- |
| `10-switch` | `Switch` | dark | 0.661 | 8.15 | 96.9% | FAIL | Dark canvas inherits light-blue-gray legacy surface tint instead of dark theme tokens |
| `79-dialog` | `Dialog` | dark | 0.695 | 7.34 | 96.2% | FAIL | Legacy layout diverges in dark mode and shows raw draft field plus stacked buttons |
| `68-data-table` | `DataTable` | dark | 0.489 | 11.02 | 72.1% | FAIL | Renders 4-row mini demo instead of 5000-row 45-column Kit dark table |
| `102-chart` | `Chart` | dark | 0.651 | 8.09 | 22.7% | FAIL | Initial frame shows blank `Visitors` area and blank `Traffic Sources` and `Browser Share` pies |
| `82-message` | `Message` | dark | 0.811 | 3.89 | 13.2% | FAIL | Dark bubble fills and multi-line wrapping shift card geometry vertically |
| `26-settings` | `Settings` | dark | 0.771 | 3.76 | 8.8% | FAIL | Top toolbar offset and dark divider/group heights shift lower sections |
| `35-form` | `Form` | dark | 0.707 | 3.82 | 8.0% | FAIL | `DatePicker` lacks trailing calendar icon and `ColorSelect` uses half width |
| `75-alert` | `Alert` | dark | 0.960 | 1.62 | 5.3% | FAIL | Alert card text wrapping pushes `Banner` alerts down in dark mode |
| `77-attachment` | `Attachment` | dark | 0.973 | 0.82 | 4.0% | FAIL | `design-assets.zip` shows spinner and card padding shifts lower rows |
| `37-calendar` | `Calendar` | dark | 0.934 | 1.30 | 3.9% | FAIL | Active date renders `Dec 16, 2026` instead of `Dec 15, 2026` |
| `02-button` | `Button` | dark | 0.980 | 0.63 | 2.0% | FAIL | Dark `Progress` button tint and icon spacing differ slightly |
| `07-checkbox` | `Checkbox` | dark | 0.989 | 0.34 | 1.4% | FAIL | Subpixel font shaping and checkbox icon contrast differ slightly |
| `76-alert-dialog` | `sync` | state | 0.810 | 4.10 | 28.5% | FAIL | Modal centers vertically (`0x0000000D` faint backdrop) instead of `10vh` top offset with `dialog_shadow` |
| `76-alert-dialog` | `default` | state | 0.842 | 2.49 | 15.0% | FAIL | Modal centers vertically with weak border shadow and faint overlay instead of `10vh` top offset |
| `02-button` | `pressed` | state | - | - | - | INFO | No Kit reference capture in manifest |
| `02-button` | `loading` | state | - | - | - | INFO | No Kit reference capture in manifest |
| `24-toolbar` | `size-menu` | state | - | - | - | INFO | Menu renders `.popup-dropdown` ring and shadow cleanly; no Kit reference image |
| `24-toolbar` | `font-open` | state | - | - | - | INFO | Menu opens upward (`popup-bottom-left` bug) above `Inter` instead of downward (`popup-top-left`) |
| `70-tree` | `expanded-selected` | state | - | - | - | INFO | No Kit reference capture in manifest |

## Systemic Popup, Tooltip, and Overlay Mismatches vs `gpui-kit`

This section groups every verified popup, tooltip, overlay, chart, and carousel divergence by shared root cause.
All comparisons reference live `gpui-kit` code at `/Volumes/MacSSD/GitSources/src.Rust/src.gpui/gpui-kit` and our workspace code.

### Group A: Shared Popup Frame Surface, Border, Shadow, and Offset (`Popover`, `Menu`, `Select`, `Combobox`, `ColorPicker`, `HoverCard`)

1. **Non-dropdown popups use opaque `#776985` border, `p_2`, and zero shadow**:
   - `gpui-kit` defines `ThemeStyled::popover_style` (`crates/component/src/styled.rs:195-204`).
   - `popover_style` paints `bg(theme.popover)`, `text_color(theme.popover_foreground)`, `rounded(theme.radius)`, no CSS border, a 1px translucent `popover_ring` (`foreground.alpha(0.1)`), and halved-Gaussian `popover_shadow` (`blur 3px/2px`).
   - `foundation_ui_native` (`desktop/host.rs:2754-2790`) wraps every non-menu popup in `rounded_md().border_1().border_color(0x0077_6985 / 0x0027_272A).p_2()` with no shadow unless `.popup-dropdown` or `.hover-card` is present.
   - `Select` (`pickers/select.rs:845`), `Popover` (`components/overlays.rs:1639`), `ColorPicker` (`components/fields/color_select.rs:1108`), and `Menu` (`components/menus.rs:781` outside `Dropdown`) omit `popup-dropdown`, so all inherit the purple-gray `#776985` or `#e5e5e5` border and lack `popover_shadow`.
   - Fix target: `host.rs::popup_placement` and `host/popup.rs::dropdown` should unify around `popover_style` without `#776985` borders. Use theme `radius`, the translucent ring, and `popover_shadow`. Apply `p_3` for `Popover`/`HoverCard`/`DatePicker`, `p_1` for `PopupMenu`, and `p_0` for `Select`/`Combobox`.

2. **`HoverCard` uses unhalved `shadow_md()` haze and `rounded_lg()`**:
   - `gpui-kit::HoverCard` (`crates/component/src/hover_card.rs:150`) calls `Popover::render_popover_content`, which applies `popover_style(cx).p_3()` (`theme.radius` and `popover_shadow`).
   - `foundation_ui_native` (`host.rs:2784-2790`) overrides `.hover-card` with `rounded_lg()`, opaque `#E5E5E5` border, and `shadow_md()` (which produces a double-sigma wide gray haze in GPUI).

3. **Zero trigger gap on `Popover` and dropped offset in `popup-bounded` mode**:
   - `gpui-kit::Popover` (`crates/component/src/popover.rs:344`) offsets by `0.25rem` (`4px`), plus `0.375rem` (`6px`) when `arrow` is enabled; `dropdown_popup` (`popover.rs:34`) uses `6px`.
   - `foundation_ui_native` (`host/popup.rs:41-55`) gives non-dropdown `Popover` and `Tooltip` `offset = (0, 0)`.
   - `popup.rs:256-269` skips `popup.offset` completely when `.popup-bounded` is present.

4. **Inverted vertical anchor polarity (`ToolbarSelect` opens upward)**:
   - `gpui-kit::Anchor::TopLeft` means the popup top-left attaches below the trigger (`popover.rs:144`).
   - `ToolbarSelect` (`components/toolbar.rs:662`) passes `popup-bottom-left`, which `host/popup.rs:255` resolves to `trigger_edge = TopLeft`, opening `font-open` (`24-toolbar`) upward over the trigger and section text.

5. **`Combobox` outer `p_2` padding and missing outside-click dismiss**:
   - `gpui-kit::Combobox` (`crates/component/src/combobox.rs:699`) puts `popover_style(cx)` directly around `List` with zero outer padding so search bars and highlighted rows reach the panel edge, and attaches `on_mouse_down_out` (`combobox.rs:582`).
   - `foundation_ui::Combobox` (`pickers/combobox.rs:914-921`) renders inside `host.rs` `p_2()` (8px outer frame) and omits `dismiss-on-trigger` (`host/overlay_input.rs:172` only registers `on_mouse_down_out` when `dismiss-on-trigger` is present).

6. **`Popover` arrow renders Unicode glyph instead of seamless canvas triangle; `Explorer` adds `Close` button**:
   - `gpui-kit::Popover` (`crates/component/src/popover.rs:378-430`) paints a filled triangle plus seamless join quad and ring stroke via `canvas(...)` and includes no close button.
   - `foundation_ui::Popover::tip` (`overlays.rs:1605-1635`) renders `"▲"`/`"▼"`/`"◀"`/`"▶"` text, and `panels/overlays.rs:568` injects an extra `"Close"` button into every popover.

7. **Missing `.popup-primary` theme rule in `native-theme.json` and extra `Select` `"Close"` button + `Radio` rows**:
   - `panels/overlays.rs:554` applies `"popup-primary"`, which is missing from `native-theme.json` and falls back to hardcoded `0x3B53D1` and `shadow_2xl` in `host.rs:2778`.
   - `Select` (`pickers/select.rs:820-942`) renders `Radio` rows and appends a `CancelButton` `"Close"`, whereas `gpui-kit::Select` (`select.rs:536`) renders clean rows with trailing checkmarks and no close button.

### Group B: Tooltip Split Architecture, Styling, Placements, Shortcuts, and Timing (`Tooltip`, `DropdownButton`)

1. **Two incompatible tooltip implementations and missing `.tooltip` theme rule**:
   - `Tooltip` (`overlays.rs:2920`) uses `popup-anchor-*` + `desktop-overlay-trigger`, while `DropdownButton::with_primary_tooltip` (`menus.rs:1265`) and `Attachment` use inline `hover-tooltip att-tooltip` (`host/interactive.rs`).
   - `.tooltip` does not exist in `native-theme.json`, and `host.rs::popup_placement` has no `.tooltip` branch, so `Tooltip` inherits `#776985` border, `p_2`, `0px` gap, and no shadow.
   - `.att-tooltip` in `native-theme.json` draws an inverted dark `#171717` (`#fafafa` in dark) pill with `4px` radius and `6px` padding.
   - `gpui-kit::Tooltip` (`crates/component/src/tooltip.rs:106-135`) uses `popover` background, `popover_foreground` text, `border` color, `shadow_md()`, `rounded(radius)`, `py_0p5 px_2`, `text_sm`, and `m_3` (`12px`) margin.

2. **Wrong `Tooltip` placements, concatenated shortcut strings, and missing grace/animations**:
   - `panels/tooltip_examples.rs:113-135` sets `RightCenter` on `Search`, `TopCenter` on `Info`, and `LeftCenter` on `Hover me`, inverting `gpui-kit/crates/story/src/stories/tooltip_story.rs` (`Placement::Left`, `Bottom`, `Right`).
   - `tooltip_examples.rs:121` appends `"  Control+Shift+Delete"` into plain text instead of rendering `Kbd` (`tooltip.rs:138`).
   - `host/overlay_input.rs` lacks `TooltipDefaults` 300ms warm-switch grace period, 150ms `Enter` slide-Y+fade (`tooltip.rs:229`), and 200ms horizontal `Switch` slide+resize (`tooltip.rs:202`).

### Group C: Modal Geometry, Backdrop, Elevation, and Legacy Panels (`Dialog`, `AlertDialog`, `Sheet`, `Command`)

1. **`AlertDialog` and `Dialog` center vertically with weak backdrop and wrong shadow/border**:
   - `gpui-kit` `Dialog` and `AlertDialog` (`crates/component/src/dialog/dialog.rs:514, 718, 868`) default to `width = 448px` and `margin_top = 10%` of viewport height. They use `radius_lg`, `p = 16px`, strong `dialog_shadow` (`blur 25/10`), and `theme.overlay` backdrop.
   - In `native-theme.json`, `.kit-confirm-modal` omits `modal-top-share: "0.1"`, uses `modal-overlay: "#0000000D"` (5% alpha), and sets `box-shadow: "small"`.
   - `host.rs::modal_edge_alignment` (`host.rs:2540`) centers modals without `modal-top-share`, directly causing `76-alert-dialog` `state-default` (`15.0%` diff) and `state-sync` (`28.5%` diff) failures.
   - `79-dialog` uses `.explorer-share-modal` (`width: 480`, `padding: 24`, `border-radius: 20`, `border-color: #DEE5F1`) and a legacy custom panel layout (`panels/dialog.rs`) instead of Kit sections.

2. **`Sheet` covers title bar, omits `shadow_xl()`, draws 4-sided borders, and lacks slide motion**:
   - `gpui-kit::Sheet` (`crates/component/src/sheet.rs:163, 202-215, 268`) offsets top by `TITLE_BAR_HEIGHT` (`34px`), uses `shadow_xl()`, draws only the inner edge border (`border_l_1`/`r`/`t`/`b`), and slides `-100px -> 0px` over `150ms`.
   - In `native-theme.json`, `.kit-sheet-modal` sets `border-width: 1` on all four sides, omits `box-shadow`, and inherits `host.rs` purple `0x261A_3161` modal overlay (`host.rs:2613`).
   - `host.rs::modal_edge_alignment` (`host.rs:2530-2539`) places sheets from `y = 0` without `TITLE_BAR_HEIGHT` inset and without enter/exit slide animation.

3. **`Command` uses inline border without shadow, centered modal, and text-only shortcuts**:
   - `Command` dialog (`pickers/command.rs:699-708`) reuses `.kit-confirm-modal` (centered, small shadow, faint `#0000000D` overlay) instead of `Dialog` defaults (`10vh`, `dialog_shadow`).
   - Shortcut hints and footer hints (`17-command`) render styled text (`command-key`) instead of bordered `<Kbd>` pills (`command_story.rs:230`).

### Group D: Inline Controls Masquerading as Pickers and Out-of-Date Showcase Panels (`DatePicker`, `ColorPicker`)

1. **`DatePicker` opens centered modal `Dialog` instead of anchored `dropdown_popup`**:
   - `gpui-kit::DatePicker` (`crates/component/src/time/date_picker.rs:765-915`) renders a framed clickable field with a trailing Calendar icon or clear icon. It opens `dropdown_popup` (`popover_style`, `p_3`, optional left presets, `Calendar`, and optional `TimeField`), and dismisses on `on_mouse_down_out`.
   - `foundation_ui::DatePicker` (`components/fields.rs:845`, `panels/forms_samples.rs`) renders a push button, raw draft date strings, and external preset buttons. It opens a centered modal `Dialog` on click, including inside `sheet_examples.rs::render_dob_picker`.
   - `panels/forms_samples.rs` wraps `38-date-picker` in a legacy blue-tinted stage with inline `XSmall..Large` pills and `"Changes: 0"` debug text (`82.6%` diff).

2. **`ColorPicker` uses shifted Indigo swatch (`#6366F1` `DeltaE 1.01`) and omits `p_3` / `popover_style` popup shell**:
   - `40-color-picker` matches Kit geometry closely (`SSIM 0.990`), but its initial indigo swatch produces `DiffPct 7.5%` across the large preview block and square trigger.
   - Its open popup (`color_select.rs:1108`) uses generic `Popover` (`host.rs` `#776985` border, `p_2`, `0px` gap) and skips `gpui-kit` `ColorPicker` smooth HSL slider tracks when switching tabs.

### Group E: Interactive Overlays Inside Visual Components (`Chart`, `Carousel`, `Notification`, `Menu`)

1. **`Chart` initial reveal clips `Visitors` and `Pie` plots blank; non-bar tooltips miss `popover_style` and cursor tracking**:
   - In `102-chart`, `ChartReplayState` starts at `t=0`. Therefore `Visitors` (`AreaChart`), `Traffic Sources` (`PieChart`), and `Browser Share` (`PieChart`) clip to empty plots (`23.3%` light, `22.7%` dark).
   - `host/drawing/guide.rs:252-298, 318` enables `cursor_tracking` and `deferred_tooltip` (`bar_popover_panel` matching `popover_style`) ONLY for bar and stacked-band charts.
   - `series_panel` (line, area, pie, radar, candlestick, and sankey in `guide.rs:265-296, 580-619`) uses custom colors (`0x1C2030`/`0x222534`) and `shadow_sm()` with no hairline ring. It uses `px_2 py_1` instead of `p_2` and draws circular dots instead of `rounded(3px)` squares. It drops all swatches when `datum.dots.len() > 1` and renders inline instead of `deferred(...)` when `self.highlight` is `None`.

2. **`Carousel` control button styling, missing `radius_full`, and missing scroll edge fade mask**:
   - `gpui-kit::Carousel` (`crates/component/src/carousel/carousel.rs:640, 815`) renders `CarouselPrevious`/`CarouselNext` with `.rounded_full_style(cx)` and renders `CarouselScrollMask` (`carousel.rs:425`).
   - `.kit-carousel-button` in `native-theme.json` sets `border-radius: 6` instead of pill/circular ends (`rounded_full_style`), and `host/carousel_track.rs` renders no scroll fade mask.

3. **`Notification` toolbar alignment, type button fills, and title-bar stack top offset**:
   - In `84-notification`, `panels/notification_gallery.rs` aligns the top toolbar left instead of right (`7.9%` diff) and uses mismatched button tint opacity.
   - At runtime, `host/toast_stack.rs:297` hardcodes top offset `50px` (`TITLE_BAR_HEIGHT + 16px`), `382px` width, and `9.55`/`19.1` depth steps. Meanwhile `.notification-card` sets `box-shadow: medium` instead of halved `toast_shadow` (`styled.rs:94`).

4. **`Menu` omits `popover_shadow` on standard/context/submenu panels and uses un-bled separators**:
   - `gpui-kit::PopupMenu` (`crates/component/src/menu/popup_menu.rs:2025, 1600`) applies `popover_style(cx)` (`popover_shadow` + hairline ring) to all root, context, and submenu panes, and uses `.mx_neg_1()` so separators span full menu width.
   - `panels/settings_samples/menu/view.rs` only sets `MenuPopupPlacement::Dropdown` on toolbar menus; `Menu`, `ContextMenu`, `Scrollable`, and `Branch` menus use `.kit-menu-popup` (`border_1 #e5e5e5`, no shadow) and inset `.kit-menu-rule` separators.
