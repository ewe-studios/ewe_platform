# Intraday and daily prices

Use the [Kit definitions](../../features/03-story.md#read-all-38-chart-cards-in-order)
and the [original price files](../../../../checks/desktop-chart-review/fixtures/README.md).
The independent [minute](values.md#intraday-prices) and [trading day](values.md#stock-prices) tables agree with all 431 source rows.

[Card 32](../../../../design/explorer-review/reference/light/13-chart-page14.jpg)
starts at 09:30 with 148.39. The last price is 150 at 14:41.
The 312 points use 391 time slots. No point follows 14:41.
The lowest observed price is 147.38. The lower bound is 146.725.
The guide stays at the last point when the pointer enters the empty region.

[Cards 33 and 34](../../../../design/explorer-review/reference/light/13-chart-page15.jpg)
and [cards 35 and 36](../../../../design/explorer-review/reference/light/13-chart-page16.jpg)
use the same 40 sessions. The final close is $185.97.
The low is $180.87. The high is $206.92.

| Example | Price test |
| --- | --- |
| `intraday_prices` | Inspect 312 points, the first price, three time labels and the empty range. |
| `daily_prices` | Use 80 percent of each slot. Label every fifth day. |
| `narrow_daily_prices` | Use 50 percent. Keep the daily wick centers. |
| `wide_daily_prices` | Use 100 percent. Keep the daily wick centers. |
| `sparse_daily_prices` | Use 80 percent. Label every tenth day. Inspect June 6 between labels. |

All four daily checks compare the open, high, low and close of each session.
The pointer checks cover June 2, June 6 and July 25.
The old last variant moved the wicks instead of changing the labels.
The editable preview retains the three weekday values.

Run these checks from the workspace root.

```sh
cargo test --profile uat --locked --offline -p component_explorer --features desktop-headless-acceptance --test desktop_headless -- ::intraday_prices ::daily_prices ::narrow_daily_prices ::wide_daily_prices ::sparse_daily_prices --test-threads=2
```

The ten baseline checks failed on weekday sample titles in both delivery modes.
The price change alone left daily tooltips empty.
The shared drawing correction in [issue #2850](https://github.com/ewe-studios/ewe_platform/issues/2850) excludes paths without a sweep.
All four daily variants then showed the first, fifth and final session values in both modes.
The raw first wick distances differed. The combined check compares both positions with 0.5 divided by 40.
Each position and their difference must stay within 0.0001 of the expected values.
