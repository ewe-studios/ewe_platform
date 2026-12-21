# Shell visual comparison

Use the light Kit images in Local and in-process Server desktop sessions.
Coordinates are approximate screenshot pixels from the upper left. Bounds use left, top, width, height.
Both images measure 1141 × 1399. Page two scrolls the body up 104 pixels.
Source sizes below use pixels or root font units (rem). The reference uses 16 pixels per rem.
A tick is one market update. Rates and prices in these pictures are samples.

## [Shell header](../../../../design/explorer-review/reference/light/63-shell-visual-only.jpg)

Measured • The sidebar ends at x254. Shell has a gray selection at (12,574,230,28).
The fixed white header spans y34–135 with a thin gray bottom rule.
Left-align bold black Shell near (271,60) and gray description near (271,100).
Use “Run a ticking JavaScript quote board beside a Rust one, sharing state through a native module.”
Keep 16 pixels of horizontal inset. The bottom bar starts at y1370. Only the body scrolls.
No Shell icon accompanies the title. Reject wrapped or scrolling header text at this size.

## [Rust](../../../../design/explorer-review/reference/light/63-shell-visual-only.jpg)

Measured • Gray heading at (271,155), outlined Pause at (666,152,45,20).
White rounded card (271,184,440,365) has a thin gray border and 16 pixels of padding.
Bold Live quotes starts at (288,204). Below it read “Drawn by shell_story.rs · prices read from Entity<Market>”.
Right-align “0 / 10 watched” above “tick 975”. Muted headers at y250 read Symbol, Last, Change, Volume.
Leave the company column unnamed. Rules at y266 and y499 enclose ten rows.
First row center y289, last y478. Left edges x296 and x382 start symbol and company.
Right edges x508, x582 and x672 end price, percentage and volume.
At y512 place muted “Nothing on the watchlist” opposite Watch all and disabled Clear.

## [JavaScript · gpui-shell](../../../../design/explorer-review/reference/light/63-shell-visual-only.jpg)

Measured • Repeat Rust geometry and typography 456 pixels to the right. Card starts at x727 after a 16 pixel gap.
Keep Pause then Reload script at the top right. Use “Drawn by main.js · prices imported from "market"”.
Insert Summary before Watch all and Clear. The image clips the right edge, including parts of Reload script and Clear.
Check the complete labels at a wider width. Do not remove or wrap columns.

Measured • The first image shows both top borders at y184 and both bottom borders near y549.
The [second image](../../../../design/explorer-review/reference/light/63-shell-visual-only-page2.jpg) clips the board tops at y135.
The visible bottom edges move to y445. The top edge at y80 is inferred from scrolling.
The JavaScript right edge at x1167 is inferred from equal widths. Only 414 pixels fit after x727.
Apple and NVIDIA symbol centers lie near (775,289) and (775,310) before scrolling.
After scrolling use (775,185) and (775,206). Both images show resting rows. Neither shows a paused hover.

Source • Both boards use equal flexible columns. Use 0.8125 rem semibold titles with 1.3 line height and 0.6875 rem body with 1.4 line height.
Use 0.75 rem block gaps, 0.125 rem vertical row padding and row gaps, and 0.5 rem horizontal padding and gaps.
Reserve 4.875 rem for medium symbols. Truncate muted company names in the flexible space.
Reserve 4.25, 4.125 and 5.125 rem for Last, Change and Volume.
Use green above +0.0005 price change, red below −0.0005 and foreground otherwise for Last and Change.
Volume stays muted. Reserve a 0.375 rem circle after volume. Fill it with primary color only when watched.
Hover uses a muted background. Use text buttons with small outlines and 0.25 rem gaps. Resume replaces Pause independently.
Disable Watch all at ten and Clear at zero. Hide the empty hint after a watch.
Summary replaces the script hint with “Reading the session…” then leader, laggard and average signed percentages.
Reject stars, extra change columns, duplicate symbols, shifted marks and Activity or Events tabs.

Measured • Both boards show these rows in order. The [second view](../../../../design/explorer-review/reference/light/63-shell-visual-only-page2.jpg) starts at the headers.

|Symbol|Company|Page one Last / Change / Volume|Page two Last / Change / Volume|
|---|---|---|---|
|AAPL.US|Apple|218.07 +1.76% 1,951,469|219.34 +2.36% 2,180,694|
|NVDA.US|NVIDIA|120.25 +1.82% 1,907,256|119.76 +1.39% 2,114,974|
|MSFT.US|Microsoft|407.99 -3.21% 1,886,965|405.75 -3.74% 2,111,867|
|TSLA.US|Tesla|250.69 +0.35% 1,929,126|250.96 +0.45% 2,156,821|
|AMZN.US|Amazon|188.55 +1.19% 1,924,103|187.47 +0.61% 2,145,515|
|GOOGL.US|Alphabet|163.96 -0.79% 1,924,829|163.04 -1.35% 2,134,866|
|META.US|Meta|487.00 -3.02% 1,991,499|490.22 -2.38% 2,208,342|
|700.HK|Tencent|389.57 +4.61% 1,967,456|391.87 +5.23% 2,175,057|
|9988.HK|Alibaba|77.36 -1.01% 1,912,661|77.40 -0.96% 2,145,410|
|0005.HK|HSBC|59.45 -4.19% 1,938,535|59.45 -4.19% 2,148,125|

## [Render frequency](../../../../design/explorer-review/reference/light/63-shell-visual-only.jpg)

