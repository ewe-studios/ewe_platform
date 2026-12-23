# Chart plan — Story

[Story](../STORY.md) · [Feature](../features/03-story.md) · [Source index](../research/01-source.md)

## Reference review on 21 December 2026

The owner approves component work after each Kit audit. [Issue 2804](https://github.com/ewe-studios/ewe_platform/issues/2804) tracks the Chart differences.
The review checks 18 reference images, 570 table rows and both annual reports.
The current desktop has all 38 positions. Its sample data and missing Replay control prevent a match.

[![Visitors and circular charts in Kit](../../../design/explorer-review/reference/light/13-chart.jpg)](../checks/04-acceptance/visuals.md)

Keep the editable preview separate from the read-only gallery.
Each scenario calls only named Given, When and Then steps.
The domain-specific language (DSL) owns expected results. The driver owns setup, visible input and observations.
Show a failing example before correcting the implementation.

## Prices on cards 32 to 36

The owner approved the work after the Kit audit on 20 December. Issue #2804 covers the missing price data.
Read the [source differences](../checks/04-acceptance/data-review.md) and [pointer examples](../features/03-story.md#read-values-with-the-pointer).
Compare [Intraday Price](../../../design/explorer-review/reference/light/13-chart-page14.jpg) with [all minute values](../checks/04-acceptance/values.md#intraday-prices).
Compare the [first two daily cards](../../../design/explorer-review/reference/light/13-chart-page15.jpg) and [both pairs](../../../design/explorer-review/reference/light/13-chart-page16.jpg) with [all 40 sessions](../checks/04-acceptance/values.md#stock-prices).
Use the [Kit price definitions](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1255-L1299)
and [candle calculations](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1374-L1416).

1. Show the current weekday data and the incorrect candle counts before changing the gallery.
2. Read 312 of 391 minute records. Reserve the future slots and keep their pointer guide at 14:41.
3. Use straight segments. Extend the lower bound by one quarter of the observed range.
4. Show all 40 daily sessions in each variant. Keep the same dates and wick centers.
5. Use widths of 80, 50, 100 and 80 percent. Label every fifth session, then every tenth on the last card.
6. Check headings, notes, values, spacing and pointer results in both delivery modes.
7. Keep the editable three-day preview separate.

## Chart reference and scope

Use the [38 cards and their original images](../features/03-story.md#read-all-38-chart-cards-in-order).
Keep the [data tables](../checks/04-acceptance/values.md) in source order.
Use the [pointer examples](../features/03-story.md#read-values-with-the-pointer) for guides, amounts and dismissal.

1. Keep all eight groups in order. Start each group on a new row.
2. Match each card by group, position and variant. Several cards share a title.
3. Preserve the [first row](../../../design/explorer-review/reference/light/13-chart.jpg) and [last row](../../../design/explorer-review/reference/light/13-chart-page17.jpg).
4. Apply the same layout rules to all intermediate rows.
5. Keep Replay above the scrolling cards. Replay animated charts at the current position. Keep the device stacks fully visible.
6. Preserve values when the number of columns changes.
7. Draw Desktop and Mobile from one baseline in [Visitors](../../../design/explorer-review/reference/light/13-chart.jpg). Add the two counts only for the footer.
8. Stack Desktop, Mobile, Tablet and Watch in [Visitors by Device](../../../design/explorer-review/reference/light/13-chart-page4.jpg).

## Acceptance tests first

Use an independent fixture for each scenario in `tests/acceptance/`.
The scenario calls named steps. A driver supplies the input and returns the observation.

- B4. Start with this condition. The Chart gallery starts with Visitors. I scroll from Visitors to Traffic Sources. Confirm that a pie follows the Visitors area display.
- B5. Start with this condition. The candle cards are visible. I scroll past the candle examples. Confirm that the income statement flows follow the four candle cards.

## Implementation

1. Write the acceptance cases and confirm that each detects an incorrect result.
2. Use the component in the Explorer example. Give each action a named target. Keep demonstration data outside production state.
3. Enforce this rule. Scrolling preserves the order of chart groups.
4. Run the acceptance cases again. Cover the underlying decisions in `tests/units/`.
5. Check interactions across module boundaries in `tests/integration/` where applicable.

The gallery owns the example data and navigation. The component supplies the visible result.
Use `backends/foundation_ui/examples/component_explorer/src/` for these changes.
Keep fixtures in `tests/infra/fixtures/` under the corresponding package.

## Verification and evidence

Run each [named check](../features/03-story.md#named-acceptance-checks). Keep a separate observation and capture for every row.

Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Record input, observed result and comparison for each case. Report any mismatch with the case number.
Kit registers `ChartStory` for this panel. Compare the eight groups in source order. Read 38 cards. Replay repeats the animation with the same data. The gallery has no score editor.

[Kit visual references](../research/01-source.md#reference-images)

## Gallery contract

[Visual checks for every group](../checks/04-acceptance/visuals.md) · [Values](../checks/04-acceptance/values.md) · [Gallery scenarios](../features/03-story.md#scenarios)

Run 48 individual scenarios and 48 outline rows in each delivery mode.
The outlines cover six panel widths, 38 pointer examples and four row counts.
Preserve the existing guide checks and annual report checks. Record the outcome for each example separately.
Check Replay without changing the data or scroll position. Check reduced motion and pointer exit.
Compare the [dark opening](../../../design/explorer-review/reference/dark/13-chart.jpg) and all 17 light images.
The older count in the locked feature summary omits examples. Keep the feature unchanged and check every scenario.
Reject extra controls, missing periods, incorrect data, clipped cards and an incomplete final row.
The final row of bars at two columns contains one full-width Orders card.

## Replay verification on 21 December 2026

[Issue 2804](https://github.com/ewe-studios/ewe_platform/issues/2804) covers the approved Replay action.
Kit `chart_story.rs` lines 1692–1708 change the drawing generation and retain the gallery scroll handle.
[Opening](../../../design/explorer-review/reference/light/13-chart.jpg) and [last pair](../../../design/explorer-review/reference/light/13-chart-page17.jpg) show the fixed action.
[Device stack and Signups](../../../design/explorer-review/reference/light/13-chart-page4.jpg) show the unchanged stack beside the growing bars.
[Cash flow](../../../design/explorer-review/reference/light/13-chart-page7.jpg) shows the shared zero line.
Use the [clockwise arrow](../../../design/kit-icons/rotate-cw.svg) before Replay.

1. Prove that the current panel lacks the visible Replay action in both desktop modes.
2. Keep the action above the scroll view. Change only the drawing generation on activation.
3. Extend desktop drawing with optional timed reveals. Leave unmarked drawings and the device stack unchanged.
4. Use the desktop animation clock and [family motion rules](../features/03-story.md#follow-replay-across-chart-families).
5. Read painted marks before activation and at 250, 500 and 1000 milliseconds. Check reduced motion separately.
6. Compare values and positions before and after activation. Keep the editable preview separate.

## Chart card heights and responsive rows on 21 December 2026

[Kit opening row](../../../design/explorer-review/reference/light/13-chart.jpg) · [Final statements](../../../design/explorer-review/reference/light/13-chart-page17.jpg) · [Measured card positions](../checks/04-acceptance/visuals.md)

Kit uses a 400-point card height, a 280-point minimum column width and 16-point gaps.
See [the row calculation and card constants](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L32).
The original 1141 × 1399 view puts the first card at (271, 192). Both final cards span rows 954–1353.
The earlier 1320 × 900 check sees only the last card's lower edge.

1. Measure every card and demonstrate the oversized final pair before changing the gallery.
2. Wrap each group independently. Share the available row between the cards present. Keep the chart preview separate.
3. Give each plot its own space. Retain complete readings for assistive technology and keep titles and captions visible.
4. Verify the final plots, toolbar and scroll position across Replay at heights 900 and 1399 in both delivery modes.
5. Check the 1141-point reference and the column changes at list widths 608, 904 and 1200.

## Visitors series and data review on 21 December 2026

[Light opening](../../../design/explorer-review/reference/light/13-chart.jpg) · [Dark opening](../../../design/explorer-review/reference/dark/13-chart.jpg) · [Approved table](../checks/04-acceptance/values.md#daily-devices) · [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L520-L549)

The [gallery order](../features/03-story.md#read-all-38-chart-cards-in-order) identifies each of the 38 cards.
The [opening example](../features/03-story.md#scenario-reference-1) uses 91 days. Compare each curve with the independent daily table.
On May 16 Desktop reads 338 and Mobile reads 169. [Point at that date](../features/03-story.md#scenario-reference-2) to compare both values.

1. Audit each card against its linked data and identify remaining differences.
2. Retain the original daily fixture. Read its desktop and mobile sequences from the same zero baseline.
3. Compare all dates, curve heights, two legend colors, the date interval and the change between the last two weeks.
4. Add optional area strokes and fill opacity. Keep existing charts unchanged unless they request those styles.
5. Add an optional shared date guide. Show both dots and both readings without summing them.
6. Check local and signed desktop behavior. Keep the editable visits preview independent.

## Round charts on 21 December 2026

Use the [opening pair](../../../design/explorer-review/reference/light/13-chart.jpg),
[lower pair](../../../design/explorer-review/reference/light/13-chart-page2.jpg)
and [measurements](../checks/04-acceptance/visuals.md#2-round-charts).
The [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L550-L685)
specifies each [input table](../checks/04-acceptance/values.md#traffic-sources).
The [sector renderer](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/chart/pie_chart.rs)
defines the pointer and label behavior.

1. Reproduce the substituted weights in Traffic Sources, Browser Share, Plan Mix and Revenue by Region.
2. Use all 19 source values. Keep accessible names and each chart's existing reading order.
3. Apply the blue shade sequence, the three legend lists and the label positions from the references.
4. Center the browser leader and keep the other centers empty. Separate plan sectors by 0.04 radians.
5. Allow these charts to select a sector under the pointer. Display the exact quantity and its percentage.
6. Check all four examples in both desktop modes. Retain keyboard inspection and Replay.

## Solid bars on 21 December 2026

Compare the [region bars](../../../design/explorer-review/reference/light/13-chart-page3.jpg),
[monthly pair](../../../design/explorer-review/reference/light/13-chart-page5.jpg) and
[horizontal pair](../../../design/explorer-review/reference/light/13-chart-page6.jpg).
Read the [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L826-L951)
and [exact input tables](../checks/04-acceptance/values.md#regions).

1. Reproduce the weekday substitution in cards 11 and 14 through 17 in both desktop modes.
2. Read the 40 values in source order. Compare each label, bar length, direction and color.
3. Match the region ring shades. Show the correct periods, findings and notes.
4. Keep signed visits and their existing checks with the editable preview.
5. Retain keyboard and pointer inspection. Report any gaps in label paint and layout.

## Shaded bars on 21 December 2026

Compare [Downloads](../../../design/explorer-review/reference/light/13-chart-page7.jpg),
[Refunds and Page Views](../../../design/explorer-review/reference/light/13-chart-page8.jpg),
[Top Products and Sessions](../../../design/explorer-review/reference/light/13-chart-page9.jpg)
and [Orders](../../../design/explorer-review/reference/light/13-chart-page10.jpg).
Read the [monthly values](../checks/04-acceptance/values.md#monthly-metrics),
[pages](../checks/04-acceptance/values.md#pages) and [products](../checks/04-acceptance/values.md#products).
Keep the [pointer examples](../../111-bar-chart/features/03-story.md#compare-the-bar-label-with-the-pointer-value).
Use the Kit [shading helper](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L493-L501)
and [six examples](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L982-L1102).

1. Check the current three weekday values against the 59 source amounts.
2. Share the data and alignment rules with the solid bars. Leave the editable visits preview alone.
3. Show four month ticks under Downloads. Display each amount in compact form.
4. Fade across the width of each vertical bar and across the height of each horizontal bar.
5. Use the Kit range from full opacity to 70 percent. Give Sessions four rounded corners of six points each.
6. Project the Orders bar corners on the plot diagonal. Use one 45-degree transition across the plot.
7. Opt these plots into native gradient painting. Keep the normal drawing path for other controls.
8. Read the painted colors and bounds. Compare category order, labels, directions, scales and tooltips in both desktop modes.


## Radar charts on 21 December 2026

Compare the [four cards](../../../design/explorer-review/reference/light/13-chart-page2.jpg)
and [second view](../../../design/explorer-review/reference/light/13-chart-page3.jpg)
with the [twelve scores](../checks/04-acceptance/values.md#product-scores)
and [spoke examples](../../114-radar-chart/features/03-story.md#read-each-spoke-and-grade).
Use the [Kit cards](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L686-L802),
[original scores](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/fixtures/product-scores.json)
and [drawing and inspection rules](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/chart/radar_chart.rs).

1. Check the current plots against the six clockwise dimensions and both products.
2. Keep the supplied values independent of the editable preview. Use 100 as the maximum.
3. Show four grid rings, except for the five rings behind the Beta outline.
4. Use a 64-point radius for Review Grades. Place each grade four points below its name.
5. Support the Kit colors, fills and labels through optional radar drawing settings. Keep existing defaults.
6. Select the nearest spoke by angle. Show both product readings together on Alpha vs Beta.
7. Verify captions, score positions, keyboard inspection, pointer readings and preview independence in both desktop modes.

## Radar grid colors on 21 December 2026

Use [the radar reference](../../../design/explorer-review/reference/light/13-chart-page2.jpg).
The [light grid](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/theme/default-theme.json#L28)
uses [neutral 200](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/theme/default-colors.json#L346).
The [dark grid](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/theme/default-theme.json#L236)
uses [neutral 800](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/theme/default-colors.json#L400).
Both use 60 percent opacity.

1. Read the actual stroke colors for every ring and spoke in all four cards.
2. Use the Explorer theme control to change appearance. Repeat the readings in the new appearance.
3. Apply the appearance color only to the grid. Keep each product stroke and fill unchanged.
4. Check the same observations in local and signed desktop modes.

## Monthly lines and areas on 21 December 2026

Compare the [monthly source](../checks/04-acceptance/values.md#monthly-metrics) with cards 25 through 31 for [issue 2804](https://github.com/ewe-studios/ewe_platform/issues/2804).
Use the approved [examples](../features/03-story.md#read-the-two-year-comparison) and these original Kit images.

[![Revenue and conversion](../../../design/explorer-review/reference/light/13-chart-page11.jpg)](../../../design/explorer-review/reference/light/13-chart-page11.jpg)
[![Subscriptions and deploys](../../../design/explorer-review/reference/light/13-chart-page12.jpg)](../../../design/explorer-review/reference/light/13-chart-page12.jpg)
[![Users and sessions](../../../design/explorer-review/reference/light/13-chart-page13.jpg)](../../../design/explorer-review/reference/light/13-chart-page13.jpg)
[![Comparison with last year](../../../design/explorer-review/reference/light/13-chart-page14.jpg)](../../../design/explorer-review/reference/light/13-chart-page14.jpg)

1. Reproduce the weekday examples in both desktop modes through the visible gallery.
2. Keep the editable preview separate. Use the twelve original months and the existing named plot targets.
3. Draw the four line shapes, two flat areas and the two fading areas. Check monthly points and baseline positions.
4. Read the pointer at January and December. Compare both years before rounding the displayed change.
5. Keep measurements and input in the driver. Compare saved observations in immutable outcome steps.
6. Run guide, order and geometry regressions. Record which comparisons still need real window captures.

## Annual pointer readings and preview independence on 21 December 2026

Follow [issue 2856](https://github.com/ewe-studios/ewe_platform/issues/2856) and the approved
[annual statement examples](../features/03-story.md#scenarios).
Compare [both diagrams](../../../design/explorer-review/reference/light/13-chart-page17.jpg)
and [the two radar profiles](../../../design/explorer-review/reference/light/13-chart-page2.jpg).
Use the [annual amounts](../checks/04-acceptance/values.md#2025-annual-in-united-states-dollars),
[reference tooltip rules](../../116-sankey-chart/features/03-story.md#read-the-same-node-in-both-years)
and [Kit formatting](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1300-L1352).

1. Read Tuesday before the first comparison. Update visits with the keyboard and verify nine visits.
2. Check seven visits after Reset. Compare the two profiles at all three stages.
3. Point to the painted Automotive rectangle on each statement. Read the visible tooltip for that statement.
4. Check one line for 2025 and two for 2024. Keep the growth percentage outside both tooltips.
5. Use node amounts from the original statements. Keep keyboard flow labels and summaries intact.
6. Verify both desktop modes. Reconcile the coverage table with current checks and identify remaining gaps.

## Read monthly bar amounts on 21 December 2026

Continue [issue 2804](https://github.com/ewe-studios/ewe_platform/issues/2804).
Use the [pointer examples](../features/03-story.md#scenarios) and [monthly amounts](../checks/04-acceptance/values.md#monthly-metrics).
Compare [Monthly Revenue](../../../design/explorer-review/reference/light/13-chart-page3.jpg)
and [Net Cash Flow](../../../design/explorer-review/reference/light/13-chart-page7.jpg).
Use the Kit [revenue definition](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L803-L820)
and [net amount format](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L954-L977).

1. Point inside the January revenue bar. Check both lines with the unrounded amount.
2. In a separate example, point inside the January surplus and then the June deficit.
3. Check each month, year, sign and formatted amount. Keep keyboard readings and the annual total intact.
4. Repeat on both desktop delivery paths. Recheck Replay and record the remaining visual differences.

## Read January Signups on 21 December 2026

Continue [issue 2804](https://github.com/ewe-studios/ewe_platform/issues/2804) with the [January pointer example](../features/03-story.md#scenarios).
Use [the monthly metrics](../checks/04-acceptance/values.md#monthly-metrics), [the rounded chart](../../../design/explorer-review/reference/light/13-chart-page4.jpg)
and the [Kit series name](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L870-L883).

1. Open Chart. Point inside the rounded January column.
2. Read Jan above Signups 437. Check the entire painted text in both desktop modes.
3. Keep the keyboard summary and Replay behavior. Check the column radius separately.

### Card 12 • Visitors by Device (#2804)

Compare the [light reference](../../../design/explorer-review/reference/light/13-chart-page4.jpg) and [dark reference](../../../design/explorer-review/reference/dark/13-chart.jpg).
Use the [daily samples](../checks/04-acceptance/values.md#daily-devices) and [pointer reference](../../109-plot/features/03-story.md).
Keep April 1 through 8 in date order. Limit each stack to 30 pixels.
Use four blue shades from dark to light. Match the legend swatches to the segments.
Keep the heading width when the legend wraps. Keep each swatch with its name.
Use the first band to show four counts and their total of 428. Center its guide.
Move the pointer into the date strip. Check that the box and guide disappear.
Check these four examples in both desktop modes through the visible gallery.
Preserve the existing keyboard readings, replay behavior and editable preview.

## Trace Automotive in the final pair

Compare the [annual statements](../../../design/explorer-review/reference/light/13-chart-page17.jpg) with the [shared flow example](../../116-sankey-chart/features/03-story.md).
Use [issue 2804](https://github.com/ewe-studios/ewe_platform/issues/2804) and the existing Chart desktop review.

1. Open Chart from the gallery. Show both fiscal years and record all node positions and band colors.
2. Point inside Automotive. Check the complete reading for the selected year.
3. Keep its link to Total Revenue at 30 percent opacity. Fade the other links to 9 percent.
4. Move to the middle of that ribbon. Clear both guide and tooltip. Restore every band and compare all node positions.
5. Move from the 2025 node to the 2024 node. Keep only the second reading visible.
6. Check both desktop modes. Keep keyboard access to each flow even though the pointer selects nodes only.

Leave the headline and footer reviews separate.

## Follow the last candles to both statements

[Issue 2804](https://github.com/ewe-studios/ewe_platform/issues/2804) covers the
[transition from the fourth candle](../features/03-story.md#scenarios).
Compare [the last candle row and both complete reports](../../../design/explorer-review/reference/light/13-chart-page17.jpg).
Use [both sets of flow amounts](../checks/04-acceptance/values.md#fy-2025-flows)
and [the period and footer examples](../../116-sankey-chart/features/03-story.md#scenario-reference-2).
Kit uses [semibold headlines](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L378-L392).

1. Read all four candle variants in their displayed order. Scroll down to the last pair.
2. Compare the card positions and the fiscal years from left to right.
3. Match every named flow to its own year. Check the complete headline and note below each diagram.
4. Check the semibold headline and the absence of a trend icon. Keep other cards unchanged.
5. Use both desktop modes. Repeat Replay at the bottom and on the complete pair.

## Keep each chart headline stronger than its note

[Issue 2858](https://github.com/ewe-studios/ewe_platform/issues/2858) applies the
[shared caption rule](../checks/04-acceptance/visuals.md) to all chart findings.
Compare [Monthly Revenue](../../../design/explorer-review/reference/light/13-chart-page3.jpg),
[Monthly Recurring Revenue](../../../design/explorer-review/reference/light/13-chart-page11.jpg)
and [both statements](../../../design/explorer-review/reference/light/13-chart-page17.jpg).
Use [the Kit headline and note](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L375-L392).

1. Check the resolved headline weight and the note color before and after Toggle theme.
2. Use the shared finding style. Set semibold weight 600 for light and dark appearances.
3. Keep the notes muted. Repeat in both desktop delivery modes.
4. Record the resolved style separately from the visual comparison of rendered lettering.

### Restore the Net Cash Flow caption

[Issue 2859](https://github.com/ewe-studios/ewe_platform/issues/2859) covers the missing period, finding and note.

Compare [page 7](../../../design/explorer-review/reference/light/13-chart-page7.jpg) with
[card 18](../features/03-story.md#L607) and the
[Kit calculation](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L954-L980).
The first check found only 37 findings across 38 cards.
Show 2025, the calculated yearly net and the note about the zero axis.
Keep the numeric total in the accessible readings. Check the full caption in both appearances.
Verify that Replay keeps the same total and monthly values.

## Read annual node captions on 21 December 2026

[Issue 2860](https://github.com/ewe-studios/ewe_platform/issues/2860) follows the approved review of cards 37 and 38.
Use [page 17](../../../design/explorer-review/reference/light/13-chart-page17.jpg), [both statements](../checks/04-acceptance/values.md#tsla-income-statement)
and [the flow rules](../../116-sankey-chart/features/03-story.md).
The [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1300-L1367)
specifies the line order and the tooltip text.

1. Record the missing permanent labels on both statements. Keep the pointer away from the plots.
2. Show each dollar amount in billions above the muted account name. Keep two digits after the decimal point.
3. Insert eleven signed changes in 2025 only. Show green upward or red downward triangles. Exclude both Other accounts.
4. Check all 37 current lines and 26 prior lines. Compare light and dark colors.
5. Keep amounts and captions inside their plots at narrow widths. Shorten long names with an ellipsis.
6. Point to Automotive in each statement. Check the full name and amount without the change line.
7. Use Replay. Compare settled labels, node and ribbon positions, and both original footers in both delivery modes.

### Check every annual ribbon endpoint

Use [page 17](../../../design/explorer-review/reference/light/13-chart-page17.jpg) and the [flow tables](../checks/04-acceptance/values.md#fy-2025-flows).
The annual caption check found a rounding difference at the Automotive source edge.
Keep the exact join check. Project each source and destination edge once.
Use the same positions for the nodes, ribbons and pointer.
Check all twelve joins in each year and both desktop modes.

## Scroll through each Chart row

[Issue 2804](https://github.com/ewe-studios/ewe_platform/issues/2804) covers
[the transition from Visitors](../features/03-story.md#L1019) and
[all four widths](../features/03-story.md#kit-reference--chart-order-and-identity-survive-the-two-column-layout).
Use the [opening view](../../../design/explorer-review/reference/light/13-chart.jpg)
and [the round charts](../../../design/explorer-review/reference/light/13-chart-page2.jpg).
Compare [the final bars](../../../design/explorer-review/reference/light/13-chart-page10.jpg),
[the first line](../../../design/explorer-review/reference/light/13-chart-page11.jpg)
and [the statements](../../../design/explorer-review/reference/light/13-chart-page17.jpg).

1. Follow the [Kit width calculation](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L30-L49).
2. Verify the [eight groups](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1601-L1634).
3. Start with Visitors. Scroll to Traffic Sources and check its five sectors.
4. Measure the panel after each resize. Scroll to each card row and read the visible headings.
5. Confirm 38, 20, 17 and 11 rows at 607, 608, 904 and 1200 pixels respectively.
6. Compare the final bar titles and the painted rule before Monthly Recurring Revenue.
7. Check that fiscal year 2025 precedes 2024. Repeat in both desktop modes.
8. Suppress scrolling and remove the rule in isolated negative checks. Restore the source before final verification.

## Match the sign on Net Cash Flow

[Issue 2862](https://github.com/ewe-studios/ewe_platform/issues/2862) concerns [card 18](../features/03-story.md#read-all-38-chart-cards-in-order).
Use the [account values](../checks/04-acceptance/values.md#monthly-metrics) and the [signed geometry check](02-styled-component.md#compare-net-cash-flow-through-a-resize).

[![The surplus and deficit legend on page 7](../../../design/explorer-review/reference/light/13-chart-page7.jpg)](../checks/04-acceptance/visuals.md#4-bars)

1. Open Chart through the visible gallery. Reveal Net Cash Flow in both desktop modes.
2. Read Surplus before Deficit. Compare the markers, twelve bars and visible amount labels.
3. Point inside January, June and August. Read each painted amount and compare its color with its bar.
4. Change the theme. Repeat the comparison. Reject missing labels, reversed markers and unsigned deficits.
5. Keep the signed axis and yearly finding. Repeat the zero line, Replay and keyboard checks.

Kit uses green 600 (`#16A34A`) for a surplus and red 600 (`#DC2626`) for a deficit in both themes.
Use those colors only when the caller requests them. Keep other charts and the editable preview unchanged.

## Compare January bars and move the Downloads guide

[Issue 2804](https://github.com/ewe-studios/ewe_platform/issues/2804) covers the
[January examples](../features/03-story.md#L737), [rounded ends](../features/03-story.md#L860)
and [moving emphasis](../features/03-story.md#L1165).
Use the [monthly inputs](../checks/04-acceptance/values.md#monthly-metrics).
Compare [the first view](../../../design/explorer-review/reference/light/13-chart-page3.jpg),
[the settled revenue and Signups bars](../../../design/explorer-review/reference/light/13-chart-page4.jpg)
and [Downloads](../../../design/explorer-review/reference/light/13-chart-page7.jpg).
Use the [individual chart options](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L803-L999).

1. Measure the January and February revenue columns. Use 38400 and 40100 on the same 100000 scale.
   The [two upper corners](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L505-L512) have a radius of six points. Keep the lower corners square.
2. Check the January Signups column against 437 on the 800 scale. All four radii measure eight pixels.
3. Use the [Kit plot limits](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/chart/bar_chart.rs#L531-L576)
   and [rounded scale](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/chart/bar_chart.rs#L1350-L1373).
4. Read both gradient stops on all twelve Downloads columns before and after moving from January to February.
5. Check the [settled emphasis](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/chart/bar_chart.rs#L1005-L1024).
   The selected bar retains both original stops. Every other bar retains 55 percent of each original opacity.
6. Use optional desktop styles for plot insets, rounded fills and emphasis. Keep the shared defaults and Replay.
7. Use the same bounds for paint and pointer input. Keep all measurements in the driver.
8. Prove the failures before the corrections. Repeat the examples, guide checks and Replay in both desktop modes.

## Read the eight device stacks on 21 December 2026

Issue #2804 continues the approved review of card 12.
Use the [stack reference](../../../design/explorer-review/reference/light/13-chart-page4.jpg),
the [daily device table](../checks/04-acceptance/values.md#daily-devices) and
the [Kit stack reading](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/stacked_bar_chart.rs#L198-L218).
This check covers the device portion of [the regional comparison and the last day](../features/03-story.md).

1. Keep the first eight dates in order. Compare all four segment heights, colors and readings for each date.
2. Point to April 1. Read the four counts and the total of 428.
3. Move to the last stack. Check Desktop 409, Mobile 205, Tablet 123, Watch 51 and total 788.
4. Change the final Watch count in an isolated copy. Confirm that the checks detect the wrong amount.
5. Restore the input. Check both desktop modes, the legend, pointer exit, keyboard navigation and Replay.
6. Keep the regional and rounded bar comparisons separate.

### Follow the pointer from Visitors to Traffic Sources (#2804)

Use the [opening image](../../../design/explorer-review/reference/light/13-chart.jpg) and [pointer references](../checks/04-acceptance/visuals.md#pointer-between-plots).
Open Chart once. Keep both plots visible. Read May 16 and move directly into Organic Search.
Check the previous box disappears. Compare each sector with its earlier radius and opacity.
Read the new count and percentage. Repeat with local and signed desktop rendering.
Temporarily retain the old pointer selection to verify that the check detects two boxes.

## Compare the three bar cards in one visit on 21 December 2026

Issue #2804 covers the [comparison](../features/03-story.md#L744).
Use the [regional bars](../../../design/explorer-review/reference/light/13-chart-page3.jpg),
[device stacks and Signups](../../../design/explorer-review/reference/light/13-chart-page4.jpg),
[regional amounts](../checks/04-acceptance/values.md#regions) and [device counts](../checks/04-acceptance/values.md#daily-devices).

1. Open Chart once. Count one bar per region and compare all five fills with the legend.
2. Check that “One shade per region” starts below “N. America ahead of Europe by $32K” at the same left edge.
3. Read each stack from April 1 through April 8. Compare all 32 amounts.
4. Check both ends of each Signups column in the same session.
5. Change the regional note in an isolated build. Check that both modes detect the difference. Restore the text and verify both modes.

## Read the Chart page and its two-column footers

Compare [the English header](../features/03-story.md#L843) with the [opening image](../../../design/explorer-review/reference/light/13-chart.jpg).
Use the [Kit title and description](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1639-L1646).
[Issue 2866](https://github.com/ewe-studios/ewe_platform/issues/2866) covers the old preview instruction in the Chart description.
Check the translated text in both desktop modes. Keep editing in the separate visits preview.

1. Open Chart in English. Read the title above its description.
2. Check the displayed actions and editors. Exclude the score editor, Tuesday update, Reset and zoom controls.
3. Set the panel width to 608 points. Scroll through [all eight groups](../features/03-story.md#L875).
4. Compare [Visitors](../../../design/explorer-review/reference/light/13-chart.jpg) and [diagonal Orders](../../../design/explorer-review/reference/light/13-chart-page10.jpg) with their full rows.
5. Use [the numbered notes](../features/03-story.md#L597), [circular charts](../../113-pie-chart/features/03-story.md#L24), [radars](../../114-radar-chart/features/03-story.md#L34) and [statements](../checks/04-acceptance/visuals.md#L160).
6. Check each note directly under its own headline. The [final pair](../../../design/explorer-review/reference/light/13-chart-page17.jpg) completes the 38 cards.
7. Read the painted rules between groups. Compare their positions with the [Kit group order](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1601-L1636).
8. Prove the old description and a missing rule fail. Restore the rule before checking the final source.
9. Compare the [monthly trends and Signups punctuation](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L803-L888) with cards 10 and 13.
10. Read every displayed control under the detail, including controls without names. Preserve the preview actions on the catalog.

### Check Replay across chart families (#2804)

Use the [family references](../checks/04-acceptance/replay.md#compare-the-chart-families) and the [motion rules](../features/03-story.md#follow-replay-across-chart-families).
Find [RotateCw](../../../design/kit-icons/rotate-cw.svg) before Replay in the fixed toolbar.

1. Open Chart in each desktop mode. Bring the target chart into view. Let it finish drawing.
2. Record its data, drawing, position, scroll offset and toolbar. Choose Replay with the pointer.
3. Compare the first frame, both intermediate frames and the settled drawing with the opening frame.
4. Check the circular sweep, fixed radar grid, expanding profiles and left-to-right drawing masks.
5. Include line, area, intraday and candle examples. Keep the earlier bar, device and annual checks.
6. Keep all four parts of each daily stack visible during the entire sequence.

[Issue 2868](https://github.com/ewe-studios/ewe_platform/issues/2868) covers radar. Compare every ring and spoke while the profile grows.
[Issue 2869](https://github.com/ewe-studios/ewe_platform/issues/2869) covers value, pie and flow label opacity.
Use each named drawing's first visible frame. Start a new clock for each Replay.
Match the [label comparison](../checks/04-acceptance/replay.md#label-opacity) in both modes.
Check immediate completion with reduced motion. Keep static plots and unrelated text unchanged.

Scroll away from Top Products before Replay. Wait one second before returning.
Check the bars start at zero on first view. Leave after 250 milliseconds and return at 500 milliseconds.
Check the same drawing cycle continues. Verify the value labels follow the bars throughout.

## Keep the chart labels when the page narrows on 21 December 2026

Issue #2804 covers [narrowing the page](../features/03-story.md#L836).
Use the [two-column reference](../../../design/explorer-review/reference/light/13-chart.jpg),
the [regional legend](../../../design/explorer-review/reference/light/13-chart-page3.jpg),
the [date labels](../../../design/explorer-review/reference/light/13-chart-page4.jpg)
and the [final income statement](../../../design/explorer-review/reference/light/13-chart-page17.jpg).
Use the [Kit column limits](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L30-L49).

1. Start at four columns. Read the cards, legend names, swatches, dates and annual periods.
2. Narrow the same gallery through two columns to one. Check that each group moves complete cards onto later rows.
3. Compare label text and edges within each card. Keep all legend entries and dates after the change.
4. Scroll to the final 2024 statement. Check the title, period and visible nodes.
5. Remove a date in an isolated build. Check that both modes detect it. Restore the date and repeat both checks.
6. Use the platform font system. Read the actual text after layout at the 280-point card minimum.
7. Compare each note and finding with its full text and available width. Check every rendered line.

Issue #2875 tracks measured text loss at a 280-point card width.
First test natural wrapping with the same font, line height and chart dimensions.
Measure all lines against their available space before adjusting the layout.

Use the available plot height after wrapping. Keep each card 400 points high.
Compare all 38 plot heights at the reference width.
Keep the 11-point daily date font. Allow two 12-point lines in the existing 24-point axis.

## Separate Chart setup from outcomes on 21 December 2026

[Issue 2878](https://github.com/ewe-studios/ewe_platform/issues/2878) covers the [gallery scenarios](../features/03-story.md#scenarios).
Use the [Chart opening](../../../design/explorer-review/reference/light/13-chart.jpg),
[device stacks](../../../design/explorer-review/reference/light/13-chart-page4.jpg)
and [last statement](../../../design/explorer-review/reference/light/13-chart-page17.jpg) as the same visual references.

1. Identify setup methods that perform later steps or assert outcomes.
2. Keep the search result. Open Chart with a named action. Compare both saved readings in an outcome step.
3. Show each guide change, preview update, Replay preparation and candle reading in the scenario.
4. Keep input and measurements in the desktop driver. Compare only recorded results in each outcome.
5. Check the step order and helper calls. Repeat the affected cases in both modes.

### Keep annual node spacing when text wraps (#2875)

Compare [both annual statements](../../../design/explorer-review/reference/light/13-chart-page17.jpg).
Use [the flow values](../checks/04-acceptance/values.md#fy-2025-flows) and [the resize example](../features/03-story.md#scenarios).

1. Keep the 264-point drawing and its 40-point gaps inside a 400-point card.
2. Let the vertical padding shrink when a finding or note wraps. Keep both lines and all type sizes.
3. Compare the column centers at 150 and 144 points. Check the complete labels against the card edges.
4. Test Replay, both statement widths and the reference gallery in each desktop mode.
5. Replay the narrow reports. Check the same column centers and row gaps before and after Replay.
6. Retain drawing classes when adding Replay styles. Issue #2879 tracks this change.

## Match the Visitors opening (#2880)

Compare the [light opening](../../../design/explorer-review/reference/light/13-chart.jpg) and [dark opening](../../../design/explorer-review/reference/dark/13-chart.jpg).
The observed native images from revision `06eaddc68` are in the worktree.

- `.artefacts/2793/chart-live-annual/proof/wide-local/light/components/Chart-00.png`
- `.artefacts/2793/chart-live-annual/proof/wide-local/dark/components/Chart-00.png`
- `.artefacts/2793/chart-live-annual/proof/wide-comparison/pairs/light-01.png`

1. Check both series at rest. Remove the permanent diamonds without losing point readings.
2. Span the plot between the two inner card edges. Align each eight-day tick with its date.
3. Fade each area vertically toward the common baseline. Draw four dashed rules and a solid baseline.
4. Use circular eight-point swatches. Compare the period and footer with the reference.
5. Preserve the 400-point card, the separate data values and Replay.
6. Prove the original mismatch. Verify both desktop paths and appearances.

The Kit uses the natural curve from `crates/base/src/plot/shape/area.rs` lines 107–128.
Use each adjacent pair and its two neighbors to set the end slopes.
Repeat the first and last point at the ends. Check the half-day height between the first two readings.
Keep the original sample positions for the guide and daily counts.

### Compare annual bands, labels and footer positions on 21 December

Use the [final statements](../../../design/explorer-review/reference/light/13-chart-page17.jpg),
[annual examples](../../116-sankey-chart/features/03-story.md) and
[reference band colors](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/chart/sankey_chart.rs#L645-L658).
The Mac captures use revision `06eaddc68` in `chart-live-annual/proof`.
Compare `wide-local/light/components/Chart-51.png` and `panel608-local/light/components/Chart-19.png` with their signed counterparts.
The reference headline starts 343 points below the card top. The Mac headline starts at 328.
The reference changes color along each band. The Mac keeps the source color.
The compact 2025 cost caption intersects the operating expense amount.

1. Check both periods at the reference width, at 953 points and with 608 points of content.
2. For #2883, keep both footer lines in view. Use the extra vertical space only when available.
3. For #2884, interpolate each band horizontally between its node colors. Retain the hover opacity at both ends.
4. For #2885, measure all label intersections. Abbreviate crowded names. Preserve every number, sign and decimal place.
5. Keep every line, the original category and amount, and the node geometry. Retain the complete account name on hover.
6. Repeat the compact checks after Replay. Compare both desktop modes and the captured images.
   Compare [page 17](../../../design/explorer-review/reference/light/13-chart-page17.jpg) and the 608-point panel in `chart-labels-2881/proof/panel608-local/light/components/Chart-05.png`.
   Measure every pair of caption lines at all five plot widths. Keep every amount and every signed change complete.
   Inspect all 26 accounts after Replay. Check their full names and amounts against the [annual tables](../checks/04-acceptance/values.md#fy-2025-flows).
7. Measure each column against [page 17](../../../design/explorer-review/reference/light/13-chart-page17.jpg) in both annual statements.
   Use the wide local and signed images under `chart-labels-2881/proof`.
   If each column sits at least four points too high, adjust the spaces before and after the plot.
   Keep their total at 15 points. Preserve the 264-point plot and footer positions.
   Check the plot top from the card edge in both modes. Keep node positions within the plot unchanged.

### Draw the grid behind bars and candles (#2882)

Use the original Kit sources at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
Compare the [regional bars and stacks](../../../design/explorer-review/reference/light/13-chart-page5.jpg),
[solid bars](../../../design/explorer-review/reference/light/13-chart-page6.jpg),
[gradient bars](../../../design/explorer-review/reference/light/13-chart-page9.jpg)
and [candles](../../../design/explorer-review/reference/light/13-chart-page16.jpg).
The native comparison shows missing dashed lines in these plots.

1. Read `crates/component/src/chart/bar_chart.rs` lines 911 to 929 for grid placement.
2. Read `candlestick_chart.rs` lines 375 to 382 and `crates/story/src/stories/chart_story/stacked_bar_chart.rs` lines 95 to 101.
3. Draw four dashed lines behind each plot. Each dash spans four points. Each gap spans two points.
4. Align the solid axis with the bar origin. Turn the rules for horizontal bars.
5. Replace the fourth dashed line with the cash zero axis at three quarters of the height. Omit the negative boundary.
6. Check the painted lines in the local and signed desktop. Preserve the direction of each bar and the candle labels.

### Restore the marks and labels from the native review (#2881, #2882, #2883)

Compare the Kit image on the left with the Mac capture at `06eaddc68` on the right.

- Deploys (`../checks/04-acceptance/native/light-15.png`) and [view 12](../../../design/explorer-review/reference/light/13-chart-page12.jpg) show twelve dark dots. Keep the eight-point diameter in both directions.
- Intraday Price (`../checks/04-acceptance/native/light-17.png`) and [view 14](../../../design/explorer-review/reference/light/13-chart-page14.jpg) show one thin line. Remove permanent point marks and banding.
- Monthly Revenue (`../checks/04-acceptance/native/light-06.png`) and [view 4](../../../design/explorer-review/reference/light/13-chart-page4.jpg) show six months and three money labels.
- Signups (`../checks/04-acceptance/native/light-07.png`) and [view 5](../../../design/explorer-review/reference/light/13-chart-page5.jpg) show twelve months and twelve counts.

Use [the approved examples](../features/03-story.md) and [tables](../checks/04-acceptance/values.md).
Kit uses LineDots, AreaInProgress, Bar and BarRounded in chart_story.rs.

1. Measure mark bounds, ink, axes, tick text and note positions through the desktop driver.
2. Compare the saved results in the named outcome steps. Show the differences before changing the product.
3. Use the shared point and grid options. Preserve all timestamps, guides, monthly values and Replay.
4. Keep Intraday Price at 312 of 391 minutes. Keep the price domain from 146.725 to 150.
5. Restore the blue columns, matching grids and rising or falling icons. Reserve the footer space shown in Kit.
6. Verify the two desktop modes and compare fresh Mac captures with the references.

#### Compare Active Subscriptions and Deploys together

[View 12](../../../design/explorer-review/reference/light/13-chart-page12.jpg) shows their shared axis.
The native comparison (`../checks/04-acceptance/native/light-15.png`) shows the inset and the solid grid.
Use the approved values in [monthly metrics](../checks/04-acceptance/values.md#monthly-metrics).
Check all 23 corners, including the twelve month ends. Check each horizontal move before each vertical change.
Use a two-point stroke. Preserve the Kit colors. Check the plotted endpoints, dashed grid and both caption lines.
Use the shared drawing options for these examples. Keep the defaults on unrelated lines.

### Verify the area outline (#2880)

Compare the [Visitors](../../../design/explorer-review/reference/light/13-chart.jpg) and [Intraday Price](../../../design/explorer-review/reference/light/13-chart-page14.jpg) outlines.
The Kit sets a one-point stroke in `crates/base/src/plot/shape/area.rs`, line 92.
Read the width passed to the native path builder. Check both Visitors curves in each theme.

#### Correct the last month and both endpoints (#2882)

The first combined capture (`../checks/04-acceptance/native/combined-15.png`) shows December on two lines.
Reserve a whole label at both outer edges. Keep all twelve tick centers on the same scale.
The dot projection uses a clipped polygon. Restore the center from the unaffected axes before setting its eight-point diameter.
Compare both endpoints with the line and measure the December label height. Verify both paths.

### Project the area values and align the time labels (#2880)

Use the [Visitors opening](../../../design/explorer-review/reference/light/13-chart.jpg) and [page 14](../../../design/explorer-review/reference/light/13-chart-page14.jpg).
Compare them with `.artefacts/2793/chart-labels-2881/proof/wide-comparison/pairs/light-01.png` and `light-17.png`.
The Visitors peak starts ten points too high. Intraday Price starts eleven points too high.
Both sets of time labels start five to six points too low.

1. Apply the Kit value scale from `crates/component/src/chart/mod.rs` lines 194–222 and 412–420.
2. Measure the ten-point space between the top rule and the largest sample. Keep the 212-point value range.
3. Check the labels below the axis. Preserve the card height, footer, hover values and the reserved future minutes.
4. Use `crates/story/src/stories/chart_story/chart_story.rs` lines 1205–1219 for Revenue vs Last Year.
5. Draw 2024 before 2025. Keep the 2025 key first. Check both smooth curves and the full-width fades.
6. Verify all three cards in both modes. Check the annual change guide, Replay and the native image separately.

### Fit annual figures at the approved text sizes (#2885)

Use [both statements on page 17](../../../design/explorer-review/reference/light/13-chart-page17.jpg) for the default size and node positions.
The owner approves a smaller numeric line only when its complete text exceeds the available space.

1. Measure each amount and signed change at 10 points in the active font.
2. Keep 10 points when the line fits. Otherwise find the largest fitting size down to 8 points.
3. Keep account names at 10 points. Keep the 12-point line spacing and six-point side gap.
4. Check all five widths with the same typeface. Compare full text, paint size and available width.
5. Repeat both periods with the platform font. Inspect every node after Replay.
6. Keep the six-point gap beside the node. At the eight-point floor, reduce only the space after the arrow when necessary.
   Measure that space from the painted glyphs. Preserve the arrow, sign, digits and percent symbol.

### Match the shared Chart card surface (#2892)

Use the [dark Kit opening](../../../design/explorer-review/reference/dark/13-chart.jpg) and the [measured Mac comparison](../checks/04-acceptance/native/area-review/).
Inspect `dark-01.png`. The converted dark background at (500, 210) is `#171717`. Kit shows `#0A0A0A`.

1. Read the painted Visitors card before and after changing themes in `visitors_series`.
2. Check the opaque white light surface and the opaque `#0A0A0A` dark surface in both desktop modes.
3. Check the Intraday Price card as a second example.
4. Set the shared Chart card surface. Keep the grid, fills, lines and unrelated panels unchanged.
   Kit uses one transparent card over the story background.
   See `crates/story/src/stories/chart_story/chart_story.rs`, lines 344–352 and 1677–1679.
5. Run the Chart coverage and reference checks. Compare the corrected dark capture with the Kit opening.

### Finish the monthly lines and flat areas (#2804, #2882, #2883)

Compare [Kit view 12](../../../design/explorer-review/reference/light/13-chart-page12.jpg) with the earlier Mac result in `../checks/04-acceptance/native/light-14.png`.
Compare [Kit view 14](../../../design/explorer-review/reference/light/13-chart-page14.jpg) with `../checks/04-acceptance/native/light-16.png`.
Use the [original monthly values](../checks/04-acceptance/values.md#monthly-metrics) and the same examples in feature 03.
The Kit source is `chart_story.rs`, lines 1104–1140 and 1174–1203.

1. Compare the previous four-percent inset with the full plot width before the change.
2. Keep four month labels and five money labels for Monthly Recurring Revenue. Show twelve months on the other three cards.
3. Draw the recurring revenue curve and straight conversion line with a two-point stroke.
4. Keep the two solid area fills at 30 percent opacity. Use a one-point outline.
5. Keep Active Users smooth. Keep Sessions straight. Preserve each guide, the baseline, and Replay.
6. Measure four dashed rules, one solid baseline and both footer lines. Compare both desktop paths.

### Keep the full monthly note at 246 points (#2883)

Compare the [line cards in view 12](../../../design/explorer-review/reference/light/13-chart-page12.jpg) with the [area cards in view 14](../../../design/explorer-review/reference/light/13-chart-page14.jpg).
Use the full finding and note from each example. Preserve all seven monthly plot heights at 240 points.
Keep the finding at 339 points and the note at 362 points from the card top.
At 246 points of text width, allow a second note line to use the bottom padding.
Check the label bounds, shaped lines and original wording in both desktop modes before and after resize.

### Verify the area frame during resize (#2880)

Use the [Visitors opening](../../../design/explorer-review/reference/light/13-chart.jpg) and [Intraday Price](../../../design/explorer-review/reference/light/13-chart-page14.jpg).
The area projection reserves 9 points above the grid, 10 above the highest sample and 3 below the baseline.
The sample span is 212 points. The plot height is 234 points. The time labels use 33 points.
The plot and labels still occupy 267 points together.

1. Retain the half-point tolerance for every measured height.
2. Check the 234-point plot, the 72-point plot start and the 339-point footer start on both cards.
3. Read both cards at the wide, reference, paired and single widths. Check the note starts at 362 points.
4. Keep all other reference heights and the checks on the narrower layouts.
5. Run `narrow_the_gallery` in both desktop modes.

At 608 points the Intraday Price note wraps to two lines.
Compare the wide [Kit plot](../../../design/explorer-review/reference/light/13-chart-page14.jpg) with the measured 608-point capture.
The earlier 608-point image is `panel608-comparison/light-server-Chart-06.png` in the native review of tree `8ca22bea9`.
Keep the 14-point font. Use 18-point line spacing and let the second line occupy the bottom inset.
Keep the time plot, label row and footer positions unchanged. Leave the daily price cards unchanged.

### Keep the comparison arrow and regional keys inside the card (#2883)

Use the [regional chart](../../../design/explorer-review/reference/light/13-chart-page3.jpg) and [comparison chart](../../../design/explorer-review/reference/light/13-chart-page14.jpg).
The earlier Mac captures are `row6.png` and `cmp06.png` from the native review of `54c529f80`.
Check each layout in the [narrow gallery scenario](../features/03-story.md#L851).
Read all five regional swatches and names. Check that each ends before the first grid line.
Keep the complete comparison finding. Check the gap, arrow size and distance from the card edge.
Use the available space for wrapped regional keys. Keep the reference plot height and both comparison footer positions.
Measure the six-point gap after the finding. Keep the 16-point side padding when both insets fit.
Measure the left inset from the outer edge. Include the one-point border.

### Verify point highlights across the gallery (#2897)

The owner approves the [point examples](../features/03-story.md#follow-the-selected-points) for every graph.
Use the linked images for the resting plots. Use the [Kit pointer code](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/plot/tooltip.rs#L468-L516) for motion.
See the [radar travel example](../../114-radar-chart/plans/03-story.md#follow-each-product-marker).

1. Repeat the 38 pointer readings in local and signed server views.
2. Check each selected series on the 13 point charts. Keep shape selection on the other 25 charts.
3. Use the shared desktop drawing path. Let the host supply the clock and schedule each frame.
4. Start each marker at its first target. Fade in over 120 milliseconds.
5. Use a spring with a 120-millisecond response and no overshoot between readings.
6. Keep the last position during the 120-millisecond exit fade. Stop frame requests when motion ends.
7. Measure painted dots, borders and rings before, during and after each move. Check both themes and reduced motion.
8. Keep time, pointer input, frame capture and drawing measurements in the driver. Use only named steps in the scenarios.
9. Confirm that the previous build fails the marker checks. Capture the corrected examples in a separate window.

### Match the regional key rows (#2883)

The [Kit legend](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L403-L419) uses 12 points between keys and six within each key.
The [reference](../../../design/explorer-review/reference/light/13-chart-page3.jpg) places three keys above two.
Compare the Mac captures `leg.png` and `first01.png` for tree `7c656e5cd`.
At the reference width, leave about 40 points from the heading to the first key.
At 608 points, keep both rows below the title and period. Keep all five names above the plot.
Use 16-point text lines in the regional key. Keep the two rows within 44 points.

### Verify selection across bar and sector charts

The owner approves both [shape examples](../features/03-story.md#follow-the-selected-shape) on 21 December 2026.
Use the [sector plan](../../113-pie-chart/plans/03-story.md#animate-sector-selection) and the [bar plan](../../111-bar-chart/plans/03-story.md#highlight-the-selected-category).

1. Check entry, travel between two targets, direction changes and exit.
2. Measure the first frame, an intermediate frame and the settled result with the same clock.
3. Check that reduced motion shows the final result immediately.
4. Verify both desktop modes and both themes. Retain the existing pointer readings and Replay behavior.
5. Keep frame control and measurements in the driver. Use named steps in the executable scenarios.
