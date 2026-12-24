# Shaded bars on 21 December 2026

Use the [plan with four reference images](../../plans/03-story.md#shaded-bars-on-21-december-2026).
Compare the [values](values.md#monthly-metrics) and [pointer examples](../../features/03-story.md#scenarios).
The [related bar examples](../../../111-bar-chart/features/03-story.md#compare-the-bar-label-with-the-pointer-value) also show February above a short bar.

The earlier gallery used three weekdays in all six cards. That gave 18 readings instead of 59.
The desktop checks failed on the old headings. For example, card 24 said “Diagonal gradient” instead of “Orders”.
The editable preview still uses three weekdays.

| Card | Check | Source and total | Growth direction | First pointer value |
| --- | --- | --- | --- | --- |
| 19 | `shaded_downloads` | 12 months, 27,101 | Up | Jan, Downloads 2051 |
| 20 | `shaded_refunds` | 12 months, 709 | Down | Jan, Refunds 49 |
| 21 | `shaded_pages` | 5 pages, 52,400 | Right | /pricing, Views 18400 |
| 22 | `shaded_products` | 6 products, 9,700 | Left | Pro plan, Units 3240 |
| 23 | `shaded_sessions` | 12 months, 452,512 | Up | Jan, Sessions 29237 |
| 24 | `shaded_orders` | 12 months, 20,529 | Up | Jan, Orders 1479 |

The checks read category names, counts, compact labels, summaries, headings, dates, findings and notes.
They compare the painted bar lengths with the source amounts and check the direction from the common baseline.
Downloads keeps twelve readings and displays four month names. The names are Jan, May, Aug and Dec.
The February tooltips show Downloads 1819 and Sessions 37784.

The desktop driver reads gradient colors, angles, bounds and corner radii from the painted rectangles.
Cards 19 through 23 fade to 70 percent opacity across each bar.
Sessions has four rounded corners with a radius of six points.
Orders has one diagonal transition at 45 degrees. Consecutive bars use progressively darker colors.
The solid examples retain their original paint.

Run both desktop modes on the Mac with the assigned shared storage.

```sh
cargo test --locked --offline --profile uat -p component_explorer --features desktop-headless-acceptance --test desktop_headless -- ::shaded_ ::solid_ --test-threads=2
```

These checks use simulated desktop scenes. They do not compare live screenshots or prove exact font rendering.
