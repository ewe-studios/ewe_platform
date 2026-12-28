# Chart gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/13-chart.jpg)
- [View 2](../../../../design/explorer-review/reference/light/13-chart-page2.jpg)
- [View 3](../../../../design/explorer-review/reference/light/13-chart-page3.jpg)
- [View 4](../../../../design/explorer-review/reference/light/13-chart-page4.jpg)
- [View 5](../../../../design/explorer-review/reference/light/13-chart-page5.jpg)
- [View 6](../../../../design/explorer-review/reference/light/13-chart-page6.jpg)
- [View 7](../../../../design/explorer-review/reference/light/13-chart-page7.jpg)
- [View 8](../../../../design/explorer-review/reference/light/13-chart-page8.jpg)
- [View 9](../../../../design/explorer-review/reference/light/13-chart-page9.jpg)
- [View 10](../../../../design/explorer-review/reference/light/13-chart-page10.jpg)
- [View 11](../../../../design/explorer-review/reference/light/13-chart-page11.jpg)
- [View 12](../../../../design/explorer-review/reference/light/13-chart-page12.jpg)
- [View 13](../../../../design/explorer-review/reference/light/13-chart-page13.jpg)
- [View 14](../../../../design/explorer-review/reference/light/13-chart-page14.jpg)
- [View 15](../../../../design/explorer-review/reference/light/13-chart-page15.jpg)
- [View 16](../../../../design/explorer-review/reference/light/13-chart-page16.jpg)
- [View 17](../../../../design/explorer-review/reference/light/13-chart-page17.jpg)

[Expected chart values](values.md) cover each displayed series.

[Dark appearance · 13-chart](../../../../design/explorer-review/reference/dark/13-chart.jpg)

## Compare results

Use the [measured positions and source rules](visuals.md) in Local and signed Server modes.
Check all 96 gallery examples in each mode. Count 48 individual scenarios and 48 outline rows.
The three outlines cover six widths, 38 pointer examples and four row counts.
Check the two base scenarios and one styled scenario separately.
Count each feature example once, even when several tests contribute evidence.
Use the Chart module under `backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/chart`.
Record each failure with the card, expected result, actual result, mode and capture.
Check all remaining visual details by direct comparison. A file digest cannot verify rendering.

The driver locates named card parts and reads plot marks and icon sources.
Compare the actual tooltip text with each feature example. Keep every required line break.
Use the keyboard summary as a separate reading.

## Coverage review on 21 December 2026

The [coverage table](coverage.tsv) maps 96 gallery examples and three base or styling examples.
The first two line columns refer to the named feature document.
Test paths start in `tests/acceptance/controls/chart` under the Explorer example.
The published column uses revision `896a9d570`. The working column includes [annual guides](annual-guides.md) and monthly pointer readings.
This comparison checks source assertions. It does not record passing tests.

| Working gallery mapping | Examples |
| --- | ---: |
| Covered | 91 |
| Partial | 5 |
| Missing | 0 |

