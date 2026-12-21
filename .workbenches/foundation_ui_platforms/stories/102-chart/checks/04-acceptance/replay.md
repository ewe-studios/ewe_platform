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
