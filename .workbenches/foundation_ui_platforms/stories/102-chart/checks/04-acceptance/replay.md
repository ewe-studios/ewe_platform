# Chart Replay on the simulated Mac desktop

[Kit motion rules](../../features/03-story.md#follow-replay-across-chart-families) · [Toolbar reference](../../../../design/explorer-review/reference/light/13-chart-page4.jpg)

Run the same scenarios with the local and signed in-process server hosts.

```sh
cargo test --locked --offline --profile uat -p component_explorer \
  --features desktop-headless-acceptance --test desktop_headless -- \
  chart::desktop::desktop_local::replay chart::desktop::desktop_in_process_server::replay --test-threads=2
```

The driver opens Chart through the sidebar and clicks the visible Replay button.
It records the toolbar position, scroll offset, plot position and summary before and after activation.
The steps compare the saved observations.

| Registration suffix | What the scenario checks |
| --- | --- |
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

The first four scenarios use a 1320 × 900 window.
At the bottom limit in that window, the first statement plot spans −62 to 118 points vertically.
The visible pane starts at 203 points. Both modes reject that observation.
The final card spans −521 to 811 points. Its center is above the pane.
At this size the driver tracks the visible lower edge and reads the card summary.
It rejects an edge outside the pane.
The final pair check uses a 1320 × 1399 window so the driver can inspect both plots.

[Issue 2804](https://github.com/ewe-studios/ewe_platform/issues/2804) still covers card height, label placement, other series and pointer behavior.
These measurements do not verify each chart family, label fades or the complete Kit page.