Measured • Left gray heading (271,589) above two muted lines.
“A script render and a GPUI frame are not the same event. Change the feed and watch the two counters come apart.”
At (706,585,419,32) use a rounded gray strip with one white selected segment.
Order Off, Quotes · 50 ms (selected), Quotes · 16 ms, Repaint only · 16 ms. The last label clips here.
No icons or extra selections. Source caps the strip at 32 rem.
The white rounded panel (271,651,854,176) has a thin gray border.
Align muted labels at x288,545,649 near y674. Below each use bold black values then muted details.
Source gaps are 24 pixels between readings and 8 between blocks.

|Reading|First image|[Second image](../../../../design/explorer-review/reference/light/63-shell-visual-only-page2.jpg)|
|---|---|---|
|Script renders|6/s · 1.96 ms describing · 0.04 ms in host calls|20/s · 1.40 ms describing · 0.03 ms in host calls|
|Frames drawn|10/s · 0.76 ms each|40/s · 0.46 ms each|
|Feed|Quotes · 50 ms · every price moves every 50 ms|Quotes · 50 ms · every price moves every 50 ms|

Follow with “Slowest single script render this run: 2.66 ms” then “Shape repeated on 4 of 4 rebuilds (100%): the values moved and the structure did not.”
Page two shows 3.24 ms and 20 of 20.
End with “The script reads the prices, so every tick invalidates its snapshot: script renders track the feed, not the frame rate.”
Reject reversed readings or hard-coded rates.

## [Native motion · gpui-shell](../../../../design/explorer-review/reference/light/63-shell-visual-only.jpg)

Measured • Gray heading (271,867), outlined Reload motion (1034,863,91,20), muted description at y890.
“A separate ScriptView with pixel targets. Clicking a control retargets transition or spring tracks; GPUI owns every in-between frame.”
White rounded panel (271,914,854,316) with thin gray border and 16 pixel inset.
At x288 stack bold Native motion, “Transition samples pixel left, width, and opacity targets on native frames.” and controls at y989.
Use Spring in the sentence when selected. Gray segmented strip with white Transition ✓ then Spring precedes outlined Run motion.
Only one text check appears. No icon buttons. Gray rounded stage (288,1037,820,176) contains the card (309,1086,132,80).

Source • Use 14 and 12 pixel heading and body, 4 pixel text gap and 12 pixel group gaps.
Segments are 30 high with 2 pixel gap and inset. Action height is 36.
Inside the stage show muted OPEN and LIVE TICK at (20,18) and (200,18) in 9 pixel type.
One pixel line at (24,88) spans 316 pixels between 8 pixel dots.
The white bordered card has 12 pixel padding and 8 pixel row gap.
Show AAPL (12), accent dot (6), Live (10), then bold $228.26 (16) and accent +1.84% (11).
Run motion changes left from 20 to 200, width from 132 to 148 and opacity from 0.72 to 1.
Keep top 48 and height 80. Send back reverses this. Changing policy alone must leave the card still.
At (20,144) use muted 10 pixel “Native frames interpolate the card; JavaScript only changes its target.”
Reject cropped card content and extra tracks.

## [Where the boundary is](../../../../design/explorer-review/reference/light/63-shell-visual-only-page2.jpg)

Measured • Gray heading (271,1165), muted explanation at y1189 over two lines.
“The script holds no host object. Market data crosses the one native module this story registered; appearance comes from gpui-shell's call-scoped context.”
White rounded card (271,1228,854,102), thin gray border and 16 pixel padding.
Source • Left-align medium dark labels in 192 pixels. Leave 12 pixels before muted details. Use small text and 4 pixel row gaps.
Measured • Rows start near x288 and x492 at y1251,1275,1299.
No icons, buttons, fourth row or clipping after scrolling.

|Call|Detail|
|---|---|
|native("market")|quotes() · ticks() · watch(symbol) · watch_all(on)|
|cx.theme()|read-only semantic colors, spacing, radius and mode|
|Editing main.js|needs no rebuild: press Reload script above|

## Check the paused JavaScript rows with the feed off

Repeat in Local and in-process Server modes. Use the [first view](../../../../design/explorer-review/reference/light/63-shell-visual-only.jpg) at 1141 × 1399.
The source defines the [hover fill](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/js/quotes/ui.js#L143-L155)
and [reporting interval](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shell_story.rs#L724-L739).

1. Open Shell with no watches. Select Off. Record both ticks, prices and volumes.
2. Check “nothing is driving the board” and “No feed: hovering the script panel draws frames and runs no script.”
3. Select JavaScript Pause. Verify Resume on JavaScript and Pause on Rust. Keep Off selected.
4. Park the pointer on the JavaScript heading. Wait two seconds. Record Frames drawn and Script renders.
5. Move to Apple, then NVIDIA, at the coordinates above. Do not click.
6. Check one muted rounded highlight across the hovered row. The previous row clears. Rust stays unchanged.
7. Alternate between those rows for two seconds. Compare the last complete second with the still interval.
8. Require more Frames drawn and Script renders at 0/s. Both ticks, prices, volumes and watch counts must stay fixed.
9. Return to the heading. Verify both highlights disappear. Save the still and moving readings with the row captures.

The host draws during simulated pointer and clock events. Repeat manually to exclude redraws from the test host.
Use the light theme to check the exact muted fill and corner radius. Reject extra marks, changed text or a shifted row.

## Evidence still needed

Inspect both modes for exact font weights, glyphs, radii, borders, padding, hover, color tokens, opacity, clipping and scroll alignment.
Check disabled button styling, Summary loading and results, pause explanations, timing details and motion interpolation.
Check for extra unnamed rows, controls and icons. Capture each mismatch with section, state and coordinates.
Only light images exist. Dark appearance requires separate evidence.
