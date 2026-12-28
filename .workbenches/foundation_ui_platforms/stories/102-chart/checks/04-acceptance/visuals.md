# Chart visual checks

Compare [Kit source](../../research/01-source.md), [all values](values.md) and [the scenarios](../../features/03-story.md#scenarios).
Use the same English data in Local and signed Server modes.
The [image list](check.md) includes all 17 light views and the dark opening view.
A fiscal year (FY) identifies a statement. Q2 means the second quarter.
K means thousands, M means millions and B means billions. MRR means monthly recurring revenue.

## Measured image pixels

Every image measures 1141 × 1399. Coordinates start at the top left. Both edges count.
The navigation divider sits at x 254. The header ends at y 135. The footer starts at y 1370.
Chart appears above “Beautiful Charts & Graphs.” The selected Chart row has a gray background.
Replay sits at the upper right, below the header and above the scrolling cards.
Full rows cover x 271–1124. Paired cards cover x 271–689 and 706–1124.
The first card covers y 192–591. The following rows start at 608 and 1024.
Each section below gives measured row tops for its linked image.
A cropped preceding row belongs to the previous scroll position. Keep the toolbar stationary.

### Measured caption positions

These light image bounds describe visible lettering. They exclude blank space in each line.
The measurement includes grayscale values below 180 on a scale from 0 to 255.
Use these coordinates only at the reference size. A wrapped note at another width can occupy more lines.

| Reference and card | Headline pixels | Note pixels | Alignment |
| --- | --- | --- | --- |
| [Opening, Browser Share](../../../../design/explorer-review/reference/light/13-chart.jpg) | x 826–1005, y 951–964 | x 801–1030, y 974–987 | Center |
| [View 2, Revenue by Region ring](../../../../design/explorer-review/reference/light/13-chart-page2.jpg) | x 740–1091, y 433–446 | x 807–1024, y 456–469 | Center |
| [View 4, Monthly Revenue](../../../../design/explorer-review/reference/light/13-chart-page4.jpg) | x 288–523, y 865–878 | x 289–465, y 888–901 | Left |
| [View 4, Revenue by Region bars](../../../../design/explorer-review/reference/light/13-chart-page4.jpg) | x 724–969, y 865–878 | x 724–860, y 888–901 | Left |

## Kit layout rules in logical pixels

Use these rules for every section below. The panel has 16 pixels of inset.
Place RotateCw before Replay. Leave 16 pixels above and below the toolbar content.
Give each card 400 pixels of height, a one-pixel theme border, large theme corners and 16 pixels of padding.
Leave 16 pixels between cards and rows. Give a separator its own row before groups 3 through 8.
Start a new row for each group. Divide the available width equally between the cards in each row.
At panel widths 607, 608, 903 and 904, expect 1, 2, 2 and 3 columns.
Keep the last card of an odd pair full width. Scroll vertically at the right edge.

Use a semibold title above a small muted period. Align both left except in groups 2 and 3.
Put the legend at upper right. Wrap it before the title shrinks.
For round charts, center the heading and footer. Center any legend eight pixels below the heading.
Use extra-small muted legend text. Leave six pixels after each eight-pixel rounded swatch and twelve between entries.
Give the plot flexible height and 16 pixels of vertical padding.
Put the small semibold headline above the small muted note. Use the exact strings below.
For monthly trends, expand “up 6.6%” to “Trending up by 6.6% this month”. Apply the same pattern to decreases.
Follow the trend with six pixels of space and a 16-pixel icon.
Use green TrendingUp for increases and red TrendingDown for decreases. Omit this icon on plain findings.
Use dark text on white in light mode. Reverse the contrast in dark mode. Keep secondary text muted.

## 1. Visitors

[Light](../../../../design/explorer-review/reference/light/13-chart.jpg) and [dark](../../../../design/explorer-review/reference/dark/13-chart.jpg), y 192.
Visitors spans the row. Show “April – June 2025”. Place Desktop then Mobile in the upper right.
Use theme chart colors 2 and 4. Draw both blue curves from the same zero baseline.
The Kit uses separate daily values for Desktop and Mobile. Do not add their heights.
Use the full width between the card insets. Fade each fill from 45 percent opacity to transparent at the baseline.
Draw four dashed rules above the solid baseline. Use four points of ink and two points of space per dash.
At rest, keep the curves clear of markers. Show both readings when the pointer enters a date.
Use eight-point swatches with four-point corner radii. Align the date labels with their sample positions.
Use all 91 dates and an eight-point tick interval. Show “Trending down by 19.4% this week” with TrendingDown.
Show “37K visitors over the last three months”. Replay restarts visible marks without changing values or scroll position.
The opening captures show animation in progress. Do not keep a permanent gap at the end of a series.

## 2. Round charts

[Opening](../../../../design/explorer-review/reference/light/13-chart.jpg), y 608 and 1024. [Lower pair after scrolling](../../../../design/explorer-review/reference/light/13-chart-page2.jpg).
Use chart color 3 with opacity 100%, 86%, 72%, 58% and 44% in table order.
Use [the exact categories and values](values.md#traffic-sources) for the slices and legends.
The first three cards show June 2025. Radii below use source pixels.

- Traffic Sources uses a solid radius of 90. Show “Organic Search brings 42% of traffic” and “16K visitors across five channels”.
- Browser Share uses radii 58 and 90. Center large semibold “63%” above extra-small muted “Chrome”.
  Show “Chrome leads by 44 points” and “Share of sessions by browser family”.
- Plan Mix uses radii 56 and 90 with 0.04 radians between slices.
  Show “31% of accounts are on a paid plan” and “9.3K accounts in total”.
- Revenue by Region shows Q2 2025. Use radii 48 and 76. Connect outside region labels with thin leaders. Omit the legend.
  Show “$225K of $334K comes from the two largest regions” and “Recognized revenue, in US dollars”.

## 3. Radar charts

[Four radar cards](../../../../design/explorer-review/reference/light/13-chart-page2.jpg), y 522 and 938.
Use [six axes](values.md#product-scores) clockwise from Performance at the top. Set the maximum to 100.
Left periods read “Alpha, Q2 review”. Right periods read “Q2 review”.

- Product Score fills Alpha with 30% opacity in chart color 2. Show “Scores 78 on average” and “Six review dimensions, scored out of 100”.
- Alpha vs Beta overlays colors 2 and 4 at 25% fill opacity. Match the Alpha then Beta legend.
  Show “Beta leads by 8 points overall” and “Alpha wins on usability, Beta on reliability”.
- Review Grades puts A, B, B, A, B and C below their labels. Draw a blue dot on each vertex.
  Show “Two dimensions graded A” and “A from 85, B from 70, C below”.
- Beta Profile has one Beta legend, five grid rings and a dark blue outline without fill.
  Show “Strongest on reliability and support” and “Outline only, five grid rings”.

## 4. Bars

Use [monthly values](values.md#monthly-metrics), [products](values.md#products), [pages](values.md#pages) and [device counts](values.md#daily-devices).
Use 2025 unless a period appears below. Keep the month order from January to December.
Read each row left to right. The quoted notes sit under the findings or trends.

| Image and row top | Left | Right |
| --- | --- | --- |
| [3](../../../../design/explorer-review/reference/light/13-chart-page3.jpg) 938 | Monthly Revenue, blue, money axis, up 6.6%. “$582K recognized this year” | Revenue by Region, Q2 2025, five shades with matching legend. “N. America ahead of Europe by $32K”. “One shade per region” |
| [4](../../../../design/explorer-review/reference/light/13-chart-page4.jpg) 938 | Visitors by Device, First week of April. Stack Desktop, Mobile, Tablet and Watch from dark to light for eight days. “4.0K visitors in eight days”. “Stacked by device, a custom Plot” | Signups, rounded ends, down 15.5%. “5.3K new accounts this year; fully rounded bars” |
| [5](../../../../design/explorer-review/reference/light/13-chart-page5.jpg) 938 | Orders, up from bottom, down 11.3%. “Bottom aligned: bars grow up from the axis” | Refunds, down from top, down 41.1%. “Top aligned: bars hang from the axis” |
| [6](../../../../design/explorer-review/reference/light/13-chart-page6.jpg) 938 | Top Products, Units sold, Q2 2025. “Pro plan outsells the next product by 830”. “Left aligned: labels beside horizontal bars” | Page Views, June 2025. “/pricing is the most visited page”. “Right aligned: bars grow leftward” |
| [7](../../../../design/explorer-review/reference/light/13-chart-page7.jpg) 938 | Net Cash Flow. Green Surplus above zero, red Deficit below. “$88K net for the year”. “Revenue less expenses; the axis sits at zero” | Downloads, bottom, up 13.2%. “Shaded across the width, not along the length” |
| [8](../../../../design/explorer-review/reference/light/13-chart-page8.jpg) 938 | Refunds, top, down 41.1%. “The shading stays with the bar as it hangs” | Page Views, June 2025. “52K views across the top five pages”. “Horizontal bars shade top to bottom” |
| [9](../../../../design/explorer-review/reference/light/13-chart-page9.jpg) 938 | Top Products, Units sold, Q2 2025. “9.7K units across the catalogue”. “The same shading on right-aligned bars” | Sessions, bottom, down 6.3%. “Fully rounded bars keep their shading” |
| [10](../../../../design/explorer-review/reference/light/13-chart-page10.jpg) 938 | Orders spans both columns. Down 11.3%. “One diagonal gradient across all bars” | No second card |

The Net Cash Flow tooltip shows Jan 2025 and Net $9.0K in green. June shows Jun 2025 and Net -$900 in red.
Hover highlights one category and dims the others. Keep the tooltip inside the plot.
Views 4, 5, 6, 8 and 10 show Middle East revenue 14100 and December values 443, 43, 2360 and 38768 respectively.

## 5. Lines

[First pair](../../../../design/explorer-review/reference/light/13-chart-page11.jpg), y 938.
[Both pairs](../../../../design/explorer-review/reference/light/13-chart-page12.jpg), y 522 and 938.
Use [the twelve months](values.md#monthly-metrics) and 2025. Draw thin blue strokes without area fills.

- Monthly Recurring Revenue curves upward, up 3.7%. “$53K MRR in December, up from $39K in January”.
- Conversion Rate uses straight segments, down 3.2%. “Visitors who signed up; straight segments”.
  The December hover shows a blue point, Dec and Conversion % with 3.31.
- Active Subscriptions steps after each point, up 1.7%. “Counts change on renewal day; step after”.
- Deploys uses dark dots on a curve. Show “Per month, 2025”, up 16.7% and “360 production deploys this year”.

## 6. Areas

[First pair](../../../../design/explorer-review/reference/light/13-chart-page13.jpg), y 938.
[Both pairs](../../../../design/explorer-review/reference/light/13-chart-page14.jpg), y 522 and 938.
Use [the monthly table](values.md#monthly-metrics) and 2025 for the first three cards.

- Active Users, smooth light blue, up 1.3%. “Monthly active users; a flat fill”.
- Sessions, darker blue, down 6.3%. “Straight segments between months”. December hover shows Dec and Sessions 38768.
- Revenue vs Last Year shows 2025 above 2024. Match legend colors 2 and 1.
  Hover January. Show Jan, 2025 $38K, 2024 $32K and Change +20.4% in order.
  Show “Trending up by 37.2% year over year” and “Gradient fills fade to the baseline”.
- Intraday Price shows “Today, in progress”. Draw 312 of [391 minutes](values.md#intraday-prices). Leave the right fifth blank.
  Show “Trending up by 1.1% since the open” and “A pinned y axis, and room for the minutes still to come”.

## 7. Candles

[First pair](../../../../design/explorer-review/reference/light/13-chart-page15.jpg), y 938.
[Both pairs](../../../../design/explorer-review/reference/light/13-chart-page16.jpg), y 522 and 938.
Repeat ACME Daily and “Jun 2 – Jul 25 2025 · ” before each variant.
Use [all 40 sessions](values.md#stock-prices), green gains, red losses and centered thin wicks.
Daily, Narrow bodies, Wide bodies and Every tenth label use 80%, 50%, 100% and 80% of each slot.
Label every fifth session except on the last card. Label every tenth session there.
Show “Trending up by 2.5% over 40 sessions” and “Closed at $185.97; ranged $180.87 – $206.92”.
The Jul 24 tooltip lists Open $188.19, High $189.71, Low $186.16 and Close $188.27.

## 8. Income statements

[Last pair](../../../../design/explorer-review/reference/light/13-chart-page17.jpg), y 954–1353. Leave 16 pixels before the footer.
TSLA Income Statement shows FY 2025 left and FY 2024 right.
Use [13 nodes and 12 flows per year](values.md#tsla-income-statement).
Center the nodes, use 40 pixels of node padding and scale bands by square root.
Blue revenue flows from the left into green profit and orange expenses. Match each fixture color.
Place the amount above the muted category. Only 2025 inserts a signed change between them when available.
Use green ▲ or red ▼. Automotive hover shows the name and amount only. Fade unrelated bands.
Show “$82056.0M of revenue, down 6.3% year over year” and “$87604.0M of revenue, down 3.5% year over year”.
Both notes read “How revenue flows into profit and expenses”.

## Manual caption comparison

1. Open Chart in English at 1141 × 1399 in Local mode. Use the light theme.
2. Move the pointer outside the plots. Wait for the opening animation to finish.
3. Match Browser Share to the opening image. Compare the muted note below the heavier “Chrome leads by 44 points”.
4. Scroll until the regional ring ends at y 489. Compare the centered dollar note with view 2.
5. Scroll until Monthly Revenue and the regional bars end at y 921. Compare both left-aligned notes with view 4.
6. Check the measured lettering above. Reject clipped letters, swapped notes, extra captions and equal emphasis on headline and note.
7. Continue through view 17. Match each note to its own title, variant and headline in sections 1 through 8.
8. Narrow the panel to 608 pixels. Allow wrapping. Reject overlap with the plot, the headline or adjacent cards.
9. Return to the opening position. Compare dark Browser Share with the [dark capture](../../../../design/explorer-review/reference/dark/13-chart.jpg).
10. Repeat in signed Server mode. Record the mode, card, capture, text and any mismatch.

The desktop tests compare the named notes and their layout boxes.
They check the resolved headline weight and note color for each card in both themes.
For both annual statements they also check the resolved title weight.
Compare the actual lettering, line breaks and ink bounds in the window.

## Reject differences

Reject extra or missing cards, swatches, icons, labels, separators and toolbar actions.
Reject wrong sizes, reversed alignment, clipped labels, horizontal overflow, displaced tooltips and changes to the scroll position on Replay.
Check the screenshots for type weight, text wrapping, border radius, theme colors, gradients, swatch fills and icon artwork.
Also compare leader placement, grid dashes, hover dimming, tooltip clipping, band opacity and animation timing by direct observation.
The desktop checks cannot establish those details. Only the opening view has a dark reference.

### Net Cash Flow caption

[Page 7](../../../../design/explorer-review/reference/light/13-chart-page7.jpg) shows 2025 below Net Cash Flow.
Show “$88K net for the year” in the shared semibold style.
Show “Revenue less expenses; the axis sits at zero” below it in muted text.
Keep the numeric total available to assistive technology without adding a second visible total.

### Sign colors on page 7

[Net Cash Flow on page 7](../../../../design/explorer-review/reference/light/13-chart-page7.jpg) places Surplus before Deficit.
The [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L950-L978) uses the same sign color for the bar, amount and pointer reading.
The [default theme](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/theme/default-theme.json) selects green 600 and red 600 in both modes.
Use the [monthly values](values.md#monthly-metrics) for the twelve signs. Compare the value axis with the zero line.

### Pointer between plots

[Page one](../../../../design/explorer-review/reference/light/13-chart.jpg) shows Visitors above Traffic Sources.
Use the [daily counts](values.md#daily-devices) and [five channels](values.md#traffic-sources).
The [pointer example](../../features/03-story.md#L1056) supplies the change between frames.
Move from May 16 to Organic Search without scrolling. Check only the new box remains.
Compare all five sectors before and after the move. Organic Search grows and the other four fade.
