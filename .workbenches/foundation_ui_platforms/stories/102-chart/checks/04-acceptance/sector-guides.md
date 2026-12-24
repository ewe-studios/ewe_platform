# Chart pointer checks on 21 December 2026

[Issue 2850](https://github.com/ewe-studios/ewe_platform/issues/2850) concerns a tooltip on a straight path.
A tooltip supplies a text equivalent for a mark.
The desktop host read the first straight line as a radius, even when the path had no arc.
The resulting sector had no angle. The pointer could not select the rectangle.
The sector reader now requires a positive sweep before it uses a radius.

Use the [ring reference](../../../../design/explorer-review/reference/light/13-chart.jpg) and the
[pointer examples](../../features/03-story.md#read-values-with-the-pointer).

- `traffic_sources` points at Direct. Read Visitors 4820 (29.3%).
- `browser_share` points at Chrome. Read Share 63.4 (63.4%). Move to the ring center and check that the tooltip clears.
- `solid_monthly_orders` points inside the first rectangle. Read Jan and Orders 1479 on separate lines.

The June 2 candle exposed the same problem in the price checks.
The initial signed run measured the rectangle but found no tooltip.
With the correction, both modes show these lines.

```
Jun 2
Open $181.36
High $185.18
Low $180.87
Close $184.10
```

On the Mac, all five price scenarios pass in each mode with the same sector correction.
Both modes also read the orders rectangle and clear the browser guide at the center.

Both the local and signed desktop runs on macOS pass `traffic_sources`, `browser_share` and all five rectangle checks.
Each run finishes seven checks in 299.29 seconds. No case is ignored.
The strict Rust lint and format checks pass.
The rectangle tests live with the solid bar and price examples. Run them with this host correction.
