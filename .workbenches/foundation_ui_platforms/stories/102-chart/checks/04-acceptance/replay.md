# Chart Replay on the simulated Mac desktop

[Kit motion rules](../../features/03-story.md#follow-replay-across-chart-families) · [Toolbar reference](../../../../design/explorer-review/reference/light/13-chart-page4.jpg)

Run the same scenarios with the local and signed in-process server hosts.

```sh
cargo test --locked --offline --profile uat -p component_explorer \
  --features desktop-headless-acceptance --test desktop_headless -- \
  chart::desktop::desktop_local::replay chart::desktop::desktop_in_process_server::replay \
  ::chart_card_heights --test-threads=2
```

The driver opens Chart through the sidebar and clicks the visible Replay button.
It records the toolbar position, scroll offset, plot position and summary before and after activation.
The steps compare the saved observations.

| Registration suffix | What the scenario checks |
| --- | --- |
| `chart_card_heights` | The 38 plots stay in 400-point cards. Each group wraps independently at the six specified panel widths. |
| `replay` | Signups starts at zero. All 12 bars reach 68.36% after 250 milliseconds, 93.75% after 500 milliseconds and full height after one second. All 32 device segments keep their heights. |
| `replay_reduced_motion` | All 12 Monthly Revenue bars immediately have their final heights. |
| `replay_cash_flow` | June and August extend down. The other ten bars extend up. The summary includes −$900 and −$600. The yearly net stays $88K. |
| `replay_at_the_bottom` | At the lower scroll limit, the final card keeps its position, summary and toolbar before, during and after Replay. |
| `replay_at_the_final_pair` | At the lower scroll limit, the two statement drawings reveal from the left. The driver measures their drawing masks. |

## Failure evidence and limits

Both initial opening checks fail because the clockwise arrow and Replay button are missing.
The first six motion checks then fail with `Missing offset`.
The Chart scroll view needs a retained scroll handle to preserve and measure its position across an update.
The fixed toolbar stays outside that scroll view.

## Card height and responsive rows

[Opening positions](visuals.md#measured-image-pixels) · [Annual cards](../../../../design/explorer-review/reference/light/13-chart-page17.jpg)

At 1141 × 1399 the original Visitors card measures 6246 points vertically.
Both annual cards measure 1332 points. The table of readings shares the plot's layout column.
At 1320 × 900 the last plot ends at 118 points. The original visible pane starts at 203 points.
Both hosts reject the missing plots.

The gallery now keeps the complete text readings as an accessible alternative.
The visible card contains its heading, plot and caption.
The first responsive check finds a 15-point left inset. At 607 points the extra point fits a second card.
Symmetric 16-point insets restore the breakpoints. The tests keep the original expected column counts.

| Window or panel | Observation |
| --- | --- |
| Window 1141 × 1399 | Check the opening card and the next two row positions within two points of Kit. Check Signups beside Visitors by Device. |
| Panel widths 607, 608, 903, 904, 1199 and 1200 | Expect one, two, two, three, three and four columns. Measure insets, gaps, equal widths and plot containment. |
| Window 1320 × 900 | Both statement cards fit above the footer. Their lower edges remain at 855 points through Replay. |
| Window 1320 × 1399 | Both cards end at 1354 points. Both drawings reveal from the left without moving their captions. |

The driver reads each statement heading, period and revenue finding inside the visible card.
The steps also compare the full summary and the drawing mask after activation.
The full summary contains the reading table for assistive technology.

[Issue 2804](https://github.com/ewe-studios/ewe_platform/issues/2804) still covers label placement, other series and pointer behavior.
The measurements do not verify every caption, label fade, color or chart shape.

## Compare the chart families

[RotateCw](../../../../design/kit-icons/rotate-cw.svg) appears before Replay.
Use [page one](../../../../design/explorer-review/reference/light/13-chart.jpg) for Visitors and the circular charts.
Use [page two](../../../../design/explorer-review/reference/light/13-chart-page2.jpg) for the radar grid and profiles.
Check [Signups and all eight device stacks](../../../../design/explorer-review/reference/light/13-chart-page4.jpg).
Compare [monthly lines](../../../../design/explorer-review/reference/light/13-chart-page11.jpg) and [area plots](../../../../design/explorer-review/reference/light/13-chart-page13.jpg).
Check [prices and candles](../../../../design/explorer-review/reference/light/13-chart-page15.jpg) and [annual reports](../../../../design/explorer-review/reference/light/13-chart-page17.jpg).

Keep the toolbar stationary before and after scrolling. Choose the visible control.
At 250 and 500 milliseconds, compare each drawing with the [specified progress](../../features/03-story.md#follow-replay-across-chart-families).
Compare data and plot positions at each frame. Check the final drawing after one second.

### Label opacity

Use the [regional pie and fixed radar grid](../../../../design/explorer-review/reference/light/13-chart-page2.jpg),
[bar values](../../../../design/explorer-review/reference/light/13-chart-page7.jpg) and [flow captions](../../../../design/explorer-review/reference/light/13-chart-page17.jpg).
The Kit files `pie_chart.rs`, `bar_chart.rs` and `sankey_chart.rs` set the opacity.
The outer text and leader lines start fading in at 70% of the pie sweep.
Bar values and flow captions follow drawing progress. Reduced motion immediately shows all labels.

| Elapsed milliseconds | Bar and flow | Outer pie text | Leader alpha byte |
| --- | ---: | ---: | ---: |
| 0 | 0 | 0 | 0 |
| 250 | 0.6836 | 0 | 0 |
| 500 | 0.9375 | 0.7917 | 67 |
| 1000 | 1 | 1 | 85 |

The [shared chart](../../../../../../backends/foundation_ui/src/components/charts/mod.rs#L581) sets the final line color to `0x88888855`.
Alpha measures opacity from 0 to 255. Multiply 85 by the outer text opacity and discard the fractional part.
Keep the red, green and blue channels at 136 each.

### Original failures on 21 December 2026

The local and signed in-process desktop modes both rejected the original renderer.
All eight failures use the original gallery from `f51cb2aa5` and the new observations.

| Check name | Original first frame |
| --- | --- |
| `replay_amounts` | The Top Products value has full opacity. |
| `replay_captions` | The annual report caption has full opacity. |
| `replay_radar` | Six spokes and four rings collapse to the same center at (481, 795.5). |
| `replay_sweep` | The regional label has full opacity before its sector appears. |

Check `replay_visitors`, `replay_line`, `replay_area`, `replay_intraday` and `replay_candles` for the left-to-right drawing masks.
Check `replay_after_scrolling` for the first visible frame and the return after a second scroll.
Check `replay_without_motion` for immediate completion of all three fades and the radar profile.

### Desktop results on 21 December 2026

The local and signed in-process desktop modes each pass 16 Replay checks.
Both modes use the same product code. The tests use simulated time and the desktop renderer.
The first test run expected full opacity on the leader lines. That check confused the text with its line.
The corrected check measures each color and opacity separately. Both affected cases pass again in each mode.

| Check group | Local | Signed server |
| --- | ---: | ---: |
| Visitors, line, area, intraday and candles | 5 | 5 |
| Pie sweep, radar profile, bar amounts and flow captions | 4 | 4 |
| Offscreen restart and reduced motion across four examples | 2 | 2 |
| Existing stack, cash, scroll and reduced motion checks | 5 | 5 |

The checks compare the leading icon, toolbar position, visible data and scroll position.
The eight device stacks keep all four segments. The radar grid keeps all six spokes and four rings.
The headless checks do not replace the [live visual comparison](check.md).
