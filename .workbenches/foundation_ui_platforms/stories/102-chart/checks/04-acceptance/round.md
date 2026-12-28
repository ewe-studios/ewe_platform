# Circular charts on 21 December 2026

Compare the [two upper cards](../../../../design/explorer-review/reference/light/13-chart.jpg)
and [two lower cards](../../../../design/explorer-review/reference/light/13-chart-page2.jpg)
against the [Kit measurements](visuals.md#2-round-charts).
The [fixture checksums](../../../../checks/desktop-chart-review/fixtures/README.md) identify all four source files.
The scenarios use [independent expected values](values.md#traffic-sources).

Before the correction, all 19 category values differed from the Kit input.
In local mode, pointing inside Direct showed “Direct: 28”.
In signed server mode, pointing inside Chrome showed “Chrome: 63”.
The original browser reading omitted the fraction and the percentage.
The original Direct reading used an approximate percentage instead of the visitor count.

| Card | Example | Expected source total | First pointer reading |
| --- | --- | --- | --- |
| Traffic Sources | `traffic_sources` | 16,430 visitors | Visitors 4820 (29.3%) |
| Browser Share | `browser_share` | 100 percent | Share 63.4 (63.4%) |
| Plan Mix | `plan_mix` | 9,310 accounts | Accounts 6420 (69.0%) |
| Revenue by Region | `regional_revenue` | 334,000 dollars | N. America 128400 (38.4%) |

Use the simulated Mac desktop at 1141 × 1399.
The driver opens the visible Chart card and sends wheel input to bring each plot into view.
It reads the sector outlines, legend labels, swatch colors, center labels and text alternatives.
It moves the pointer inside the first sector and records the painted tooltip, radial change and neighboring shade.
The scenario checks these saved observations against the expected values.
The four scenarios run independently in both modes.

```sh
cargo test --locked --offline --profile uat -p component_explorer --features desktop-headless-acceptance --test desktop_headless -- ::browser_share ::traffic_sources ::plan_mix ::regional_revenue --test-threads=2
```

The checks sample the first sector of each card.
They do not measure the pointer transition time or compare a live Mac capture.

## Results on 21 December 2026

The first corrected run passed six of eight checks.
The Revenue by Region labels had no space outside the drawing.
The final version gives each label a 78 by 16 point area.
Both regional checks then passed. The two runs cover all eight registrations.

Five regression checks passed before the last label change.
They cover Replay in both modes, returning to a regional sector, Home in Browser Share and Right in Plan Mix.
The Replay checks follow the existing Signups and device examples.
