# Monthly lines and areas on 21 December 2026

[Issue 2804](https://github.com/ewe-studios/ewe_platform/issues/2804) compares the gallery with the Kit examples.
Read [the monthly table](values.md#monthly-metrics), [the four line examples](visuals.md#5-lines) and [the area examples](visuals.md#6-areas).

Monthly recurring revenue (MRR) uses dollars. K means one thousand.
The year comparison divides the change by the earlier amount before rounding.

| Card | Check in the Chart specification | January | December | Footer |
| --- | --- | ---: | ---: | --- |
| 25 | `monthly_recurring` | 39,206 | 53,464 | Up 3.7% |
| 26 | `monthly_conversion` | 2.33 | 3.31 | Down 3.2% |
| 27 | `monthly_subscriptions` | 1,208 | 1,707 | Up 1.7% |
| 28 | `monthly_deploys` | 19 | 35 | Up 16.7%, 360 deploys in 2025 |
| 29 | `monthly_active_users` | 8,921 | 11,779 | Up 1.3% |
| 30 | `monthly_sessions` | 29,237 | 38,768 | Down 6.3% |
| 31 | `monthly_year_change` | 38,400 against 31,900 | 61,500 against 41,000 | Up 37.2% for the year |

The December tooltip shows $62K and $41K. The exact amounts give +50.0%.
The footer compares 582,300 with 424,500. The monthly change does not replace the annual trend.

## Reference images

- [Recurring revenue and conversion](../../../../design/explorer-review/reference/light/13-chart-page11.jpg)
- [Subscription steps and deployment dots](../../../../design/explorer-review/reference/light/13-chart-page12.jpg)
- [Two flat fills](../../../../design/explorer-review/reference/light/13-chart-page13.jpg)
- [Two fading fills](../../../../design/explorer-review/reference/light/13-chart-page14.jpg)

## Checks

Start from the gallery in each desktop mode. Search for Chart and activate the visible item.
Scroll to each plot. Compare the twelve readings per series against the independent table.
Check the first and last tooltips, trend and note. Check both years and their legend colors.
The driver records the marker heights, sample shapes, line detail, fill colors and baseline positions.
The outcome steps compare those observations without operating the desktop.

Use the shared Cargo target on macOS. Build the user acceptance testing (UAT) profile.

```sh
cargo test --locked --offline --profile uat -p component_explorer \
  --features desktop-headless-acceptance --test desktop_headless -- \
  --test-threads=2 ::monthly_recurring ::monthly_conversion ::monthly_subscriptions \
  ::monthly_deploys ::monthly_active_users ::monthly_sessions ::monthly_year_change \
  ::smooth_line:: ::straight_line:: ::stepped_line:: ::line_with_dots:: \
  ::smooth_area:: ::linear_area:: ::gradient_area:: ::chart_card_heights \
  ::visitors_guide ::chart_styles_change_the_painted_geometry \
  ::chart_cards_have_bounds_and_follow_group_order ::back_after_reset
```

Run the two exact Replay registrations separately.

```sh
cargo test --locked --offline --profile uat -p component_explorer \
  --features desktop-headless-acceptance --test desktop_headless -- \
  --exact chart::desktop::desktop_local::replay chart::desktop::desktop_in_process_server::replay
```

## Baseline

On revision `204127048`, the first run failed 14 checks in 566.93 seconds.
Both modes showed the same seven weekday headings. For example, Conversion Rate showed “Straight line”.
The twelve fixture records matched every column of the monthly table before the product change.
The corrected detail reads eight series. The visits preview keeps its own Tuesday and Reset controls.

## Results and limits

After the correction, all 14 monthly checks passed in 561.96 seconds.
The stronger color check then failed in both modes. The headless font returned no glyph sprites inside the plot.
The driver now reads the inherited foreground during preparation of the actual change row.
The signed and local checks both measured `#16A34A` after the combined build.
They passed in 54.09 and 54.07 seconds respectively.
The twelve checks for heights, order, styles, Visitors, Replay and preview navigation also passed.
All 56 guide checks passed. Each example supports Home, Right, Escape and pointer return in both modes.
The 28 local checks took 1,438.03 seconds. The 28 signed checks took 1,425.70 seconds.
The 82 distinct registrations have passing results across the independent and combined builds.
The final combined executable repeated the exact color checks in 53.01 seconds locally and 53.14 seconds through the signed server.

These tests inspect the desktop scene. They do not establish pixel equivalence to real Kit windows.
Check the curve shape, gutters, icon alignment and tooltip placement at both reference widths in real windows.
