# Chart data review, 21 December 2026

Compare the [38 cards and images](../../features/03-story.md#read-all-38-chart-cards-in-order)
with the [approved values](values.md) and the
[Kit chart source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L515).
The [Kit fixtures](https://github.com/longbridge/gpui-kit/tree/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/fixtures)
supply the input values. A data match does not confirm the appearance of a card.

## Data sources

The original comparison used Explorer revision `5ab5a331e`. This table includes the [four circular chart corrections](round.md), the [five solid bars](solid-bars.md), the [six shaded bars](gradients.md) and the [five price charts](prices.md).
The main example file is `src/panels/visual_information.rs` in `component_explorer`.
The monthly bar and device examples use `src/panels/visual_information/chart_replay.rs`.

| Cards | Kit input | Explorer input and result |
| --- | --- | --- |
| 1 | Daily devices | All 91 dates and 182 counts match. See the [Visitors checks](#visitors). |
| 2 | Traffic sources | All five counts match. Direct has 4,820 of the 16,430 visitors. |
| 3 | Browsers | All five shares match. Chrome has 63.4 percent. The center rounds this to 63 percent. |
| 4 | Plans | All four counts match. Free has 6,420 of the 9,310 accounts. |
| 5 | Regions | All five amounts match. North America contributes 128,400 of the 334,000 dollars. |
| 6–9 | Product scores | All twelve product scores match. See the [six dimensions and grades](radar.md). |
| 10 | Monthly revenue | All 12 amounts in `monthly` match. Total revenue is 582,300. |
| 11 | Regions | The [five regional revenues](solid-bars.md) total 334,000 dollars. |
| 12 | Daily devices | `devices` uses the first eight dates from the same fixture as Kit. |
| 13 | Monthly signups | All 12 counts in `monthly` match. The total is 5,290. |
| 14–15 | Orders and refunds | The [two monthly series](solid-bars.md) have all 12 values each. |
| 16–17 | Products and pages | The [six products and five pages](solid-bars.md) follow source order. |
| 18 | Monthly cash flow | All 12 revenue and expense pairs in `monthly` match. The difference totals 88,400. |
| 19–20 | Downloads and refunds | The [shaded bars](gradients.md) show all 12 monthly readings for each series. |
| 21–22 | Pages and products | The [horizontal bars](gradients.md) show five pages and six products in source order. |
| 23–24 | Sessions and orders | The [shaded bars](gradients.md) show all 12 monthly readings for each series. |
| 25–28 | Recurring revenue, conversion, subscriptions and deploys | The [four lines](monthly-lines.md) use all 48 monthly readings. |
| 29–31 | Active users, sessions and revenue comparison | The [four area series](monthly-lines.md) use all 48 monthly readings. |
| 32 | Intraday prices | The first 312 minutes use 391 time slots. The guide stops at 14:41. |
| 33–36 | Daily stock prices | All four cards use 40 sessions. Only the body width and label spacing change. |
| 37–38 | Annual reports | `annual_charts` reads both years from a byte-identical copy of the Kit income statement. |

All 38 cards now use their source data. Keep the remaining visual checks open under [issue 2804](https://github.com/ewe-studios/ewe_platform/issues/2804).
Keep the three weekday records for the editable preview.

## Visitors

Compare the [light reference](../../../../design/explorer-review/reference/light/13-chart.jpg)
and the [dark reference](../../../../design/explorer-review/reference/dark/13-chart.jpg).
The [daily table](values.md#daily-devices) gives the independent expected values.
Both delivery modes first failed the visible Desktop legend check.
Both also showed one guide point instead of two.

The series have 37,250 visits together.
The last two seven-day periods total 3,446 and 2,779 visits.
The decrease rounds to 19.4 percent.

The Mac tests use the simulated desktop at 1141 × 1399.
Run the six new checks in local and signed server modes.

```sh
cargo test --locked --offline --profile uat -p component_explorer --features desktop-headless-acceptance --test desktop_headless -- ::visitors_guide ::visitors_series --test-threads=2
```

- `visitors_series` compares the 182 curve heights with the table, each relative to the desktop peak of 499.
  It checks both painted legend swatches, both outlines, both gradient endpoints and the 11 dates.
  It checks the title, period, weekly change, downward icon position and total caption.
- `visitors_guide_april_first` checks April 1 above Desktop 222 and Mobile 111.
- `visitors_guide` checks May 16 above Desktop 338 and Mobile 169.
  Both pointer checks compare the horizontal positions and heights of both dots.
  The complete three-line string excludes an added total.

The earlier regression run covers keyboard Home, pointer return, reduced motion Replay and a return from the preview.
The simulated checks do not establish a pixel match on a live Mac window.

All six focused checks pass on 21 December 2026.
Formatting and strict Clippy pass for the Explorer and both shared libraries.
Refresh the media inputs after switching source archives on the same Cargo target.
The first retry used another archive's checkbox media list. The next build used the correct input files.
