# Visitors and preview checks on 21 December 2026

The [59 focused checks](focused-results.tsv) pass on the simulated Mac desktop.
The test list retains all 4,349 names. Formatting and strict Clippy pass.

Both delivery modes originally show weekday values instead of the first two April readings.
The corrected detail uses the [daily counts](../../../../checks/desktop-chart-review/fixtures/README.md) for 91 days.
The opening checks compare the first two days, the common baseline and the relative bar heights.
Update and Reset operate on the preview. The detail stays read-only.
The Carousel route checks the preview controls before opening the detail.

The mixed routes keep one desktop session across asynchronous calls.
The desktop contains a thread-local application handle. These two registrations require the scoped runner.

Run each listed registration from the repository root. Replace NAME with the full registration name.

```sh
cargo test --locked --offline --profile uat -p component_explorer --features desktop-headless-acceptance --test desktop_headless -- --exact NAME --test-threads=1
```

The fixture check covers all dates. It cannot establish how each date appears on screen.
[Issue 2804](https://github.com/ewe-studios/ewe_platform/issues/2804) remains open for date presentation, colors, footer, Replay, other chart data and pointer behavior.