Five scenarios cover the [six drawings under review](../../features/03-story.md#compare-the-original-kit-drawings).
The monthly scenario covers both Active Subscriptions and Deploys.
Keep each row partial until its checks cover the new drawing requirements.
Record the native comparison separately for each card and mode.

Both [base checks](../../features/01-base.md#independent-input-examples) now cover their examples.
The [styled check](../../plans/02-styled-component.md#compare-net-cash-flow-through-a-resize) covers the sign and placement of Net Cash Flow.

### Check the shared zero line

Run this command in the repository root.

```sh
cargo test --locked -p component_explorer --features desktop-headless-acceptance --test desktop_headless cash_flow_at_both_widths
```

Use the [monthly values](values.md#monthly-metrics) and [page 7](../../../../design/explorer-review/reference/light/13-chart-page7.jpg).
Both desktop modes measure the detail pane at 607 and 608 pixels.
The driver reveals Net Cash Flow, reads it twice, changes the theme and repeats both widths.
Check the heading and the twelve amounts in the summary, labels and accessibility tree.
Compare all twelve bars with the January scale. A surplus rises above zero. A deficit falls below zero.
Reject a separate origin for June or August, even when the labels remain correct.
Use the [sign color check](#compare-the-monthly-sign-colors) for the legend, labels and pointer amounts.

### Read the base summaries

Run this command at the repository root. It needs no window or theme.

```sh
cargo test --locked -p foundation_ui --features components --test acceptance chart::
```

The [base plan](../../plans/01-base.md#read-summaries-before-hover) links both source tables and reference images.
Use the two scenarios under `backends/foundation_ui/tests/acceptance/chart`.

| Example | Input | Expected reading |
|---|---|---|
| B1 | Replace Alpha Performance 88 with 94. | Read 94 and Beta 72. Keep the other ten scores and the cash summary unchanged. |
| B2 | Subtract expenses from revenue before hover. | Read January 9000, June −900 and August −600. |

Read each summary twice. Compare both readings and the caller data.

### Desktop checks
See the [two annual tooltips and preview independence](annual-guides.md).
 The 2025 value stays on one line. The 2024 value uses two lines.
Keep the 38 pointer examples separate. Check the expected value for each card before testing pointer exit.

## Chart Replay

[Review the Replay checks and their limits](replay.md).

See the [38-card data comparison and Visitors results](data-review.md).

See the [19 sector values and four pointer checks](round.md).

See the [five solid bar examples and their source totals](solid-bars.md).

See the [six shaded charts and pointer readings](gradients.md).

The [price checks](prices.md) cover the intraday trace and all four daily candle cards.


See the [six dimensions and 24 radar tooltips](radar.md).

See the [seven monthly examples and the two revenue comparisons](monthly-lines.md).

## Monthly Revenue and Net Cash Flow

See the [monthly amounts](values.md#monthly-metrics) and [pointer examples](../../features/03-story.md#scenarios).
Run each case in both desktop modes.
Point inside the indicated column. Compare the two painted lines exactly.
The signed summary retains the full amounts. The pointer uses the compact amount.

| Scenario | Column | First line | Second line |
| --- | --- | --- | --- |
| `january_revenue` | Monthly Revenue, January | Jan | Revenue 38400 |
| `january_cash_flow` | Net Cash Flow, January | Jan 2025 | Net $9.0K |
| `june_cash_flow` | Net Cash Flow, June | Jun 2025 | Net -$900 |

Check bar colors and the February scale separately.

## January Signups

Open [Signups](../../../../design/explorer-review/reference/light/13-chart-page4.jpg) in both desktop modes.
Run `january_signups` to point inside the rounded January column.
The tooltip shows `Jan` above `Signups 437`. Check the corner radii separately.

## Visitors by Device

Use the [first device guide](../../../109-plot/features/03-story.md#read-the-first-device-guide) and the [card image](../../../../design/explorer-review/reference/light/13-chart-page4.jpg).
Open the visible Chart gallery in both desktop modes. Run these examples in the desktop_headless target.

| Example | Action | Expected result |
|---|---|---|
| `compare_bar_cards` | In one visit, compare Revenue by Region, Visitors by Device and Signups. | Check five bars against the [regional legend](values.md#regions). The note starts below the finding at the same left edge. Check all 32 [device amounts](values.md#daily-devices) in date order. Each of the 12 Signups columns has four rounded corners with an eight-point radius. |
| `device_week` | Point to the eight bands from April 1 through April 8. | All 32 colored segments match the [daily counts](values.md#daily-devices). Each reading gives the date, four amounts and total. |
| `device_last_stack` | Move from the first band to the last band. | The guide centers on April 8. Read Desktop 409, Mobile 205, Tablet 123, Watch 51 and total 788. |
| `device_tooltip` | Point inside the April 1 band. | Read Apr 1, desktop 222, mobile 111, tablet 67, watch 28 and total 428 on separate lines. |
| `device_band` | Point between the left edge and the center. | The guide stays at the center. All six lines remain visible. |
| `device_exit` | Move from the band to the April 1 label. | The guide and the value box disappear. |
| `device_legend` | Narrow the window from 600 to 430 pixels. | All four names wrap in order with their matching blue swatches. The heading keeps its width. |

Both sizes show April 1 through 8. The first column reaches 30 pixels on the wider card.
Check each swatch and label against the card edges, heading, period, plot and other entries.
The original Replay example checks 32 settled segments and alignment with Signups.
Measure each colored segment as a fraction of the tallest stack.
April 8 has the largest total of 788. Compare each fraction with its table count divided by 788.
Check that segments touch and use the same horizontal center.
Compare each column with the next one to check the date order.
Compare the exact tooltip placement and the dashed guides separately with the Kit.

## Automotive pointer and keyboard checks

Open the [final two statements](../../../../design/explorer-review/reference/light/13-chart-page17.jpg) in the local and signed server desktop modes.
Compare the [account values](values.md#fy-2025-flows) with [the shared flow reference](../../../116-sankey-chart/features/03-story.md).
Use the `desktop_headless` test target.

| Example | Action | Expected result |
|---|---|---|
| `trace_automotive` | Point inside the 2025 Automotive node. | One ribbon reaches Total Revenue. Its opacity stays at 30 percent. The other eleven reach 9 percent. All thirteen node positions stay fixed. |
| `leave_for_ribbon` | Move from that node to the middle of its ribbon. | The guide and tooltip disappear. All ribbons return to their original opacity. The nodes stay fixed. |
| `switch_automotive` | Move from Automotive in 2025 to Automotive in 2024. | The first box closes. Read Automotive above $87.60B in the second box. The swatch matches the source blue. |

Home selects the first link. Right traverses the links before it reaches Automotive.
Escape dismisses the guide. Move to the first node to restore its reading.
Compare the permanent node captions and the precise tooltip typography separately.

## Follow the candles to both annual statements

Use [page 17](../../../../design/explorer-review/reference/light/13-chart-page17.jpg)
and the [paired statements](../../../116-sankey-chart/features/03-story.md#scenario-reference-2).
Run the three cases in local and signed server modes at 1141 × 1399 points.

1. Run `candles_to_statements`. Read Daily, Narrow bodies, Wide bodies and Every tenth label in order.
2. Scroll down from the final candle pair. Check the gap and the left and right periods.
3. Run `annual_headlines`. Compare each account pair and amount with the [flow tables](values.md#fy-2025-flows).
4. Read each complete semibold headline below its diagram. Check the period, note and absence of a trend icon.
5. Run `chart_headline_styles`. Activate Toggle theme. Compare the resolved style of all 38 mounted findings and notes.

The title and headline both use weight 600. The original headline used 500.
In light mode the finding uses `#171717` and the note uses `#737373`.
In dark mode the finding uses `#FAFAFA` and the note uses `#A3A3A3`.
These checks verify the resolved style. Compare actual lettering in the window separately.
Both notes read “How revenue flows into profit and expenses”.
Verify the connecting bands and node labels separately.

### Check the Net Cash Flow caption

1. Compare Net Cash Flow with [page 7](../../../../design/explorer-review/reference/light/13-chart-page7.jpg).
2. Run `chart_headline_styles` in both desktop modes.
3. Confirm 2025, the complete yearly finding and the zero-axis note in both appearances.
4. Run `replay_cash_flow`. Check the retained $88K total and the loss months.
5. Repeat `january_cash_flow` and `june_cash_flow` to check both sides of zero.

The original all-card check found 37 findings. Net Cash Flow only showed the numeric total.

## Annual node captions

Compare the final pair with [page 17](../../../../design/explorer-review/reference/light/13-chart-page17.jpg).
Use the [flow tables](values.md#fy-2025-flows) and the [Sankey check](../../../116-sankey-chart/checks/02-visual-reference/check.md).
Run each case in local and signed server modes.

1. Run `annual_captions`. Read the amount, optional change and name in both appearances.
2. Count 37 lines in 2025 and 26 lines in 2024. Only 2025 shows the eleven changes.
3. Measure ten-point nodes, five centered columns and eight forty-point gaps in each plot.
4. Run `annual_narrow_captions` at 953 × 1038 points and with a 608-point detail panel.
5. Check that long labels end in an ellipsis and each line stays inside its plot.
6. Run `annual_replayed_captions`. Compare the settled reports before and after Replay.
7. Run `trace_automotive`, `switch_automotive` and `leave_for_ribbon`. Keep growth out of the tooltip.

The desktop records text, ink and positions after it shapes each line.
Compare the final lettering and ribbon edges with the reference in a desktop window separately.

## Original desktop run at dd0eb7e7e

On 21 December 2026 the macOS desktop executable registered 4,535 tests.
The Chart run selected 227 Chart cases per mode, seven preview routes per mode and five shared cases.
The five shared cases exercise both delivery modes.
Four processes ran the disjoint lists. Each process used one test thread.
The final list has 473 distinct registrations. All passed. None failed or remained incomplete.

| Scope | Passed |
| --- | ---: |
| Year comparison | 2 |
| Geometry and shared detail | 11 |
| Replay | 10 |
| Other card examples | 68 |
| Panel and sample previews | 26 |
| Guide navigation and pointer readings | 304 |
| Annual statement navigation | 52 |
| Total | 473 |

The run used `desktop_headless` with `desktop-headless-acceptance` and the `uat` profile.
The result list has Secure Hash Algorithm 256 (SHA-256) digest `b94a7f5096ca8590f8fda25e3fd30bafaac1994304276dd175e27c61e360f2f7`.
The test program predates the permanent annual captions and their ribbon corrections.

## Check the annual ribbon joins

For [issue 2863](https://github.com/ewe-studios/ewe_platform/issues/2863), use the [annual flow tables](values.md#fy-2025-flows).
Run `trace_automotive` and `switch_automotive` in both desktop modes.
Check the source and destination accounts for all twelve ribbons in each year.
Each ribbon must start on the exact right edge of its source and end on the exact left edge of its destination.
The midpoint of each end must lie inside the account height.
Check the two Other accounts independently. Only one sends income to Net Income.

## Scroll from Visitors to the statements

See the [opening](../../../../design/explorer-review/reference/light/13-chart.jpg)
and [Traffic Sources](../../../../design/explorer-review/reference/light/13-chart-page2.jpg).
Start in the gallery and open Chart. Repeat each case locally and with the signed server.

1. Run `visitors_to_traffic`. Read Visitors before sending a wheel event.
2. Confirm that the panel moves. Read Traffic Sources and its five solid sectors.
3. Compare [the final bars](../../../../design/explorer-review/reference/light/13-chart-page10.jpg)
   and [the lines](../../../../design/explorer-review/reference/light/13-chart-page11.jpg).
4. Scroll through all 38 cards. Read every title inside the panel.
5. Count rows by their measured positions. Exclude the horizontal rules.

| Check | Panel width | Rows | Last bar titles from left to right |
| --- | ---: | ---: | --- |
| `chart_rows_607` | 607 | 38 | Orders |
| `chart_rows_608` | 608 | 20 | Orders |
| `chart_rows_904` | 904 | 17 | Top Products, Sessions, Orders |
| `chart_rows_1200` | 1200 | 11 | Top Products, Sessions, Orders |

A one-pixel rule spans the cards. Leave 16 pixels on each side and 16 pixels above and below it.
Read Monthly Recurring Revenue below that rule.
Finish with [the statements](../../../../design/explorer-review/reference/light/13-chart-page17.jpg).
Read fiscal year 2025 before 2024, even when the statements occupy separate rows.

### Verify that each check detects the missing behavior

Run the checks in an isolated source copy.

- Suppress the wheel movement for the Traffic Sources plot. Both modes must detect a stationary viewport.
- Make the rule transparent without changing its height. Both modes must reject the missing paint at width 1200.
- Restore the inputs. Run the five scrolling cases, `chart_card_heights` and `cash_flow_at_both_widths` in both modes.

The driver checks each label center against the viewport and its card.
The outcome steps check the saved observations. They do not move the pointer or change the viewport.

### Scrolling results on macOS on 21 December 2026

The isolated copy of `26fe5c21e` included the new checks and two deliberate faults.
Both modes rejected the stationary view and missing paint. Restore both inputs before the normal checks.
The restored build used `89501e6dd` with the scroll changes. It included the annual captions and the B3 check.
This focused run is separate from the earlier full run at `dd0eb7e7e`.

| Checks | Local desktop | Signed server desktop |
| --- | ---: | ---: |
| Visitors to Traffic Sources and four row counts | 5 passed | 5 passed |
| Card heights | 1 passed | 1 passed |
| B3 signed bars at both widths | 1 passed | 1 passed |

All four measured widths matched the table. Both modes showed the rule and both periods in order.
The checks read desktop layout and paint in the simulator. They do not compare live window images.

## Annual caption regression results

Both macOS executables listed 4,573 desktop tests. The runs selected the same 38 names.
The first build used the Chart sources at `6ff89e05a`.
The second build added only the two Rust changes from `bd306edb3`.
The corrected source files were the desktop drawing module `captions.rs` and the Chart comparison module `dsl/ribbons.rs`.
Neither run includes the later checks for signed bar geometry or scrolling.

| Scope | Before correction | After correction |
| --- | ---: | ---: |
| Captions, narrow plots and Replay | 6 of 6 | 6 of 6 |
| Statement headings, order, cash flow and Replay | 16 of 16 | 16 of 16 |
| Other pointer, keyboard and geometry checks | 14 of 16 | 16 of 16 |
| Total | 36 of 38 | 38 of 38 |

Only `trace_automotive` failed in the first build. It failed locally and through the signed server.
The corrected `trace_automotive` case checks the 2025 joins. The corrected `switch_automotive` case checks the 2024 joins.
The two checks retain exact coordinate comparisons.
The shared test for default Sankey rendering and cycle rejection passed separately.
Strict Clippy, formatting and both story and visual reference checks passed.
These checks measure rendering operations. Compare the final desktop window with the reference separately.

## Compare the monthly sign colors

Run `cash_flow_colors` in the Explorer `desktop_headless` target in both desktop modes.
Open Chart from the visible gallery. Compare [page 7](visuals.md#sign-colors-on-page-7) and the [monthly amounts](values.md#monthly-metrics).
Read Surplus before Deficit. Compare each marker, bar and visible amount with the sign color.
The pointer amounts must match the visible labels.

| Month | Bar and amount | Pointer amount | Color |
|---|---|---|---|
| January | $9.0K | Net $9.0K | Green `#16A34A` |
| June | −$900 | Net -$900 | Red `#DC2626` |
| August | −$600 | Net -$600 | Red `#DC2626` |

Change the theme. Check all twelve bars and amounts again. The colors stay the same.
Run `signed_axis_policy` in the shared acceptance target to check automatic and explicit ranges.
Reject limits that put zero on or outside an edge. Never clip data beyond the requested limits.

### Compare the first two months and move the Downloads guide

Run each case on the local desktop and the desktop with the signed service.
Use [view 4](../../../../design/explorer-review/reference/light/13-chart-page4.jpg) after the entrance ends.
Use [view 7](../../../../design/explorer-review/reference/light/13-chart-page7.jpg) for Downloads.

| Case | Action | Required observation |
|---|---|---|
| `revenue_scale` | Point to January and February in Monthly Revenue. | The amounts are 38400 and 40100. The bars share a baseline and use 210 points for 100000. Only the upper corners have a six-point radius. |
| `signup_corners` | Point to January in Signups. | The amount is 437. The scale uses 208 points for 800. Each corner has a radius of eight points. |
| `downloads_emphasis` | Move from January to February without leaving Downloads. | The guide changes from 2051 to 1819. Only the selected bar keeps both original color stops. |

Allow one point for each measured height and one tenth of a point for each radius.
Check both ends of every gradient before the move and after each selection.
The other eleven bars keep their colors and 55 percent of each original opacity.
Allow one unit for rounding an eight-bit opacity.

## Move from May 16 to Organic Search

Run `visitors_to_organic_search` in both desktop modes.
Use the [opening view and source values](visuals.md#pointer-between-plots).
Keep one panel open and leave its scroll position unchanged.

1. Read May 16, Desktop 338 and Mobile 169. Check the two dots share one date.
2. Record each sector radius and opacity. Move directly inside Organic Search.
3. Check the May 16 box disappears. Read `Visitors 6930 (42.2%)` in Traffic Sources.
4. Check Organic Search grows by six points and extends beyond all four neighbors.
5. Verify that each neighbor remains visible at a lower opacity.

To check failure detection, retain pointer selection when the pointer leaves the first plot.
The May 16 box must cause a failure in each mode. Restore exit handling and repeat both checks.

### Compare the English header and card footers

1. Open Chart in English and run `chart_introduction` in both desktop modes.
2. Compare [the opening](../../../../design/explorer-review/reference/light/13-chart.jpg). Read “Beautiful Charts & Graphs.” directly below “Chart”.
3. Check Back to components, Replay and Open related story. Reject extra controls, including controls without names.
4. Run `chart_two_columns` at a measured panel width of 608 points.
5. Compare the 576-point Visitors and [diagonal Orders](../../../../design/explorer-review/reference/light/13-chart-page10.jpg) rows with the adjacent two-card rows.
6. Read [all 38 pairs](../../features/03-story.md#L596) in order. Check the full text and the vertical gap.
7. Check the ordinary gap before Traffic Sources and the six one-point rules before the later groups.
8. Allow 16 points above and below each rule. Check the last pair against [view 17](../../../../design/explorer-review/reference/light/13-chart-page17.jpg).

The desktop driver reads text and layout bounds. Check the actual letters and wrapping in the window.

### Narrow the page (#2804 and #2875)

Use `narrow_the_gallery` in the local desktop and signed desktop.
Keep the same page open through all four sizes.
Compare the 38 plot heights at the 1141-point reference width.
Measure each line with the platform font. Compare the displayed text with the source text.
Check the edges of the label, the plot and the card.
At 608 points of content width, the two cards each have 280 points.
At 607 points, move the second card to the next row.
Read all eight dates, four device names and the last statement with 13 nodes and 12 flows.

Removing April 8 in a separate build failed both checks.
The original layout cut 19 notes and 13 findings at 280 points.
Natural wrapping alone put seven notes below their cards.
The corrected layout gives each wrapped caption space inside its 400-point card.
Both modes use the platform font for this case. Other cases keep their existing text setup.

### Check the Chart steps (#2878)

Read each function in `spec.rs` and `geometry.rs`. Follow the methods in `dsl.rs` and its helper modules.

1. Start with the gallery search. Save its result.
2. Open Chart with a named action. Check the saved result and the detail title in an outcome step.
3. Read each guide before advancing. Check the original reading before replacing it.
4. Check both preview inputs and each reset. Check the restored preview after Back.
5. Let the visible chart settle. Check the saved toolbar, data and positions before Replay.
6. Read all four candle captions before scrolling. Check each period and title.
7. Reject input or measurements in outcome steps. Reject comparisons or later steps inside setup.

The desktop driver opens the gallery, dispatches input and records readings.
The checks compare saved results without input. The same registrations exercise both delivery modes.

The original structure check found 37 violations across call paths. Several paths reached the same helper.
The revised steps pass the structure check for 89 gallery functions and five shared geometry functions.
The focused run passes 23 cases in each mode and five shared cases. No selected case was skipped.
The run includes the four guide actions, annual navigation, preview changes, Replay, candle captions and page resizing.
It excludes the separate annual narrow caption check.

### Fixed annual diagrams during Replay (#2875 and #2879)

Run `annual_narrow_captions` at 953 points and at 608 points of content width.
At the second width, each 280-point card contains a 246-point plot.
Compare the 63 caption lines across both reports. Check the 40-point gaps and the 150-point and 144-point column centers.
Click Replay. Check the same values and the 246 by 264 point diagrams after the drawings settle.
Compare the recorded reports before and after Replay.
Run `narrow_the_gallery` with platform fonts. Check all four page widths.
Both modes pass ten checks each. These include the annual labels, replayed statements, final pair, card heights and narrow page.
The other checks cover animated pie labels, bar amounts, candles and reduced motion.

## Visitors opening (#2880)

Compare the [light opening](../../../../design/explorer-review/reference/light/13-chart.jpg) and [dark opening](../../../../design/explorer-review/reference/dark/13-chart.jpg).
Use a desktop window 1141 points wide and 1399 points high.
The [Kit card](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L520-L546) draws each series from zero.
The [natural curve](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/plot/shape/area.rs#L107-L128) repeats the first and last samples.

1. Run `visitors_series` from the visible gallery. Check both themes in each desktop mode.
2. Compare each daily height with [Daily Devices](values.md#daily-devices). Compare the midpoint between April 1 and April 2.
3. Check 91 hidden sample marks per series, both vertical fades and both legend colors.
4. Check four dashed rules, the solid baseline and eleven date positions. Check the period, finding and note positions.
5. Run `visitors_guide_april_first` and `visitors_guide`. Check the two visible dots and both values at each date.
6. Run `opening_chart_shows_april_visits` and `replay_visitors`. Check the common baseline and the visible reveal.

The initial desktop runs on `06eaddc68` both failed with permanent markers. Keep the native image comparison separate.
The focused evidence is in `.artefacts/2793/chart-visitors-2880/proof` in the assigned worktree.

### Compare the two annual statements (#2883, #2884, #2885)

Use [page 17](../../../../design/explorer-review/reference/light/13-chart-page17.jpg) and [both annual tables](values.md#fy-2025-flows).
The reference uses a horizontal gradient between source and destination.
Compare all 12 connections per year. Check the end colors and opacity when the pointer selects Automotive.
Keep the 40-point gaps and the 264-point plot during Replay.
Check the text boxes at 338 and 361 points from the card top. Compare the painted lettering separately.

- Fiscal year [FY] 2025 has 37 caption lines. The two Other values are $0.86B and $0.49B.
  Only this statement shows 11 signed changes. The headline uses $82056.0M and a decline of 6.3%.
- FY 2024 has 26 caption lines. The two Other values are $1.27B and $0.10B.
  The headline uses $87604.0M and a decline of 3.5%.
- Both notes read “How revenue flows into profit and expenses”.

The reference has crowded 2025 labels at Cost Of Revenues and Operating Income.
The separate #2885 comparison detects collisions in both years at 246 points.
At this width the side allowance can also shorten percentages. The layout keeps the reference node positions.
The checks for bounds and complete footers do not prove that every internal caption avoids every other caption.

### Compare the plot position for both income statements (#2883)

Compare [page 17](../../../../design/explorer-review/reference/light/13-chart-page17.jpg) with the wide light images.
The first integrated image ends in `Chart-05.png` under `chart-labels-2881/proof`.
The local and signed images match.
Use the center of each node rectangle. Compare the median difference for each column, from left to right.

| Year | Column 1 | Column 2 | Column 3 | Column 4 | Column 5 |
| --- | ---: | ---: | ---: | ---: | ---: |
| 2025 | 4.375 | 4.5 | 4.375 | 5 | 4.5 |
| 2024 | 4.125 | 4.5 | 4.125 | 4.75 | 4.5 |

Values are points above the reference before the spacing correction.
Both desktop modes report a plot top of 65 points from the card edge.
Check 70 points after the change. Keep the plot height at 264 points.
The headline and note start at 338 and 361 points. Preserve both positions.

### Bar and candle grids (#2882)

Run `bar_and_candle_grids` in each desktop mode.
The driver reads the painted lines in 17 visible plots. It turns the measurement axis for sideways bars.
The example checks the four quarter positions and the solid origin.
For Net Cash Flow the solid zero axis replaces the fourth dashed line.
Compare [the original grid settings](../../plans/03-story.md#draw-the-grid-behind-bars-and-candles-2882) with the reference images.
Before the fix, both modes reported no lines on the regional plot at 384.5 by 210 points.
After the fix, the local and in-process server desktops each passed the checks for all 17 plots.
Both modes also passed `cash_flow_at_both_widths`, `replay_candles` and `replay_amounts`.
These checks cover the zero line in both themes and Replay for candles and bars from the left.
The eight passing examples measure the headless desktop. They do not prove a full image match.

#### Monthly labels and plotted lines (#2881, #2882, #2883)

Use both desktop modes for these checks. The reference is the [monthly table](values.md#monthly-metrics).
The [Intraday Price table](values.md#intraday-prices) specifies each minute.

- `monthly_subscriptions` compares all twelve values and eleven horizontal moves. Each vertical move follows its horizontal move.
- `monthly_deploys` measures twelve markers. Each marker spans eight points on each axis.
- Both lines use a two-point stroke. The checks count four dashed grid rows and a solid baseline.
- `intraday_prices` checks each price and the unfilled last part of the session. The last guide shows 150 at 14:41.
- `revenue_scale` and `signup_corners` compare the axis captions, values, footer spacing, bar heights and corner radii.

Before the correction, both modes painted twelve Deploys markers wider than their height.
Each marker measured 18.46 by 11.52 points. The first Intraday Price view showed 312 permanent markers.
The first replacement kept an endpoint error. The projected December marker sat over four points inside the line end.
The checks read the center of each marker and the guide. They also measure the December label height.
A second defect shortened the January Signups bar from 114 to 103 points when the note wrapped.
The check keeps the original 437 amount on the 800-unit scale.

The original negative run failed for all five target examples in both modes.
The first native comparison exposed the clipped outer marker. The next run caught the right hit boundary.
Both modes pass the endpoint checks after the driver points into the visible part of each marker.
The first pointer check still requires 09:30 and the price 148.39.

Compare the Kit reference on the left with the earlier Mac capture on the right.
Open the [Mac comparisons](native/) to see the defects before correction.

- Monthly Revenue (`light-06.png`)
- Signups (`light-07.png`)
- Active Subscriptions and Deploys (`light-15.png`)
- Intraday Price (`light-17.png`)
- December label after the first correction (`combined-15.png`)

#### Area projection and time labels (#2880)

Compare the opening and view 14 with the Kit images in the [plan](../../plans/03-story.md).
The local and signed baselines each failed three checks.
Visitors spanned 220.8 points. Intraday Price reserved ten points after the last grid line.
January 2025 reached 61.44 percent of the comparison plot height.

- Measure 212 points from the Visitors zero line to the maximum sample.
- Keep three points between the baseline and each time label row.
- Verify all 312 observed prices. Leave the rest of the 391-minute field empty.
- Verify both annual revenue curves reach the plot edges. Check their one-point outlines and vertical color fades.
- Keep the January and December comparison values, both guide dots and the two legend keys.

The corrected build passed six checks in each delivery mode.
The checks were `visitors_series`, `intraday_prices`, `monthly_year_change`, `bar_and_candle_grids`, `replay_visitors` and `replay_intraday`.
The separate `chart_styles_change_the_painted_geometry` check passed with both delivery modes.
All 13 registrations passed without skips. The strict lint and formatting checks passed.

Open the [corrected Mac comparisons](native/area-review/). Each image shows Kit on the left and Explorer on the right.

- `light-01.png` shows Visitors in the light theme.
- `dark-01.png` shows Visitors in the dark theme.
- `light-15.png` shows Active Subscriptions and Deploys.
- `light-17.png` shows Revenue vs Last Year and Intraday Price.

The local and signed card crops match after window shadow alignment.
The light Visitors rule and baseline match the reference. The main peak differs by one point.
The time labels and yearly fills follow the reference.
The reference Visitors curves end earlier than the settled desktop curves.

#### Check the source colors separately from the captures

Both products specify `#3B82F6` for Desktop and `#1D4ED8` for Mobile.
Kit uses `chart.2` and `chart.4` in `crates/component/src/theme/default-theme.json`.
See `crates/story/src/stories/chart_story/chart_story.rs`, lines 516–532.
Explorer uses `visitor-desktop` and `visitor-mobile` in [the native theme](../../../../../../backends/foundation_ui/examples/component_explorer/native-theme.json).

The Kit image uses the XZ342CK display profile. The native capture uses Color LCD.
Use standard red, green and blue (sRGB) values to compare the original images.
Measure from the top left of each 1141-point view before cropping the cards.
The light Desktop swatch at (986, 218) changes from `#466FED` to `#4180F2` after Kit profile conversion.
The converted native value is `#3C82F6`. The remaining pixel difference does not establish a different source blue.
The dark card at (500, 210) measures `#0A0A0A` in Kit and `#171717` in Explorer after conversion.
Kit inherits the dark background. Explorer sets `#171717` on `explorer-chart-case`.

### Compare neighboring annual captions (#2885)

Check [page 17](../../../../design/explorer-review/reference/light/13-chart-page17.jpg) at a window width of 1141 points.
Compare the 953-point window and a 608-point panel. Replay both statements.
Run `annual_narrow_captions` with the test font and `annual_platform_captions` with the platform font.
Run `annual_numeric_fit` to check the three boundary examples at 10, 9.81 and 8 points.
Use the desktop test font and the platform font. Inspect each account in the compact statements.
The driver reads the painted boxes and reports every intersection. It records the tooltip for each account.
Compare the 13 names and amounts per year, including both Other accounts.

The original 385-point test plot had three overlapping pairs in 2025.
The 291-point test plot had five pairs. The platform font had four.
The reference also crowds Operating Income beside $77.73B and Cost Of Revenues beside $12.74B.
Account names can end in an ellipsis. Keep each amount and every signed percentage complete.
The 246-point plot has 43.2 points beside the outer nodes. The longest test percentage needs 54 points.
Compare the same readings at plot widths of 300, 295 and 246 points.
These plots offer 54, 53 and 43.2 points on each side, after the gap.
Only an overflowing numeric line may use less than 10 points. It must use at least 8.
Compare the actual size and advance width with the same text at full width.
Keep all 63 lines across the two years. Check all 26 tooltips after Replay.

#### Retain the Mac readings

The tables use points [pt]. The test and platform fonts can have different glyph widths.
A glyph is a visible character shape. An advance is the horizontal space a glyph takes.

- [Column offsets](annual-measurements/final-compare.tsv) compare [page 17](../../../../design/explorer-review/reference/light/13-chart-page17.jpg) with the 11-point and four-point spacing at `8ca22bea9`.
  Each offset is the median of the reference node centers minus the displayed centers in one column.
  Negative values put the native node below the reference.
  The image identifier uses the first 15 hexadecimal digits of the color crop digest.
  Local and signed images agree. No column differs by more than 0.875 points.
  These images precede the label adjustment.
- [Numeric advances](annual-measurements/spacing.tsv) show 30 distinct measurements from both modes after the label adjustment.
  The platform test uses the Mac system font. Each row includes the available width and the painted type size.
  The last two columns give the original space and advance at that size before any space adjustment.
  The independent Core Text measurement uses the same font, size and complete string.
  The two modes agree within 0.002 points. The measured advances agree with Core Text within 0.006 points.

The 8-point space normally takes 2.453125 points. Three readings exceed the available 43.2 points at that size.
The owner approves reducing only the post-arrow space for these readings.

| Visible change | Original width | Final space | Final width |
| --- | ---: | ---: | ---: |
| ▲ +26.62% | 44.293 | 1.360 | 43.2 |
| ▼ -46.50% | 43.469 | 2.184 | 43.2 |
| ▲ +13.28% | 43.270 | 2.384 | 43.2 |

The driver reads the painted arrow and sign positions.
It shapes the original text at the painted size. It also measures the next larger hundredth of a point.
The checks compare the removed space with the overflow. A fitting line retains its original space.

### Annual regression results on 21 December (#2885)

The initial eight cases reproduce the label collisions on `5e7903112`.
The first adjustment passes 16 of 18 annual checks. Both platform font checks expose excess width at 8 points.
After the space adjustment, all 18 annual checks pass on the candidate based on `ed2c8b8cc`.
The final candidate based on `f15451c01` adds permanent measurements and removes temporary output.
It passes the following nine examples in both local and signed desktop modes.

- `annual_platform_captions`, `annual_numeric_fit`, `annual_narrow_captions`
- `annual_captions`, `annual_replayed_captions`, `replay_at_the_final_pair`
- `trace_automotive`, `leave_for_ribbon`, `switch_automotive`

The first `narrow_the_gallery` checks found a two-point overrun in the Active Subscriptions note.
The corrected checks passed in both desktop modes.
The counts above exclude these two checks.

#### Shared dark Chart surface (#2892)

Compare `dark-01.png` in the [area review](native/area-review/) with the [dark Kit opening](../../../../design/explorer-review/reference/dark/13-chart.jpg).
Kit applies the theme background to the story. Its card wrapper adds a border without a new fill.
See `crates/story/src/stories/chart_story/chart_story.rs`, lines 344–352 and 1677–1679.
The old light cards already measured `#FFFFFF`.
Both native delivery modes measured `#171717` on the dark Visitors and Intraday Price cards.
Use the dark Kit opening and the shared card source for the `#0A0A0A` target.
Only the opening has a dedicated dark Kit reference.

The `visitors_series` check reads the card fill before and after the theme switch.
The `intraday_prices` check reads a second card in the current theme.
The driver reads solid fills at the named card bounds. The outcome compares the saved colors.

### Monthly line and flat area comparison (#2804, #2882, #2883)

Use the light references on pages 12 and 14. The previous Mac captures are in `native/light-14.png` and `native/light-16.png`.
Run `monthly_recurring`, `monthly_conversion`, `monthly_active_users` and `monthly_sessions` on the local and signed desktop paths.
The earlier build failed all eight checks at the December guide position.
The desktop driver reads the marks and measures the gap between the finding and note.
The named outcome steps compare the saved measurements with the reference.

Both delivery modes passed the seven monthly examples, Replay Line, Replay Area, card heights, Visitors and Intraday Price.
On tree `4a3410d2c`, rerun `narrow_the_gallery`, `intraday_prices`, `monthly_active_users`, `monthly_sessions`, `monthly_subscriptions` and `monthly_year_change`.
All twelve checks passed with local and signed delivery. Strict Clippy passed for the library and desktop test targets.
The seven monthly plots start at 65 points and remain 240 points high.
The findings start at 339 points. The notes start at 362 points.
The earlier narrow Revenue vs Last Year image shows its arrow past the right border.
November and December touch in the same image. Compare the corrected native capture before closing #2883.

#### Time plot resize checks (#2880)

The `narrow_the_gallery` check reads the same card measurements at 1200, reference, 608 and 607 points.
Verify both Visitors and Intraday Price. Use the card top as the origin.
The 234-point plot starts at 72. The time labels start at 306.
The finding starts at 339. The note starts at 362.
Keep the half-point tolerance for these measurements.

The first runs failed at the old 240-point expectation on Visitors.
Both runs then exposed a clipped Active Subscriptions note at 246 points of available width.
At the same width the Intraday Price note wrapped. The plot became shorter and the footer moved up.
Use 18-point line spacing and keep the 14-point font.
The shared Chart note can use the bottom inset for its second line.
Daily price cards keep their original spacing.

The corrected `narrow_the_gallery` cases passed in both desktop modes on tree `4a3410d2c`.
Both cases checked the wide, reference, paired and single layouts.
Both time plots retained their height and footer positions within half a point at all four widths.
The combined build passed strict lint. The Chart story coverage and visual reference checks also passed.

### Check the moving Chart points

Use the [pointer examples](../../features/03-story.md#read-values-with-the-pointer) and [marker rules](../../features/03-story.md#follow-the-selected-points).
The [radar example](../../../114-radar-chart/features/03-story.md#follow-a-product-between-spokes) covers the first two spokes.
Run each case in the local desktop and signed server views.

| Case | Cards in gallery order | Observation |
| --- | --- | --- |
| `every_pointer` | 1–38 | Select the first reading with the keyboard. Dismiss it. Point at the same mark and compare the readings. |
| `moving_traffic` | 1, 32 | Follow both Visitors series and the Intraday Price point. |
| `moving_radar` | 6–9 | Move from Performance to Reliability. Check both products together and separately. |
| `moving_lines` | 25–28 | Follow the monthly reading. Keep all twelve Deploys dots after exit. |
| `moving_areas` | 29–31 | Follow both individual areas and both years on the comparison. |
| `point_boundary` | 26 | At half a point before the midpoint, read June 3.01. At and half a point after it, read July 2.84. |

The executable examples call named Given, When and Then steps.
The desktop driver moves the pointer, advances the clock and measures the painted frames.
The outcome steps compare the saved positions, sizes, colors, opacity and readings.

Check all 13 point cards in both themes. Reverse direction during travel. Return during the exit fade.
Check immediate selection and removal with reduced motion. Keep the six fixed Review Grades dots.
The remaining 25 cards use sectors, bars, candle slots or flow nodes.
The first-reading comparison checks restoration. Use the existing example rows for the exact tooltip text.
Check sector lift separately under #2901, band placement under #2902 and tooltip clearance under #2904.

Before the fix, `moving_radar` and `point_boundary` failed in both modes.
The radar dot appeared at full opacity without a border. The exact midpoint selected June.
All six cases now pass in each mode on the Mac. No case was ignored.

### Check radar tooltip clearance

Run `radar_clearance` in the local desktop and signed server views.
Use both themes and reduced motion. Point at Performance and then Reliability on cards 6–9.
Check the reading and the number of rings. Each radius must measure 10 points within 0.01 point.
Each ring must have zero or positive clearance from the painted tooltip.
Check both rings on Alpha vs Beta.

Before the fix, both modes measured −10 points at Alpha Performance 88.
The tooltip covered the center of the ring.
After the fix, both modes passed on the Mac. Neither case was ignored.
This check covers settled positions only. It does not measure clearance during movement or on other charts.

### Check Review Grades names and badges (#2907)

Use the [spoke and grade examples](../../../114-radar-chart/features/03-story.md#read-each-spoke-and-grade).
Run `radar_clearance` at detail pane widths of 886 and 608 points.
Check both themes in each desktop mode. Keep reduced motion on.
Visit all six spokes in Review Grades. Read Alpha scores 88, 81, 76, 92, 70 and 64 in order.
Compare each painted tooltip with all six dimension names and all six badges.
Require a nonnegative gap on at least one axis for every pair.
Keep the ten-point rings clear on all four radar cards.

Before the fix, both modes failed at Performance in the light theme at 886 points.
The Reliability name had a gap of −19.5 points. Its badge had a gap of −10.5 points.
The [earlier desktop captures](../../../114-radar-chart/features/03-story.md#inspect-the-four-desktop-examples) show the original overlap.

After the placement change, the Mac check passed in both modes.
The local run took 75.77 seconds. The signed run took 75.92 seconds.
The checks measure settled positions. They do not measure overlap during movement.

### Follow bars and sectors

Use the [bar cases](../../../111-bar-chart/features/03-story.md#follow-a-category) and [sector cases](../../../113-pie-chart/features/03-story.md#move-between-sectors).
Run each case on a local desktop and a signed server desktop.

1. Run `moving_sectors` on all four circular charts. Check entry, transfer, reversal and release.
2. Check the first frame, the radius after 60 milliseconds and the settled radius. Leave gaps and holes inactive.
3. Run `monthly_bands`, `solid_bands`, `gradient_bands`, `custom_bands` and `stack_band` on the 15 bar examples.
4. Check selection, movement and exit in both themes. Repeat the selection with reduced motion.
5. Verify that the selected category keeps its colors. Check the other bars and both ends of each gradient.
6. Keep the stack readings and total together. Check the original `device_band` and `downloads_emphasis` examples.

The original pie changes the opacity of adjacent slices immediately. The original Downloads example shows January without its band.
Both modes reproduce these differences.

#### Signed desktop images

Open the [desktop captures](native/narrow-review/). Compare `shape-signed-light.jpg` and `shape-signed-dark.jpg`.
Each image shows 12 selections. The run also checks the narrow candle example.
The Mac records 116 frames across the two themes. All 54 selections match. All 26 exits clear the selection.
The images show settled states. The timed tests check movement.

#### Results on the Mac

All 14 bar checks pass. All 12 sector checks and both `moving_traffic` checks pass.
Both desktop modes select January and show Revenue 38400 on the original monthly example without a band.
The updated version shows one band. It returns toward January when the pointer reverses.
The timed sector tests pass on the first combined build.
The final build combines two identical gradient branches and updates the bar tests.
Strict Clippy passes. Cargo reports an unused workspace dependency and a linker warning.
