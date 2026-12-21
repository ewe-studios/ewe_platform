# Revenue and four directional bar charts on 21 December 2026

For [issue 2804](https://github.com/ewe-studios/ewe_platform/issues/2804), compare the
[regional bars](../../../../design/explorer-review/reference/light/13-chart-page3.jpg),
[orders and refunds](../../../../design/explorer-review/reference/light/13-chart-page5.jpg)
and [products and pages](../../../../design/explorer-review/reference/light/13-chart-page6.jpg).
Read the [input values](values.md#regions) and [original files](../../../../checks/desktop-chart-review/fixtures/README.md).

The initial Explorer revision was `eb2703a32`.
Card 11 showed “Daily visits” with Monday, Tuesday and a negative adjustment.
Cards 14 through 17 showed “Bottom aligned”, “Top aligned”, “Left aligned” and “Right aligned”.
Each showed Monday, Tuesday and Wednesday.
The preview keeps the original visits and the controls for Tuesday.

| Card | Scenario | Source count | Total | First pointer reading |
| --- | --- | --- | --- | --- |
| 11 | `solid_regional_bars` | 5 regions | 334,000 dollars | N. America, Revenue 128400 |
| 14 | `solid_monthly_orders` | 12 months | 20,529 orders | Jan, Orders 1479 |
| 15 | `solid_monthly_refunds` | 12 months | 709 refunds | Jan, Refunds 49 |
| 16 | `solid_product_units` | 6 products | 9,700 units | Pro plan, Units 3240 |
| 17 | `solid_page_views` | 5 pages | 52,400 views | /pricing, Views 18400 |

Each pointer reading uses two lines. The test compares the painted text with the exact feature example.
It checks all category names, compact amounts, source values, relative lengths, directions, colors, findings and notes.
It checks the regional legend against the bar fills.
The scale limits follow the reference. For example, January has 1,479 orders on a scale to 4,000.

The desktop driver opens the gallery, searches for Chart and clicks its visible sidebar item.
It sends wheel input and checks the plot position before it points at the first bar.
It saves the results before the outcome steps compare them against the independent tables.

## Evidence

The first run failed all ten checks in 368.65 seconds. Both modes showed the same five wrong titles.
After the data and pointer corrections, all ten checks passed in 429.45 seconds.
A separate regression checked that both visits bars still start at the same zero.
The [sector correction](sector-guides.md) keeps a rectangle with a tooltip distinct from a circular sector.

## Repeat the checks on macOS

Use the shared Cargo target. Build the desktop tests with the user acceptance testing (UAT) profile.
Run these filters from the workspace root.

```sh
cargo test --profile uat --locked --offline -p component_explorer \
  --features desktop-headless-acceptance --test desktop_headless -- \
  --test-threads=2 ::solid_ ::traffic_sources ::browser_share \
  ::signed_adjustment ::chart_signed_bars_extend_from_the_same_zero \
  ::chart_styles_change_the_painted_geometry ::chart_card_heights \
  ::chart_cards_have_bounds_and_follow_group_order ::signed_bar:: ::bar_from_
```

We used separate processes for the local and signed server modes. Both used the same desktop test executable.
We compared the registered test names with each completed result.

| Coverage | Passed |
| --- | ---: |
| Five source data examples in both modes | 10 |
| Pie segments and ring holes in both modes | 4 |
| Preview, layout and geometry checks | 7 |
| Hover, Right, Home and Escape for five examples in both modes | 40 |
| Total distinct registrations | 61 |

All 61 checks passed. No check was skipped.
The final lint edit combined two identical match arms and added a digit separator to one expected value.
We rebuilt and repeated the two regional checks and the geometry check. All three passed.
Strict Clippy and Rust formatting checks passed.
The patch applies to `f2652cda3`, which includes the pointer correction.

## Limits

These checks use the headless desktop. We did not compare real window captures pixel by pixel.
Dashed guides, trend symbols, label fade during replay and pointer exit between bars still need visual review.
Check how the six-point rounded ends scale at other widths. The drawing uses the reference dimensions.
The five examples do not establish acceptance for the complete Chart gallery.
