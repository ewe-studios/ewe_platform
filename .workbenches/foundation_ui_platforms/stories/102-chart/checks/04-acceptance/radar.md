# Radar charts on 21 December 2026

Compare the [four cards](../../../../design/explorer-review/reference/light/13-chart-page2.jpg)
with the [six dimensions](../../features/03-story.md#read-all-38-chart-cards-in-order)
and the [independent score table](values.md#product-scores).
The [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L686-L802)
sets the order, fills, grades and footers.
The [input file](../../../../checks/desktop-chart-review/fixtures/product-scores.json) preserves the original values.

The earlier plots used three weekdays. Their maximum was ten.
The two series represented the current week and the previous week.
Changing preview visits has no effect on the six product dimensions.

| Card | Test | Observation |
| --- | --- | --- |
| Product Score | `product_score` | Alpha totals 471. The displayed average rounds 78.5 to 78. |
| Alpha vs Beta | `alpha_vs_beta` | Beta totals 479. The guide shows Alpha first and Beta second. |
| Review Grades | `review_grades` | Performance and Usability have grade A. The guide shows the Alpha score without a title. |
| Beta Profile | `beta_profile` | Five grid rings sit behind the Beta outline. The outline has no fill. |

The [spoke examples](../../../114-radar-chart/features/03-story.md#read-each-spoke-and-grade) give six clockwise positions.
The square field without a legend measures 232 points. The field with a legend measures 204 points.
The standard radius equals 40 percent of the field height. The grade radius is 64 points.
The checks compare 30 values with their distances from the center. The tolerance is 0.35 points.
Each spoke must lie within half a degree of its reference direction.
The driver moves the pointer 35 percent of the way along each spoke.
The checks compare all 24 tooltips and the corresponding dot positions with the original values.
They also compare both legend colors, each fill, the grid rings and the six grade badges.

Run both desktop modes at 1141 × 1399.

```sh
cargo test --locked --offline --profile uat -p component_explorer --features desktop-headless-acceptance --test desktop_headless -- ::product_score ::alpha_vs_beta ::review_grades ::beta_profile --test-threads=2
```

Keep the editable Tuesday visits preview separate.
Run `opening_chart_shows_its_read_only_examples` and `chart_radar_keeps_both_series_when_preview_visits_change` for the shared route.
The second test compares both outlines before an update, after an update and after a reset.

## Results on 21 December 2026

The eight new checks fail against revision `eb2703a32`.
Product Score and Alpha vs Beta show “Current week”. Review Grades shows “Current week with points”.
Beta Profile shows “Current week outline”.
All eight checks pass against the replacement in local and signed desktop modes.
Six regression checks also pass. They cover both gallery openings, both product summaries, preview independence and chart geometry.

The earlier test names `radar_week_names` and `two_week_radar` remain available.
The scenarios now check product names and scores. Only the editable preview shows Tuesday visits.

The tests use the simulated Mac desktop. They do not compare live window pixels.
The [Kit theme](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/theme/default-theme.json)
uses a different grid shade for each appearance. See the [grid color check](#grid-colors).

All ten additional checks pass. Each mode covers Home, Right, Escape, pointer return and reduced motion Replay.
The final driver reads the order of the legend from its visible positions.
It checks each guide dot by angle and radius.
The final run passes all twelve checks, including the changed geometry driver and the two gallery openings.
Formatting and strict Clippy pass for the two shared libraries and Explorer.

## Grid colors

The first run in each mode reads `#A3A3A340` for every Product Score ring.
The [Kit palette](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/theme/default-colors.json#L344-L400)
specifies neutral 200 for the light appearance and neutral 800 for the dark appearance.
Both use 60 percent opacity.

| Appearance | Painted grid color | Rings | Spokes |
| --- | --- | ---: | ---: |
| Light | `#E5E5E599` | 17 | 24 |
| Dark | `#26262699` | 17 | 24 |

The last two digits specify opacity.
The driver opens each plot in view, reads the painted colors and activates Toggle theme.
It reads the same marks again. The checks compare all product outlines and fills in both appearances.

```sh
cargo test --locked --offline --profile uat -p component_explorer --features desktop-headless-acceptance --test desktop_headless -- ::radar_grid_colors --test-threads=2
```

The two cases pass on the simulated Mac desktop.
Each mode checks 82 grid strokes across the two appearances.
