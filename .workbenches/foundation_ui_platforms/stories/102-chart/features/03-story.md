# Feature: Chart — Story

## Context

This example tracks the series and summary. Kit registers `ChartStory` for this panel. Compare the eight groups in source order. Read 38 cards. Replay repeats the animation with the same data. The gallery has no score editor.

<!-- kit-reference-start -->
## Kit reference for Chart

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/chart_story/chart_story.rs`.

Page title — **Chart**

Page description — “Beautiful Charts & Graphs.”

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[TrendingUp](../../../design/kit-icons/trending-up.svg) · [TrendingDown](../../../design/kit-icons/trending-down.svg) · [RotateCw](../../../design/kit-icons/rotate-cw.svg)

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/trending-up.svg" width="24" height="24" alt="TrendingUp"> | TrendingUp | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/trending-down.svg" width="24" height="24" alt="TrendingDown"> | TrendingDown | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/rotate-cw.svg" width="24" height="24" alt="RotateCw"> | RotateCw | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/13-chart.jpg](../../../design/explorer-review/reference/light/13-chart.jpg) | 1141 × 1399 | 192, 591, 608, 1007, 1024 |
| [light/13-chart-page2.jpg](../../../design/explorer-review/reference/light/13-chart-page2.jpg) | 1141 × 1399 | 489, 522, 921, 938, 1337 |
| [light/13-chart-page3.jpg](../../../design/explorer-review/reference/light/13-chart-page3.jpg) | 1141 × 1399 | 489, 506, 905, 938, 1337, 1354 |
| [light/13-chart-page4.jpg](../../../design/explorer-review/reference/light/13-chart-page4.jpg) | 1141 × 1399 | 489, 522, 921, 938, 1337, 1354 |
| [light/13-chart-page5.jpg](../../../design/explorer-review/reference/light/13-chart-page5.jpg) | 1141 × 1399 | 505, 522, 921, 938, 1337, 1354 |
| [light/13-chart-page6.jpg](../../../design/explorer-review/reference/light/13-chart-page6.jpg) | 1141 × 1399 | 505, 522, 921, 938, 1337, 1354 |
| [light/13-chart-page7.jpg](../../../design/explorer-review/reference/light/13-chart-page7.jpg) | 1141 × 1399 | 505, 522, 921, 938, 1337, 1354 |
| [light/13-chart-page8.jpg](../../../design/explorer-review/reference/light/13-chart-page8.jpg) | 1141 × 1399 | 505, 522, 921, 938, 1337, 1354 |
| [light/13-chart-page9.jpg](../../../design/explorer-review/reference/light/13-chart-page9.jpg) | 1141 × 1399 | 505, 522, 921, 938, 1337, 1354 |
| [light/13-chart-page10.jpg](../../../design/explorer-review/reference/light/13-chart-page10.jpg) | 1141 × 1399 | 505, 522, 921, 938, 1337 |
| [light/13-chart-page11.jpg](../../../design/explorer-review/reference/light/13-chart-page11.jpg) | 1141 × 1399 | 489, 506, 905, 938, 1337, 1354 |
| [light/13-chart-page12.jpg](../../../design/explorer-review/reference/light/13-chart-page12.jpg) | 1141 × 1399 | 489, 522, 921, 938, 1337 |
| [light/13-chart-page13.jpg](../../../design/explorer-review/reference/light/13-chart-page13.jpg) | 1141 × 1399 | 489, 506, 905, 938, 1337, 1354 |
| [light/13-chart-page14.jpg](../../../design/explorer-review/reference/light/13-chart-page14.jpg) | 1141 × 1399 | 489, 522, 921, 938, 1337 |
| [light/13-chart-page15.jpg](../../../design/explorer-review/reference/light/13-chart-page15.jpg) | 1141 × 1399 | 489, 506, 905, 938, 1337, 1354 |
| [light/13-chart-page16.jpg](../../../design/explorer-review/reference/light/13-chart-page16.jpg) | 1141 × 1399 | 489, 522, 921, 938, 1337 |
| [light/13-chart-page17.jpg](../../../design/explorer-review/reference/light/13-chart-page17.jpg) | 1141 × 1399 | 505, 522, 921, 954, 1353 |
| [dark/13-chart.jpg](../../../design/explorer-review/reference/dark/13-chart.jpg) | 1141 × 1399 | 192, 591, 608, 1007, 1024 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 13-chart](../../../design/explorer-review/reference/light/13-chart.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Chart | 272 | 61 | 60 | 18 |
| Beautiful Charts &amp; Graphs. | 272 | 100 | 191 | 15 |
| Visitors | 289 | 215 | 56 | 13 |
| Traffic Sources | 423 | 631 | 115 | 13 |
| Browser Share | 862 | 632 | 108 | 12 |
| June 2025 | 447 | 658 | 67 | 10 |
| June 2025 | 882 | 658 | 67 | 10 |
| Share of sessions by browser family | 801 | 974 | 230 | 14 |
| Plan Mix | 450 | 1047 | 62 | 13 |
| Revenue by Region | 844 | 1048 | 142 | 15 |
| June 2025 | 447 | 1074 | 67 | 10 |
| Q2 2025 | 888 | 1074 | 55 | 11 |
| N. America | 1011 | 1189 | 52 | 8 |
| Europe | 787 | 1312 | 33 | 9 |

[Light · 13-chart-page2](../../../design/explorer-review/reference/light/13-chart-page2.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Chart | 272 | 61 | 60 | 18 |
| Beautiful Charts &amp; Graphs. | 272 | 100 | 191 | 15 |
| N. America | 1011 | 255 | 52 | 8 |
| Europe | 787 | 378 | 33 | 9 |
| Recognized revenue, in US dollars | 807 | 456 | 218 | 14 |
| Product Score | 427 | 546 | 107 | 12 |
| Alpha vs Beta | 864 | 546 | 102 | 15 |
| Alpha, Q2 review | 426 | 571 | 108 | 13 |
| Q2 review | 884 | 571 | 63 | 12 |
| Six review dimensions, scored out of 100 | 350 | 888 | 261 | 13 |
| Alpha wins on usability, Beta on reliability | 783 | 888 | 265 | 14 |
| Beta Profile | 872 | 961 | 87 | 13 |
| Review Grades | 425 | 962 | 112 | 12 |
| Alpha, Q2 review | 426 | 987 | 109 | 13 |
| Q2 review | 884 | 987 | 63 | 12 |
| Two dimensions graded A | 394 | 1281 | 173 | 14 |
| Strongest on reliability and support | 797 | 1281 | 237 | 14 |
| A from 85, B from 70, C below | 384 | 1304 | 193 | 13 |
| Outline only, five grid rings | 830 | 1304 | 171 | 14 |

[Light · 13-chart-page3](../../../design/explorer-review/reference/light/13-chart-page3.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Chart | 272 | 61 | 60 | 19 |
| Beautiful Charts &amp; Graphs. | 272 | 100 | 191 | 15 |
| Six review dimensions, scored out of 100 | 350 | 456 | 261 | 14 |
| Alpha wins on usability, Beta on reliability | 783 | 456 | 265 | 14 |
| Beta Profile | 872 | 529 | 87 | 13 |
| Alpha, Q2 review | 426 | 555 | 109 | 13 |
| Q2 review | 884 | 555 | 63 | 12 |
| Two dimensions graded A | 394 | 849 | 173 | 14 |
| Strongest on reliability and support | 797 | 849 | 237 | 14 |
| A from 85, B from 70, C below | 384 | 872 | 193 | 13 |
| Outline only, five grid rings | 830 | 872 | 171 | 14 |
| Revenue by Region | 724 | 961 | 142 | 16 |
| Monthly Revenue | 289 | 962 | 129 | 15 |
| Q2 2025 | 724 | 988 | 55 | 11 |
| Europe | 815 | 1245 | 32 | 9 |
| One shade per region | 724 | 1304 | 137 | 14 |

[Light · 13-chart-page4](../../../design/explorer-review/reference/light/13-chart-page4.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Chart | 272 | 61 | 60 | 18 |
| Beautiful Charts &amp; Graphs. | 272 | 100 | 191 | 15 |
| Two dimensions graded A | 394 | 433 | 173 | 14 |
| Strongest on reliability and support | 797 | 433 | 237 | 14 |
| A from 85, B from 70, C below | 384 | 456 | 193 | 13 |
| Outline only, five grid rings | 830 | 456 | 171 | 14 |
| Revenue by Region | 724 | 545 | 142 | 16 |
| Monthly Revenue | 289 | 546 | 129 | 15 |
| Q2 2025 | 724 | 572 | 55 | 11 |
| N. America | 720 | 828 | 51 | 8 |
| Europe | 815 | 829 | 32 | 9 |
| One shade per region | 724 | 889 | 137 | 13 |
| Signups | 724 | 961 | 60 | 16 |
| First week of April | 289 | 987 | 114 | 13 |
| Jan | 731 | 1245 | 16 | 7 |
| Stacked by device, a custom Plot | 289 | 1304 | 213 | 13 |

[Light · 13-chart-page5](../../../design/explorer-review/reference/light/13-chart-page5.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Chart | 272 | 61 | 60 | 18 |
| Beautiful Charts &amp; Graphs. | 272 | 100 | 187 | 15 |
| Europe | 815 | 413 | 32 | 9 |
| One shade per region | 724 | 473 | 137 | 13 |
| Signups | 724 | 546 | 60 | 15 |
| First week of April | 289 | 571 | 114 | 13 |
| Stacked by device, a custom Plot | 289 | 888 | 213 | 13 |
| Orders | 289 | 962 | 51 | 12 |
| Refunds | 724 | 962 | 62 | 12 |
| Jan | 296 | 1245 | 16 | 7 |
| Bottom aligned: bars grow up from the axis | 289 | 1304 | 276 | 14 |
| Top aligned: bars hang from the axis | 724 | 1304 | 232 | 14 |

[Light · 13-chart-page6](../../../design/explorer-review/reference/light/13-chart-page6.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Chart | 272 | 61 | 60 | 18 |
| Beautiful Charts &amp; Graphs. | 272 | 100 | 187 | 15 |
| Jan | 731 | 413 | 16 | 7 |
| Apr | 827 | 413 | 17 | 8 |
| Stacked by device, a custom Plot | 289 | 472 | 213 | 14 |
| Orders | 289 | 546 | 51 | 12 |
| Refunds | 724 | 546 | 62 | 12 |
| Jan | 296 | 829 | 16 | 7 |
| Bottom aligned: bars grow up from the axis | 289 | 888 | 276 | 14 |
| Top aligned: bars hang from the axis | 724 | 888 | 232 | 14 |
| Top Products | 288 | 962 | 100 | 15 |
| Page Views | 724 | 962 | 86 | 15 |
| Units sold, Q2 2025 | 289 | 987 | 127 | 12 |
| June 2025 | 724 | 988 | 67 | 10 |
| Left aligned: labels beside horizontal bars | 289 | 1304 | 267 | 14 |
| Right aligned: bars grow leftward | 724 | 1304 | 211 | 14 |

[Light · 13-chart-page7](../../../design/explorer-review/reference/light/13-chart-page7.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Chart | 272 | 61 | 60 | 18 |
| Beautiful Charts &amp; Graphs. | 272 | 100 | 191 | 15 |
| Dec | 1084 | 196 | 17 | 7 |
| Jan | 296 | 413 | 16 | 7 |
| Bottom aligned: bars grow up from the axis | 289 | 472 | 276 | 14 |
| Top aligned: bars hang from the axis | 724 | 472 | 232 | 14 |
| Page Views | 724 | 545 | 86 | 16 |
| Top Products | 288 | 546 | 100 | 15 |
| Units sold, Q2 2025 | 289 | 572 | 127 | 12 |
| June 2025 | 724 | 572 | 67 | 10 |
| Left aligned: labels beside horizontal bars | 289 | 888 | 267 | 14 |
| Right aligned: bars grow leftward | 724 | 888 | 211 | 14 |
| Net Cash Flow | 289 | 962 | 107 | 12 |
| Downloads | 724 | 962 | 83 | 12 |
| Revenue less expenses; the axis sits at zero | 289 | 1304 | 280 | 13 |
| Shaded across the width, not along the length | 724 | 1304 | 295 | 14 |

[Light · 13-chart-page8](../../../design/explorer-review/reference/light/13-chart-page8.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Chart | 272 | 61 | 60 | 18 |
| Beautiful Charts &amp; Graphs. | 272 | 100 | 191 | 15 |
| Left aligned: labels beside horizontal bars | 289 | 472 | 267 | 14 |
| Right aligned: bars grow leftward | 724 | 472 | 211 | 14 |
| Net Cash Flow | 289 | 546 | 107 | 12 |
| Downloads | 724 | 546 | 83 | 12 |
| Revenue less expenses; the axis sits at zero | 289 | 888 | 280 | 13 |
| Shaded across the width, not along the length | 724 | 888 | 295 | 14 |
| Page Views | 724 | 961 | 86 | 16 |
| Refunds | 289 | 962 | 62 | 12 |
| June 2025 | 724 | 988 | 67 | 10 |
| Horizontal bars shade top to bottom | 724 | 1296 | 232 | 28 |
| The shading stays with the bar as it hangs | 289 | 1304 | 269 | 14 |

[Light · 13-chart-page9](../../../design/explorer-review/reference/light/13-chart-page9.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Chart | 272 | 61 | 60 | 18 |
| Beautiful Charts &amp; Graphs. | 272 | 100 | 187 | 15 |
| Revenue less expenses; the axis sits at zero | 289 | 472 | 280 | 13 |
| Shaded across the width, not along the length | 724 | 472 | 295 | 14 |
| Refunds | 289 | 546 | 62 | 12 |
| Page Views | 724 | 546 | 86 | 15 |
| June 2025 | 724 | 572 | 67 | 10 |
| Horizontal bars shade top to bottom | 724 | 880 | 232 | 28 |
| The shading stays with the bar as it hangs | 289 | 888 | 269 | 14 |
| Top Products | 288 | 962 | 100 | 15 |
| Sessions | 724 | 962 | 67 | 12 |
| Units sold, Q2 2025 | 289 | 987 | 127 | 12 |
| Jan | 731 | 1245 | 16 | 7 |
| Mar | 795 | 1245 | 17 | 7 |
| The same shading on right-aligned bars | 289 | 1304 | 255 | 14 |
| Fully rounded bars keep their shading | 724 | 1304 | 241 | 14 |

[Light · 13-chart-page10](../../../design/explorer-review/reference/light/13-chart-page10.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Chart | 272 | 61 | 60 | 18 |
| Beautiful Charts &amp; Graphs. | 272 | 100 | 187 | 15 |
| Horizontal bars shade top to bottom | 724 | 464 | 232 | 28 |
| The shading stays with the bar as it hangs | 289 | 472 | 269 | 14 |
| Top Products | 288 | 546 | 100 | 15 |
| Sessions | 724 | 546 | 67 | 12 |
| Units sold, Q2 2025 | 289 | 571 | 127 | 12 |
| Jan | 731 | 829 | 16 | 7 |
| Mar | 795 | 829 | 17 | 7 |
| The same shading on right-aligned bars | 289 | 888 | 255 | 14 |
| Fully rounded bars keep their shading | 724 | 888 | 241 | 14 |
| Orders | 289 | 962 | 51 | 12 |
| One diagonal gradient across all bars | 289 | 1304 | 238 | 14 |

[Light · 13-chart-page11](../../../design/explorer-review/reference/light/13-chart-page11.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Chart | 272 | 61 | 60 | 18 |
| Beautiful Charts &amp; Graphs. | 272 | 100 | 191 | 15 |
| Jan | 731 | 397 | 16 | 7 |
| Apr | 827 | 397 | 17 | 8 |
| The same shading on right-aligned bars | 289 | 456 | 255 | 14 |
| Fully rounded bars keep their shading | 724 | 456 | 241 | 14 |
| Orders | 289 | 530 | 51 | 12 |
| Mar | 445 | 813 | 17 | 7 |
| One diagonal gradient across all bars | 289 | 872 | 238 | 14 |
| Monthly Recurring Revenue | 289 | 961 | 207 | 16 |
| Conversion Rate | 724 | 961 | 122 | 13 |
| Visitors who signed up; straight segments | 723 | 1304 | 270 | 14 |

[Light · 13-chart-page12](../../../design/explorer-review/reference/light/13-chart-page12.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Chart | 272 | 61 | 60 | 18 |
| Beautiful Charts &amp; Graphs. | 272 | 100 | 191 | 15 |
| One diagonal gradient across all bars | 289 | 456 | 238 | 14 |
| Monthly Recurring Revenue | 289 | 545 | 207 | 16 |
| Conversion Rate | 724 | 545 | 122 | 13 |
| Dec | 949 | 772 | 21 | 9 |
| Visitors who signed up; straight segments | 723 | 888 | 270 | 14 |
| Active Subscriptions | 288 | 961 | 156 | 16 |
| Deploys | 724 | 962 | 60 | 15 |
| Per month, 2025 | 724 | 988 | 106 | 12 |
| Counts change on renewal day; step after | 289 | 1304 | 267 | 14 |

[Light · 13-chart-page13](../../../design/explorer-review/reference/light/13-chart-page13.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Chart | 272 | 61 | 60 | 19 |
| Beautiful Charts &amp; Graphs. | 272 | 99 | 191 | 16 |
| Dec | 655 | 401 | 18 | 7 |
| Visitors who signed up; straight segments | 723 | 456 | 270 | 14 |
| Active Subscriptions | 288 | 529 | 156 | 16 |
| Deploys | 724 | 530 | 60 | 15 |
| Per month, 2025 | 724 | 555 | 107 | 14 |
| Counts change on renewal day; step after | 289 | 872 | 268 | 14 |
| Active Users | 288 | 961 | 95 | 14 |
| Sessions | 724 | 961 | 67 | 14 |
| Monthly active users; a flat fill | 289 | 1304 | 191 | 14 |
| Straight segments between months | 724 | 1304 | 228 | 14 |

[Light · 13-chart-page14](../../../design/explorer-review/reference/light/13-chart-page14.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Chart | 272 | 61 | 60 | 19 |
| Beautiful Charts &amp; Graphs. | 272 | 99 | 191 | 16 |
| Counts change on renewal day; step after | 289 | 456 | 268 | 14 |
| Active Users | 288 | 545 | 95 | 14 |
| Sessions | 724 | 545 | 67 | 14 |
| Dec | 949 | 772 | 22 | 9 |
| Monthly active users; a flat fill | 289 | 888 | 191 | 14 |
| Straight segments between months | 724 | 888 | 228 | 14 |
| Intraday Price | 724 | 961 | 104 | 16 |
| Revenue vs Last Year | 289 | 962 | 159 | 13 |
| Today, in progress | 723 | 987 | 117 | 14 |
| Gradient fills fade to the baseline | 289 | 1304 | 212 | 11 |

[Light · 13-chart-page15](../../../design/explorer-review/reference/light/13-chart-page15.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Chart | 272 | 61 | 60 | 19 |
| Beautiful Charts &amp; Graphs. | 272 | 99 | 191 | 16 |
| Monthly active users; a flat fill | 289 | 456 | 191 | 14 |
| Straight segments between months | 724 | 456 | 228 | 14 |
| Intraday Price | 724 | 529 | 104 | 16 |
| Revenue vs Last Year | 289 | 530 | 159 | 13 |
| Today, in progress | 723 | 555 | 117 | 14 |
| Gradient fills fade to the baseline | 289 | 872 | 212 | 11 |

[Light · 13-chart-page16](../../../design/explorer-review/reference/light/13-chart-page16.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Chart | 272 | 61 | 60 | 18 |
| Beautiful Charts &amp; Graphs. | 272 | 100 | 191 | 15 |
| Gradient fills fade to the baseline | 289 | 456 | 211 | 11 |

[Light · 13-chart-page17](../../../design/explorer-review/reference/light/13-chart-page17.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Chart | 272 | 61 | 60 | 18 |
| Beautiful Charts &amp; Graphs. | 272 | 100 | 187 | 15 |
| TSLA Income Statement | 288 | 978 | 183 | 12 |
| TSLA Income Statement | 723 | 978 | 183 | 12 |
| How revenue flows into profit and expenses | 289 | 1320 | 280 | 13 |
| How revenue flows into profit and expenses | 724 | 1320 | 280 | 13 |

[Dark · 13-chart](../../../design/explorer-review/reference/dark/13-chart.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Chart | 272 | 61 | 60 | 18 |
| Beautiful Charts &amp; Graphs. | 272 | 100 | 191 | 15 |
| Visitors | 288 | 215 | 57 | 13 |
| Traffic Sources | 423 | 631 | 115 | 13 |
| June 2025 | 447 | 658 | 67 | 10 |
| June 2025 | 882 | 658 | 67 | 10 |
| Share of sessions by browser family | 801 | 967 | 230 | 28 |
| Plan Mix | 450 | 1047 | 62 | 13 |
| Revenue by Region | 844 | 1047 | 142 | 16 |
| June 2025 | 447 | 1074 | 67 | 10 |
| Q2 2025 | 888 | 1074 | 55 | 11 |
| LatAm | 791 | 1144 | 29 | 7 |
| Europe | 787 | 1312 | 33 | 8 |

</details>

### Read the two visitor series

The Visitors card covers April – June 2025. Desktop and Mobile are its two series. Keep these separate from the Traffic Source categories.

[See the scenarios for Visitor plots identify both series](#scenario-reference-1).

### Open Chart from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/13-chart.jpg)

The desktop sidebar places **Chart** at position 13, counting Introduction as the first page.
Searching for `chart` leaves only **Chart**. Keep the heading and status name equal to the selected row.

### Follow the first chart drawing

For charts with the standard entrance, the data draws over one second on first display.
The drawing advances quickly at the start and slows near the final shape. Keep axes and card bounds stable. Some labels fade in as the marks appear.

Kit sources under `crates` — `component/src/theme/mod.rs`, `base/src/plot/appear.rs`.

### Live Kit observation on Mac

Replay is the page action. The drawn chart elements need the image and pointer observations for label placement.

### Symbols in the example

The drawings below use a common preview size. The Kit image gives the final proportions.

| Symbol | Placement and state |
| --- | --- |
| <img src="../../../design/kit-icons/rotate-cw.svg" width="24" height="24" alt="rotate-cw"> | Replay uses the clockwise arrow. |
| <img src="../../../design/kit-icons/trending-up.svg" width="24" height="24" alt="trending-up"> | Show an upward trend in the success color for zero and positive changes. |
| <img src="../../../design/kit-icons/trending-down.svg" width="24" height="24" alt="trending-down"> | Show a downward trend in the danger color for negative changes. |


### Read all 38 Chart cards in order

Use the [original values](../checks/04-acceptance/values.md) and the [captions and periods](../checks/04-acceptance/visuals.md).
Each card number gives reading order. The gallery does not print these numbers.
Each image link shows the card in its Kit group. Each data link opens the corresponding table.
ACME is the sample stock name. TSLA identifies Tesla shares. Both titles reproduce the Kit labels.
The five numbered blues run from light to dark in the default light theme.
For category colors, use blue 3 at 100%, 86%, 72%, 58% and 44% opacity in legend order.
Area gradients start at 45% opacity and end at zero. Bar shading runs across the short dimension from 100% to 70%.

Read one group at a time. Each group starts a new row.
Visitors and the circular charts have a normal 16-pixel gap. Each later group starts after a horizontal rule.
Each card stands 400 pixels tall. Use 16 pixels at each outer edge and between cards.
Measure the list width without the sidebar. Two columns start at 608 pixels, three at 904 and four at 1200.
Divide the remaining width equally among the cards present in that row.
At two columns, Visitors and the second Orders card each fill a row alone.

| Order | Card and Kit image | Values | Distinguishing details |
| ---: | --- | --- | --- |
| 1 | [Visitors](../../../design/explorer-review/reference/light/13-chart.jpg) | [daily devices](../checks/04-acceptance/values.md#daily-devices) | Draw Desktop in blue 2 and Mobile in blue 4 from the same baseline. Label every eighth day. Fade both fills to the baseline. |
| 2 | [Traffic Sources](../../../design/explorer-review/reference/light/13-chart.jpg) | [traffic sources](../checks/04-acceptance/values.md#traffic-sources) | Draw a solid pie of radius 90. Begin at noon. Follow the five legend categories clockwise. |
| 3 | [Browser Share](../../../design/explorer-review/reference/light/13-chart.jpg) | [browsers](../checks/04-acceptance/values.md#browsers) | Draw a ring with radii 58 and 90. Center 63% over Chrome. Keep the central text separate from the legend. |
| 4 | [Plan Mix](../../../design/explorer-review/reference/light/13-chart-page2.jpg) | [plans](../checks/04-acceptance/values.md#plans) | Draw a ring with radii 56 and 90. Separate adjacent sectors by 0.04 radians. Leave the center empty. |
| 5 | [Revenue by Region](../../../design/explorer-review/reference/light/13-chart-page2.jpg) | [regions](../checks/04-acceptance/values.md#regions) | Draw a ring with radii 48 and 76. Connect five outer names with bent lines. Use the region name on hover. |
| 6 | [Product Score](../../../design/explorer-review/reference/light/13-chart-page2.jpg) | [product scores](../checks/04-acceptance/values.md#product-scores) | Draw Alpha in blue 2 at 30% fill opacity. Show each score out of 100. |
| 7 | [Alpha vs Beta](../../../design/explorer-review/reference/light/13-chart-page2.jpg) | [product scores](../checks/04-acceptance/values.md#product-scores) | Overlay Alpha and Beta in blues 2 and 4. Both use 25% fill opacity. Show both legend entries. |
| 8 | [Review Grades](../../../design/explorer-review/reference/light/13-chart-page2.jpg) | [product scores](../checks/04-acceptance/values.md#product-scores) | Use a 64-pixel radius. Place dots on the Alpha outline. Put a grade badge under each dimension name. |
| 9 | [Beta Profile](../../../design/explorer-review/reference/light/13-chart-page2.jpg) | [product scores](../checks/04-acceptance/values.md#product-scores) | Use five grid rings. Leave the blue 4 Beta outline empty inside. |
| 10 | [Monthly Revenue](../../../design/explorer-review/reference/light/13-chart-page3.jpg) | [monthly metrics](../checks/04-acceptance/values.md#monthly-metrics) | Use solid guides, a money scale and blue 2 bars. Round only the top corners by 6 pixels. Target six month labels and three value ticks. |
| 11 | [Revenue by Region](../../../design/explorer-review/reference/light/13-chart-page3.jpg) | [regions](../checks/04-acceptance/values.md#regions) | Use five vertical bars with 6-pixel top corners. Repeat the ring colors in its legend. Put dollar amounts above bars. |
| 12 | [Visitors by Device](../../../design/explorer-review/reference/light/13-chart-page4.jpg) | [daily devices](../checks/04-acceptance/values.md#daily-devices) | Stack Desktop, Mobile, Tablet and Watch in blues 4 to 1. Use April 1 through 8 only. Limit bar width to 30 pixels. |
| 13 | [Signups](../../../design/explorer-review/reference/light/13-chart-page4.jpg) | [monthly metrics](../checks/04-acceptance/values.md#monthly-metrics) | Use blue 2 with 8-pixel corners at both ends. Label all twelve values. |
| 14 | [Orders](../../../design/explorer-review/reference/light/13-chart-page5.jpg) | [monthly metrics](../checks/04-acceptance/values.md#monthly-metrics) | Grow solid blue 2 bars upward. Keep all twelve month labels in calendar order. |
| 15 | [Refunds](../../../design/explorer-review/reference/light/13-chart-page5.jpg) | [monthly metrics](../checks/04-acceptance/values.md#monthly-metrics) | Hang solid blue 3 bars from the top. Put values at the lower ends. |
| 16 | [Top Products](../../../design/explorer-review/reference/light/13-chart-page6.jpg) | [products](../checks/04-acceptance/values.md#products) | Extend solid blue 2 bars right from the left edge. Show units beside bars. |
| 17 | [Page Views](../../../design/explorer-review/reference/light/13-chart-page6.jpg) | [pages](../checks/04-acceptance/values.md#pages) | Extend solid blue 4 bars left from the right edge. Keep the page paths in source order. |
| 18 | [Net Cash Flow](../../../design/explorer-review/reference/light/13-chart-page7.jpg) | [monthly metrics](../checks/04-acceptance/values.md#monthly-metrics) | Subtract expenses from revenue. Split at zero. Match the sign color on bars, labels and hover amounts. |
| 19 | [Downloads](../../../design/explorer-review/reference/light/13-chart-page7.jpg) | [monthly metrics](../checks/04-acceptance/values.md#monthly-metrics) | Grow upward. Shade blue 2 across each bar. Target four month ticks. Retain twelve values. |
| 20 | [Refunds](../../../design/explorer-review/reference/light/13-chart-page8.jpg) | [monthly metrics](../checks/04-acceptance/values.md#monthly-metrics) | Hang shaded blue 4 bars from the top. Repeat card 15 values. |
| 21 | [Page Views](../../../design/explorer-review/reference/light/13-chart-page8.jpg) | [pages](../checks/04-acceptance/values.md#pages) | Grow right in blue 2 with vertical shading. Reverse the direction from card 17. |
| 22 | [Top Products](../../../design/explorer-review/reference/light/13-chart-page9.jpg) | [products](../checks/04-acceptance/values.md#products) | Grow left in blue 4 with vertical shading. Reverse the direction from card 16. |
| 23 | [Sessions](../../../design/explorer-review/reference/light/13-chart-page9.jpg) | [monthly metrics](../checks/04-acceptance/values.md#monthly-metrics) | Shade each blue 3 bar separately. Round all corners by 6 pixels. |
| 24 | [Orders](../../../design/explorer-review/reference/light/13-chart-page10.jpg) | [monthly metrics](../checks/04-acceptance/values.md#monthly-metrics) | Apply one 45-degree blend from blue 1 to blue 5 across the plot. Preserve card 14 values. |
| 25 | [Monthly Recurring Revenue](../../../design/explorer-review/reference/light/13-chart-page11.jpg) | [monthly metrics](../checks/04-acceptance/values.md#monthly-metrics) | Draw a smooth blue 2 line. Format the vertical scale and hover amounts as money. Target four month ticks. |
| 26 | [Conversion Rate](../../../design/explorer-review/reference/light/13-chart-page11.jpg) | [monthly metrics](../checks/04-acceptance/values.md#monthly-metrics) | Connect monthly percentages with straight blue 4 segments. Show Conversion % in the hover box. |
| 27 | [Active Subscriptions](../../../design/explorer-review/reference/light/13-chart-page12.jpg) | [monthly metrics](../checks/04-acceptance/values.md#monthly-metrics) | Keep the blue 2 line level until the next month. Then change height in one step. |
| 28 | [Deploys](../../../design/explorer-review/reference/light/13-chart-page12.jpg) | [monthly metrics](../checks/04-acceptance/values.md#monthly-metrics) | Mark all twelve points on a smooth blue 5 line. Leave the area underneath clear. |
| 29 | [Active Users](../../../design/explorer-review/reference/light/13-chart-page13.jpg) | [monthly metrics](../checks/04-acceptance/values.md#monthly-metrics) | Use a smooth blue 2 curve. Fill below it at uniform 30% opacity. |
| 30 | [Sessions](../../../design/explorer-review/reference/light/13-chart-page13.jpg) | [monthly metrics](../checks/04-acceptance/values.md#monthly-metrics) | Join points with straight blue 4 segments over 30% fill. Reuse card 23 counts. |
| 31 | [Revenue vs Last Year](../../../design/explorer-review/reference/light/13-chart-page14.jpg) | [monthly metrics](../checks/04-acceptance/values.md#monthly-metrics) | Layer 2025 in blue 2 over 2024 in blue 1. Fade each fill. Show both amounts and their percentage change. |
| 32 | [Intraday Price](../../../design/explorer-review/reference/light/13-chart-page14.jpg) | [intraday prices](../checks/04-acceptance/values.md#intraday-prices) | Connect 312 minutes with straight segments. Reserve 391 slots. Extend the lower bound by one quarter of the observed range. |
| 33 | [ACME Daily](../../../design/explorer-review/reference/light/13-chart-page15.jpg) | [stock prices](../checks/04-acceptance/values.md#stock-prices) | Daily. Use 80% of the slot width. Label every fifth session. |
| 34 | [ACME Daily](../../../design/explorer-review/reference/light/13-chart-page15.jpg) | [stock prices](../checks/04-acceptance/values.md#stock-prices) | Narrow bodies. Use 50% of the slot width. Label every fifth session. |
| 35 | [ACME Daily](../../../design/explorer-review/reference/light/13-chart-page16.jpg) | [stock prices](../checks/04-acceptance/values.md#stock-prices) | Wide bodies. Use 100% of the slot width. Label every fifth session. |
| 36 | [ACME Daily](../../../design/explorer-review/reference/light/13-chart-page16.jpg) | [stock prices](../checks/04-acceptance/values.md#stock-prices) | Every tenth label. Restore 80% width. Keep all 40 bodies and wicks. |
| 37 | [TSLA Income Statement](../../../design/explorer-review/reference/light/13-chart-page17.jpg) | [tsla income statement](../checks/04-acceptance/values.md#tsla-income-statement) | Fiscal year 2025. Put signed growth between amount and name when available. Use green upward and red downward triangles. |
| 38 | [TSLA Income Statement](../../../design/explorer-review/reference/light/13-chart-page17.jpg) | [tsla income statement](../checks/04-acceptance/values.md#tsla-income-statement) | Fiscal year 2024. Keep the amount and name only. Use this year's values for every band. |

### Read values with the pointer

In a 953 × 1038 light window, Replay occupies x 857–936 and y 152–175.
Visitors spans x 271–936 and y 192–591. The next pair starts at y 608.
The two circles have centers near (434, 839) and (775, 839).
Traffic Sources wraps Referral and Email onto a second legend line. Browser Share wraps only Other.
The first ring starts empty during the entrance. Wait for the final sector before comparing angles.

[See the scenarios for Chart inspection reports the active point without changing the data](#scenario-reference-2).

Kit draws each Visitors series from the baseline. Only its footer combines both counts.
See `crates/component/src/chart/area_chart.rs` lines 469–486 and 556–560. The first device band shows the total for all four colors.


### Read each pointer target

Use the card numbers in the [ordered chart list](#read-all-38-chart-cards-in-order).
The [gallery examples](#scenarios) give one pointer target and expected result per card.
These expectations follow Kit source. Check each target with a pointer where the platform supports one.
Move into the label gutter to dismiss a bar guide. Leave the ring for its center to dismiss a sector value.
A radar selects the nearest spoke. Review Grades has a badge on the plot and no title in its tooltip.
An income statement selects node rectangles. Moving onto a ribbon clears the node tooltip.
For Intraday Price, the blank future area has no new point. The guide stops at the last available minute.
See `crates/base/src/plot/scale/point.rs` lines 76–88 and `crates/component/src/chart/area_chart.rs` lines 536–567.

### Follow every chart row as the panel changes width

Use the [card numbers and local images](#read-all-38-chart-cards-in-order). A slash starts another row.
These layouts follow the section order and width rules in Kit `chart_story.rs`.
The saved light images show the two-column layout. The wider layouts follow the source.

| Group | Two columns | Three columns | Four columns |
| --- | --- | --- | --- |
| Visitors | 1 | 1 | 1 |
| Circular | 2–3 / 4–5 | 2–4 / 5 | 2–5 |
| Radar | 6–7 / 8–9 | 6–8 / 9 | 6–9 |
| Bar | 10–11 / 12–13 / 14–15 / 16–17 / 18–19 / 20–21 / 22–23 / 24 | 10–12 / 13–15 / 16–18 / 19–21 / 22–24 | 10–13 / 14–17 / 18–21 / 22–24 |
| Line | 25–26 / 27–28 | 25–27 / 28 | 25–28 |
| Area | 29–30 / 31–32 | 29–31 / 32 | 29–32 |
| Candlestick | 33–34 / 35–36 | 33–35 / 36 | 33–36 |
| Income statements | 37–38 | 37–38 | 37–38 |

Count only rows with charts. Six separate rules appear before groups three through eight.
At one column, all 38 cards occupy separate rows. The number of columns can exceed four on wider screens.

[See the scenarios for Chart order and identity survive the two-column layout](#scenario-reference-3).


### Distinguish chart titles from series names

Kit `chart_story.rs` calls the Monthly Recurring Revenue series MRR.
The note reads “$53K MRR in December, up from $39K in January”.
Use the original monthly values of 39,206 in January and 53,464 in December from the [monthly table](../checks/04-acceptance/values.md#monthly-metrics).
The Active Users area series reads “Active users” with a lowercase u. Its January value is 8,921.


### Read the two-year comparison

The Revenue vs Last Year tooltip uses a semibold month above three rows.
Kit `chart_story.rs` puts 2025 first even though the lighter 2024 area draws first.
Leave four pixels vertically between rows and 16 pixels between each muted label and its value.

[See the scenarios for Revenue comparison uses values before rounding](#scenario-reference-4).

Use 61,500 and 41,000 to calculate the percentage. Rounding the amounts first changes the result.


### Compare the live chart tooltips at a narrow width

The light Mac window measures 953 × 1038 pixels. Plot coordinates change with scrolling.
Use the named card and datum to identify each target. Each linked feature gives the content and placement.

| Card | Pointer target | Result |
| --- | --- | --- |
| 12 | [First device stack](../../109-plot/features/03-story.md#read-the-first-device-guide) | Four colors and total 428 |
| 18 | [June cash flow](../../111-bar-chart/features/03-story.md#compare-the-bar-label-with-the-pointer-value) | Red Net -$900 |
| 19 and 23 | [February](../../111-bar-chart/features/03-story.md#compare-the-bar-label-with-the-pointer-value) | Downloads 1819 or Sessions 37784 |
| 25 | [December recurring revenue](../../112-line-chart/features/03-story.md#read-the-end-of-the-revenue-curve) | MRR $53K |
| 31 and 32 | [December comparison and morning price](../../110-area-chart/features/03-story.md#compare-the-two-bottom-area-plots) | Change +50.0% and Price 147.65 |
| 33 and 36 | [Falling and rising candles](../../115-candlestick-chart/features/03-story.md#inspect-a-day-between-axis-labels) | Four red or four green markers |
| 37 and 38 | [Automotive](../../116-sankey-chart/features/03-story.md#read-the-same-node-in-both-years) | One line in 2025 and two in 2024 |

At the bottom scroll limit the final pair spans y 593–992. Replay stays at the top right.
During replay the candle series draws again from the left. The statements remain below it.
After the entrance all forty sessions return. The card positions and toolbar stay fixed.


### Inspect the circular and radar groups

Follow [cards 2–5 through Replay](../../113-pie-chart/features/03-story.md#separate-the-opening-sweep-from-slice-spacing).
Compare [cards 6–9 by spoke, grade and pointer position](../../114-radar-chart/features/03-story.md#read-each-spoke-and-grade).
The opening frame shows a temporary gap. Use the settled charts for slice spacing.


### Match each card footer and legend

Use the [numbered images](#read-all-38-chart-cards-in-order) and [original values](../checks/04-acceptance/values.md).
These are the printed results of Kit `chart_story.rs` at the default text size.
Keep a one-pixel border and 16 pixels of inner space. Leave 16 pixels above and below the plot.
Place the semibold summary over the muted note. Align both with the title.
Center cards 2–9. Put their legends eight pixels below the heading.
For other cards, keep the heading at the left and wrap the legend at the right.
Leave 12 pixels between legend entries. Keep each eight-pixel rounded square six pixels from its label.

For each trend below, print “Trending” followed by the direction, “by”, the percentage and the period.
Use “this month” unless the table specifies a different period.
Place a 16-pixel [rising](../../../design/kit-icons/trending-up.svg) or [falling](../../../design/kit-icons/trending-down.svg) icon six pixels after the text.
Use the success color for rising and the danger color for falling. Plain summaries have no trend icon.
The artwork table shows the original drawing size.

| Card | Direction and amount or plain summary | Note |
| --- | --- | --- |
| 1 | down 19.4% this week | 37K visitors over the last three months |
| 10 | up 6.6% | $582K recognized this year |
| 11 | N. America ahead of Europe by $32K | One shade per region |
| 12 | 4.0K visitors in eight days | Stacked by device, a custom Plot |
| 13 | down 15.5% | 5.3K new accounts this year; fully rounded bars |
| 14 | down 11.3% | Bottom aligned: bars grow up from the axis |
| 15 | down 41.1% | Top aligned: bars hang from the axis |
| 16 | Pro plan outsells the next product by 830 | Left aligned: labels beside horizontal bars |
| 17 | /pricing is the most visited page | Right aligned: bars grow leftward |
| 18 | $88K net for the year | Revenue less expenses; the axis sits at zero |
| 19 | up 13.2% | Shaded across the width, not along the length |
| 20 | down 41.1% | The shading stays with the bar as it hangs |
| 21 | 52K views across the top five pages | Horizontal bars shade top to bottom |
| 22 | 9.7K units across the catalogue | The same shading on right-aligned bars |
| 23 | down 6.3% | Fully rounded bars keep their shading |
| 24 | down 11.3% | One diagonal gradient across all bars |
| 25 | up 3.7% | $53K MRR in December, up from $39K in January |
| 26 | down 3.2% | Visitors who signed up; straight segments |
| 27 | up 1.7% | Counts change on renewal day; step after |
| 28 | up 16.7% | 360 production deploys this year |
| 29 | up 1.3% | Monthly active users; a flat fill |
| 30 | down 6.3% | Straight segments between months |
| 31 | up 37.2% year over year | Gradient fills fade to the baseline |
| 32 | up 1.1% since the open | A pinned y axis, and room for the minutes still to come |
| 33–36 | up 2.5% over 40 sessions | Closed at $185.97; ranged $180.87 – $206.92 |

See the [four circular footers](../../113-pie-chart/features/03-story.md#separate-the-opening-sweep-from-slice-spacing), [four radar footers](../../114-radar-chart/features/03-story.md#read-each-spoke-and-grade) and [two statement footers](../../116-sankey-chart/features/03-story.md#distinguish-the-footer-from-total-revenue).

[See the scenarios for The device chart supports month filters and a wrapping legend](#scenario-reference-5).


### Follow Replay across chart families

Kit sets the default timing in `component/src/theme/mod.rs` and `component/src/theme/motion.rs`.
At 250 milliseconds the standard drawing has advanced 68.36%. At 500 milliseconds it has advanced 93.75%.
Each chart uses its own first visible frame. Reduced motion shows the finished result immediately.
The default pointer follows a spring without overshoot. Its timing and the hover fades use the 120-millisecond setting.

| Cards | What moves |
| --- | --- |
| 1 and 25–32 | Reveal the line and any fill from left to right. Preserve the empty future portion of Intraday Price. |
| 2–5 | Sweep clockwise. Start the outer label fade at 70% of drawing progress. |
| 6–9 | Expand the profile vertices from the center along the spokes. Keep the grid fixed. |
| 10–11 and 13–24 | Grow all bars together from zero. Fade in their value labels. |
| 12 | Show all four parts of each device stack immediately. This custom plot has no entrance transition. |
| 33–36 | Reveal bodies and wicks together from the left. Preserve all forty date slots. |
| 37–38 | Reveal nodes and ribbons from the left. Fade in the labels. |

[See the scenarios for Chart interactions preserve the meaning of bars and flows](#scenario-reference-6).

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: Chart in the component gallery

  Background:
    Given I use the English gallery in Local or signed Server mode

  Rule: The row has the expected number of columns with 16 pixels between adjacent cards

    Scenario Outline: Resize the chart panel to <width> pixels
      Given the chart gallery has a full row of cards
      When I resize the panel to <width> pixels
      Then the row has <columns> columns with 16 pixels between adjacent cards
      And each card measures 400 pixels high with a 16-pixel outer panel inset

      Examples:
        | width | columns |
        | 607 | 1 |
        | 608 | 2 |
        | 903 | 2 |
        | 904 | 3 |
        | 1199 | 3 |
        | 1200 | 4 |

  Rule: Visitors shows April through June 2025 with Desktop and Mobile in distinct colors

    Scenario: Open Chart
      Given I have the component gallery open
      When I open Chart
      Then Visitors shows April through June 2025 with Desktop and Mobile in distinct colors
      And April 1 shows 222 desktop visits and 111 mobile visits and April 2 shows 97 and 48
      And the footer shows “Trending down by 19.4% this week” followed by TrendingDown
      And both areas start at the same baseline and keep their individual heights

  Rule: Direct has 4,820 visitors, Organic Search 6,930 and Social 2,140

    Scenario: Read Traffic Sources
      Given the round charts are visible
      When I read Traffic Sources
      Then Direct has 4,820 visitors, Organic Search 6,930 and Social 2,140
      And Referral has 1,580 visitors and Email has 960
      And each legend color matches its slice

  Rule: The center shows 63% above Chrome

    Scenario: Read the ring
      Given Browser Share is visible
      When I read the ring
      Then the center shows 63% above Chrome
      And the headline reads “Chrome leads by 44 points”
      And the centered note below it reads “Share of sessions by browser family”
      And the legend follows the slice order Chrome, Safari, Edge, Firefox and Other
      And the slices represent 63.4%, 19.8%, 7.6%, 5.9% and 3.3% respectively

  Rule: Plan Mix shows four separated sectors with Free at 6,420 accounts

    Scenario: Compare Plan Mix and Revenue by Region
      Given the pie cards are visible
      When I compare Plan Mix and Revenue by Region
      Then Plan Mix shows four separated sectors with Free at 6,420 accounts
      And Starter has 1,830 accounts, Pro 940 and Enterprise 120
      And the regional ring shows “Recognized revenue, in US dollars” below “$225K of $334K comes from the two largest regions”
      And N. America has 128,400, Europe 96,200, APAC 71,500, LatAm 23,800 and Middle East 14,100

  Rule: The six dimensions follow this order with these scores and Alpha grade badges

    Scenario: Compare Product Score, Alpha vs Beta, Review Grades and Beta Profile
      Given the radar views are visible
      When I compare Product Score, Alpha vs Beta, Review Grades and Beta Profile
      Then the six dimensions follow this order with these scores and Alpha grade badges
        | Dimension | Alpha | Beta | Grade |
        | Performance | 88 | 72 | A |
        | Reliability | 81 | 90 | B |
        | Security | 76 | 84 | B |
        | Usability | 92 | 68 | A |
        | Docs | 70 | 79 | B |
        | Support | 64 | 86 | C |
      And Product Score reports an average of 78 out of 100
      And Alpha vs Beta shows two distinct filled outlines and reports Beta leads by 8 points overall
      And Review Grades places a badge below each dimension and a dot at each Alpha score
      And Beta Profile shows the Beta outline without fill over five grid rings

  Rule: The revenue bar represents 38,400 and February follows it on the same scale

    Scenario: Inspect January
      Given Monthly Revenue shows 2025
      When I inspect January
      Then the revenue bar represents 38,400 and February follows it on the same scale

  Rule: Revenue by Region has one colored bar per region and no grouped subseries

    Scenario: Compare the regional and stacked examples
      Given the bar cards are visible
      When I compare the regional and stacked examples
      Then Revenue by Region has one colored bar per region and no grouped subseries
      And its left-aligned note reads “One shade per region” below “N. America ahead of Europe by $32K”
      And regional colors follow their legend and Visitors by Device shows April 1 through April 8
      And each stack agrees with the device table and Signups has rounded ends

  Rule: Orders rise from below and refunds descend from above

    Scenario: Compare Orders, Refunds, Top Products and Page Views
      Given the four directional examples are visible
      When I compare Orders, Refunds, Top Products and Page Views
      Then orders rise from below and refunds descend from above
      And product bars extend from the left and page views from the right
      And the Pro plan has 3,240 sales and /pricing has 18,400 views

  Rule: The signed value is 9,000 above zero and months with net losses fall below zero

    Scenario: Inspect January 2025
      Given Net Cash Flow is visible
      When I inspect January 2025
      Then the signed value is 9,000 above zero and months with net losses fall below zero
      And January shows Jan 2025 and Net $9.0K while June shows Jun 2025 and Net -$900

  Rule: Downloads, Refunds, Page Views, Top Products, Sessions and Orders retain their data labels

    Scenario: Read the next six cards
      Given the gradient examples are visible
      When I read the next six cards
      Then Downloads, Refunds, Page Views, Top Products, Sessions and Orders retain their data labels
      And each gradient follows its own direction without changing the length of a bar

  Rule: Monthly Recurring Revenue starts at 39,206 and Conversion Rate starts at 2.33

    Scenario: Compare the four monthly series
      Given the line examples are visible
      When I compare the four monthly series
      Then Monthly Recurring Revenue starts at 39,206 and Conversion Rate starts at 2.33
      And Active Subscriptions changes in steps and Deploys marks the monthly points
      And both monthly lines span January to December across the full plot width
      And Active Subscriptions holds each level horizontally until the next month and then changes vertically
      And the 12 monthly levels form 23 vertices without permanent dots
      And Deploys connects 12 round dots with a smooth line and leaves the area below clear
      And each dot measures 8 points across and both lines measure 2 points thick
      And both plots show dashed horizontal grid lines

  Rule: The area fills end at their baselines and the two revenue series stay separate

    Scenario: Compare Active Users, Sessions and Revenue vs Last Year
      Given the area examples are visible
      When I compare Active Users, Sessions and Revenue vs Last Year
      Then the area fills end at their baselines and the two revenue series stay separate
      And January shows 38,400 against 31,900
      And its tooltip lists Jan, 2025 $38K, 2024 $32K and Change +20.4%

  Rule: The animated cards repeat their opening motion with the same data and scroll position

    Scenario: Choose Replay
      Given the visible charts have finished their opening animation
      And RotateCw precedes Replay on the fixed toolbar
      When I choose Replay
      Then the animated cards repeat their opening motion with the same data and scroll position
      And Visitors by Device keeps all four segments of each stack visible when in view

  Rule: The opening value is 181.36, the high is 185.18, the low is 180.87 and the closing value is 184.10

    Scenario: Inspect June 2
      Given the four ACME Daily examples are visible
      When I inspect June 2
      Then the opening value is 181.36, the high is 185.18, the low is 180.87 and the closing value is 184.10
      And the four presentations keep the same prices and dates
      And the widths and label intervals follow this order
        | Variant | Width as a share of each slot | Sessions between labels |
        | Daily | 80% | 5 |
        | Narrow bodies | 50% | 5 |
        | Wide bodies | 100% | 5 |
        | Every tenth label | 80% | 10 |

  Rule: Automotive contributes 82,056,000,000 dollars through one band to Total Revenue

    Scenario: Inspect Automotive
      Given the 2025 income statement is visible
      When I inspect Automotive
      Then Automotive contributes 82,056,000,000 dollars through one band to Total Revenue
      And TSLA Income Statement shows FY 2025 above the diagram
      And the headline reads “$82056.0M of revenue, down 6.3% year over year”
      And the 2025 diagram shows 11 signed changes between the amounts and account names
      And each change shows its direction with an arrow and its sign with the number
      And the two Other nodes show $0.86B and $0.49B
      And the band from Total Revenue to Cost Of Revenues changes from blue to orange

  Rule: Each year shows its own thirteen categories and matching flow amounts without reusing the other year

    Scenario: Compare the two years
      Given the 2024 statement is visible
      When I compare the two years
      Then each year shows its own thirteen categories and matching flow amounts without reusing the other year
      And FY 2024 shows “$87604.0M of revenue, down 3.5% year over year”
      And the 2024 diagram shows amounts and account names without percentage changes
      And the two Other nodes for 2024 show $1.27B and $0.10B
      And each diagram has 13 nodes and 12 ribbons with 40 points between adjacent nodes in a column
      And each ribbon blends from the source color to the destination color at 30% opacity before hover
      And both diagrams keep their positions, labels and colors after Replay

  Rule: Complete cards move onto later rows without losing legends, dates or the final income statement

    Scenario: Narrow the page
      Given the cards occupy several columns
      When I narrow the page
      Then complete cards move onto later rows without losing legends, dates or the final income statement

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Chart | Beautiful Charts & Graphs. |
      And there is no score editor, Tuesday update, Reset or zoom control

  Rule: April 8 shows Desktop 409, Mobile 205, Tablet 123 and Watch 51

    Scenario: Read the last stack in Visitors by Device
      Given the April device chart is visible
      When I read the last stack in Visitors by Device
      Then April 8 shows Desktop 409, Mobile 205, Tablet 123 and Watch 51

  Rule: The rounded January bar represents 437 signups

    Scenario: Read January signups
      Given Signups is visible
      When I read January signups
      Then the rounded January bar represents 437 signups

  Rule: The trace starts at 09:30 with 148.39 and ends at 14:41 with 150.00

    Scenario: Compare the trace with the time scale
      Given Intraday Price is visible
      When I compare the trace with the time scale
      Then the trace starts at 09:30 with 148.39 and ends at 14:41 with 150.00
      And the remaining time range from 14:42 to 16:00 has no price trace
      And straight segments join 312 samples across the first 312 of 391 minute positions
      And the lower limit lies one quarter of the observed price range below the lowest price
      And I see time labels at 09:30, 11:40 and 13:50
      And the fill fades to the baseline and stops at the last sample
      And the resting trace shows no point markers and the horizontal grid lines use dashes

  Rule: Visitors spans its own row

    Scenario: Read two columns of charts
      Given the panel measures 608 pixels wide
      When I scroll through the chart groups
      Then Visitors spans its own row
      And the final diagonal Orders card fills the unpaired row
      And each card shows its own exact note immediately below its headline
      And separators precede the radar, bar, line, area, candlestick and income groups

  Rule: The tooltip shows Automotive and $82.06B without the growth rate

    Scenario: Hover over Automotive
      Given the 2025 income statement is visible
      When I hover over Automotive
      Then the tooltip shows Automotive and $82.06B without the growth rate
      And the node shows $82.06B, “▼ -6.33%” and Automotive on three lines in order
      And its connected band stands out and unrelated bands fade

  Rule: The tooltip shows Automotive and $87.60B without a growth figure

    Scenario: Hover over the 2024 Automotive node
      Given the 2024 income statement is visible
      When I hover over the 2024 Automotive node
      Then the tooltip shows Automotive and $87.60B without a growth figure
      And the node shows $87.60B above Automotive without a third line

  Rule: The tooltip contains exactly this text

    Scenario Outline: Read the pointer value on card <number> in <card>
      Given the gallery supports a pointer and card <number> shows <card> in gallery order
      When I point to the <target> inside its plot
      Then the tooltip contains exactly this text
        """
        <lines>
        """

      Examples:
        | number | card | target | lines |
        | 1 | Visitors | Apr 1 date column | Apr 1\nDesktop 222\nMobile 111 |
        | 2 | Traffic Sources | Direct sector | Visitors 4820 (29.3%) |
        | 3 | Browser Share | Chrome sector outside the hole | Share 63.4 (63.4%) |
        | 4 | Plan Mix | Free sector away from the gap | Accounts 6420 (69.0%) |
        | 5 | Revenue by Region | N. America sector | N. America 128400 (38.4%) |
        | 6 | Product Score | Reliability spoke | Reliability\nAlpha 81 / 100 |
        | 7 | Alpha vs Beta | Performance spoke | Performance\nAlpha 88\nBeta 72 |
        | 8 | Review Grades | Performance spoke | Alpha 88 |
        | 9 | Beta Profile | Performance spoke | Performance\nBeta 72 |
        | 10 | Monthly Revenue | Jan column | Jan\nRevenue 38400 |
        | 11 | Revenue by Region | N. America column | N. America\nRevenue 128400 |
        | 12 | Visitors by Device | Apr 1 band | Apr 1\ndesktop 222\nmobile 111\ntablet 67\nwatch 28\ntotal 428 |
        | 13 | Signups | Jan column | Jan\nSignups 437 |
        | 14 | Orders | Jan column from bottom | Jan\nOrders 1479 |
        | 15 | Refunds | Jan column from top | Jan\nRefunds 49 |
        | 16 | Top Products | Pro plan row from left | Pro plan\nUnits 3240 |
        | 17 | Page Views | /pricing row from right | /pricing\nViews 18400 |
        | 18 | Net Cash Flow | Jun column below zero | Jun 2025\nNet -$900 |
        | 19 | Downloads | Jan gradient column from bottom | Jan\nDownloads 2051 |
        | 20 | Refunds | Jan gradient column from top | Jan\nRefunds 49 |
        | 21 | Page Views | /pricing gradient row from left | /pricing\nViews 18400 |
        | 22 | Top Products | Pro plan gradient row from right | Pro plan\nUnits 3240 |
        | 23 | Sessions | Jan rounded gradient column | Jan\nSessions 29237 |
        | 24 | Orders | Jan diagonal gradient column | Jan\nOrders 1479 |
        | 25 | Monthly Recurring Revenue | Jan point | Jan\nMRR $39K |
        | 26 | Conversion Rate | Jan point | Jan\nConversion % 2.33 |
        | 27 | Active Subscriptions | Jan point | Jan\nSubscriptions 1208 |
        | 28 | Deploys | Jan point | Jan\nDeploys 19 |
        | 29 | Active Users | Jan point | Jan\nActive users 8921 |
        | 30 | Sessions | Jan point | Jan\nSessions 29237 |
        | 31 | Revenue vs Last Year | Jan point | Jan\n2025 $38K\n2024 $32K\nChange +20.4% |
        | 32 | Intraday Price | 09:30 point | 09:30\nPrice 148.39 |
        | 33 | ACME Daily | Jun 2 slot, 80% body, labels every five | Jun 2\nOpen $181.36\nHigh $185.18\nLow $180.87\nClose $184.10 |
        | 34 | ACME Daily | Jun 2 slot, 50% body, labels every five | Jun 2\nOpen $181.36\nHigh $185.18\nLow $180.87\nClose $184.10 |
        | 35 | ACME Daily | Jun 2 slot, 100% body, labels every five | Jun 2\nOpen $181.36\nHigh $185.18\nLow $180.87\nClose $184.10 |
        | 36 | ACME Daily | Jun 2 slot, 80% body, labels every ten | Jun 2\nOpen $181.36\nHigh $185.18\nLow $180.87\nClose $184.10 |
        | 37 | TSLA Income Statement | 2025 Automotive rectangle | Automotive $82.06B |
        | 38 | TSLA Income Statement | 2024 Automotive rectangle | Automotive\n$87.60B |

  Rule: Its bars reach about 68 percent of their final heights after 250 milliseconds of drawing

    Scenario: Compare the opening curve
      Given Signups has settled with normal motion
      When I choose Replay
      Then its bars reach about 68 percent of their final heights after 250 milliseconds of drawing
      And they reach about 94 percent after 500 milliseconds and full height after one second

  Rule: All revenue bars appear at their final heights without growing from zero

    Scenario: Finish immediately with reduced motion
      Given reduced motion is active and Monthly Revenue is visible
      When I choose Replay
      Then all revenue bars appear at their final heights without growing from zero

  Rule: The guide shows an upper dot at 338 and a lower dot at 169

    Scenario: Read the two Visitors values separately
      Given the gallery supports a pointer and Visitors shows May 16
      When I point to May 16
      Then the guide shows an upper dot at 338 and a lower dot at 169
      And the tooltip shows Desktop 338 and Mobile 169 without a total

  Rule: A dot marks 88 and the tooltip shows only Alpha 88

    Scenario: Separate the grade badge from the number
      Given the gallery supports a pointer and Review Grades shows an A under Performance
      When I point along the top spoke inside the grid
      Then a dot marks 88 and the tooltip shows only Alpha 88

  Rule: The tooltip shows N. America and Revenue 128400

    Scenario: Compare a printed amount with its raw value
      Given the gallery supports a pointer and the regional bar chart shows $128K above N. America
      When I point inside that column
      Then the tooltip shows N. America and Revenue 128400

  Rule: The guide remains at 14:41 and the tooltip shows Price 150

    Scenario: Inspect the unused time range
      Given the gallery supports a pointer and the last price point is 14:41
      When I point inside the empty plot near 16:00
      Then the guide remains at 14:41 and the tooltip shows Price 150
      And no new price point appears after 14:41

  Rule: The tooltip disappears and unrelated ribbons recover their original opacity

    Scenario: Leave the node for its ribbon
      Given Automotive shows a tooltip in the 2025 statement
      When I move to the middle of its ribbon
      Then the tooltip disappears and unrelated ribbons recover their original opacity

  Rule: All four parts of each device stack remain visible

    Scenario: Replay beside the custom stack
      Given Visitors by Device and Signups appear together after all bars settle
      When I choose Replay
      Then all four parts of each device stack remain visible
      And Signups grows again from zero without moving the card or toolbar
```

<!-- gallery-cases-end -->

```gherkin
Feature: Read values across chart families

  Rule: Scrolling preserves the order of chart groups

    Scenario: B4 — I scroll from Visitors to Traffic Sources
      Given the Chart gallery starts with Visitors
      When I scroll from Visitors to Traffic Sources
      Then a pie follows the Visitors area display

    Scenario: B5 — I scroll past the candle examples
      Given the candle cards are visible
      When I scroll past the candle examples
      Then the income statement flows follow the four candle cards
```

<a id="scenario-reference-1"></a>

### Kit reference – Visitor plots identify both series

```gherkin
Rule: Visitor plots identify both series
Scenario: Read the two visitor series
  Given I open the Visitors example
  When I follow the two series through the period
  Then the card identifies Desktop and Mobile
  And the caption uses visitors over the last three months
  And the smooth Desktop and Mobile curves share a zero baseline and span the plot width
  And each fill fades continuously from 45% opacity at the top to zero at the baseline
  And the resting curves show no permanent markers
  And the horizontal grid lines use dashes and the dates appear at eight-day intervals
```

<a id="scenario-reference-2"></a>

### Kit reference – Chart inspection reports the active point without changing the data

```gherkin
Rule: Chart inspection reports the active point without changing the data
Scenario: Read the two values for one day
  Given Visitors shows the complete April to June period
  When I point to May 16
  Then two dots mark the individual values at the same horizontal position
  And the box shows May 16 above Desktop 338 and Mobile 169
  And the upper dot marks 338 and the lower dot marks 169

Scenario: Follow the pointer between plots
  Given the May 16 box appears
  When I point inside Organic Search in Traffic Sources
  Then the May 16 box disappears
  And the sector extends beyond its neighbors
  And the other sectors fade
  And the box shows Visitors 6930 (42.2%)

Scenario: Read a plan without changing its count
  Given Plan Mix shows four separated sectors
  When I point inside Free
  Then the box shows Accounts 6420 (69.0%)
  And the center stays empty

Scenario: Read the product score
  Given Product Score shows Performance at the top
  When I point to Reliability on the upper right
  Then a dot marks the Alpha vertex
  And the box shows Reliability and Alpha 81 / 100

Scenario: Read one complete device stack
  Given Visitors by Device shows eight days
  When I point inside the first band
  Then the guide centers on Apr 1
  And the rows show desktop 222, mobile 111, tablet 67 and watch 28
  And the last row shows total 428

Scenario: Leave the device plot
  Given the Apr 1 guide appears
  When I move into the date label strip
  Then the guide and the value box disappear
```

<a id="scenario-reference-3"></a>

### Kit reference – Chart order and identity survive the two-column layout

```gherkin
Rule: Chart order and identity survive the two-column layout
Scenario Outline: Keep the final bars separate from the first line
  Given I open Chart with all eight groups
  When I set the panel width to <width> pixels
  Then I can scroll through <rows> rows of charts
  And the last bar row contains <bars> from left to right
  And a rule separates that row from Monthly Recurring Revenue
  And the last group shows the 2025 statement before the 2024 statement

  Examples:
    | width | rows | bars                        |
    | 607   | 38   | Orders                      |
    | 608   | 20   | Orders                      |
    | 904   | 17   | Top Products, Sessions, Orders |
    | 1200  | 11   | Top Products, Sessions, Orders |

Scenario: Distinguish the two Orders charts at the first two-column width
  Given the Chart panel measures 608 pixels across
  When I scroll through the bars
  Then the first Orders card measures 280 pixels across beside Refunds
  And the diagonal gradient Orders card measures 576 pixels across alone
```

<a id="scenario-reference-4"></a>

### Kit reference – Revenue comparison uses values before rounding

```gherkin
Rule: Revenue comparison uses values before rounding
Scenario: Compare December revenue before rounding
  Given Revenue vs Last Year shows 2025 and 2024
  When I point to Dec
  Then the box starts with Dec
  And the 2025 row shows $62K
  And the 2024 row shows $41K
  And Change shows +50.0% in the positive chart color
```

<a id="scenario-reference-5"></a>

### Kit reference – The device chart supports month filters and a wrapping legend

```gherkin
Rule: The device chart supports month filters and a wrapping legend
Scenario: Compare the full year and a single month
  Given Revenue vs Last Year shows Trending up by 37.2% year over year
  When I point to December
  Then the tooltip shows Change +50.0%
  And the footer retains 37.2% and its green rising icon

Scenario: Wrap the device legend
  Given Visitors by Device has Desktop, Mobile, Tablet and Watch in one row
  When I narrow the card until the legend wraps
  Then each color stays beside its device name
  And the four entries retain their reading order
  And the heading retains its width
```

<a id="scenario-reference-6"></a>

### Kit reference – Chart interactions preserve the meaning of bars and flows

```gherkin
Rule: Chart interactions preserve the meaning of bars and flows
Scenario: Replay the positive and negative bars
  Given Net Cash Flow shows June and August below zero
  When I activate Replay
  Then the June and August bars extend down as the other ten extend up
  And their labels finish at -$900 and -$600
  And the yearly net stays $88K

Scenario: Move the emphasis between bars
  Given the pointer highlights January in Downloads
  When I move to February
  Then the guide moves to February
  And February returns to full strength
  And the other bars settle at 55% of their original opacity

Scenario: Trace the Automotive contribution
  Given the income statement bands show at 30% opacity
  When I point to Automotive
  Then its connected band retains 30% opacity
  And unrelated bands fade to 9% opacity
  And all nodes keep their previous positions
```

## Compare the original Kit drawings

Use the local Kit checkout at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
Read the [story source](../research/01-source.md#evidence), its input data and the drawing code together.
Paths below start at `crates/`. The story file is `story/src/stories/chart_story/chart_story.rs`.
A point is a logical display unit. A ribbon connects two accounts in an income statement.
Tesla uses the stock symbol TSLA. The statements identify each fiscal year (FY).

| Card and original image | Story lines | Drawing source and visible result |
| --- | --- | --- |
| [1 · Visitors](../../../design/explorer-review/reference/light/13-chart.jpg) | 482–490, 520–545 | `component/src/chart/area_chart.rs` lines 363–506 and 588–599. Draw each series independently. Show guide dots only during inspection. |
| [27 · Active Subscriptions](../../../design/explorer-review/reference/light/13-chart-page12.jpg) | 1141–1155 | `component/src/chart/line_chart.rs` lines 458–476. Draw the horizontal part before the vertical part of each step. |
| [28 · Deploys](../../../design/explorer-review/reference/light/13-chart-page12.jpg) | 1156–1175 | Use the same line renderer with round dots. Keep each dot circular at both widths. |
| [32 · Intraday Price](../../../design/explorer-review/reference/light/13-chart-page14.jpg) | 1257–1284 | Use the area renderer with straight segments. Reserve all minute positions. Leave the remaining 79 positions empty. |
| [37 · TSLA Income Statement 2025](../../../design/explorer-review/reference/light/13-chart-page17.jpg) | 1300–1368 | Read `story/src/fixtures/tsla-income-statement.json` lines 4–176. Show a change only when the account has one. |
| [38 · TSLA Income Statement 2024](../../../design/explorer-review/reference/light/13-chart-page17.jpg) | 1300–1368 | Read the same data file at lines 178–350. Keep the 2024 values and the two-line label format. |

Use `component/src/chart/mod.rs` lines 412–420 and 490–510 for the grid.
Each dash measures four points. The gap measures two points. Keep the baseline solid.
Use `component/src/chart/sankey_chart.rs` lines 445–528 and 600–749 for label space, ribbon colors and text.
Center the nodes and use the square root of each amount to scale its height.
Keep the 264-point annual plot height when the footer wraps.
Compare the amount, optional change, account name and footer for each year.

Check the local and signed server windows at the reference width of 1141 points.
Compare the [dark opening](../../../design/explorer-review/reference/dark/13-chart.jpg) and the light images above.
Repeat the checks at panel widths of 607 and 608 points. Check the last card in each layout.
Record clipped numbers, label collisions and any differences from the reference separately.
A matching amount or tooltip alone cannot establish a visual match.

#### Read the complete annual figures when the panel narrows

For both statements on [page 17](../../../design/explorer-review/reference/light/13-chart-page17.jpg), keep numbers, signs and precision.
The owner approves this adjustment to the reference when a numeric line does not fit.
Keep 10 points for every account name and every figure that fits.
For an overflowing figure, use the largest fitting size from 8 through 10 points.
Keep every node in place. Keep the full name and amount on hover.
If the complete change still overflows at eight points, remove just the excess space after the arrow.
Keep the arrow and all other characters. Retain the six-point gap beside the node.

| Given | When | Then |
| --- | --- | --- |
| The 2025 Automotive amount fits at 10 points | I narrow the panel | I still read $82.06B at 10 points. |
| The 2025 energy change needs 54 points at the default size | I give it 43.2 points of space | I read ▲ +26.62% at 8 points. |
| A change fits between 8 and 10 points | I resize the panel | The complete change uses the largest size that fits. |
| The eight-point change needs 44.293 points | I give it 43.2 points | The space after the arrow decreases by 1.093 points. |
| The two 2024 accounts are close | I read the narrow statement after Replay | I can distinguish $17.45B from $1.27B. |

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B4 | I scroll from Visitors to Traffic Sources | a pie follows the Visitors area display |
| B5 | I scroll past the candle examples | the income statement flows follow the four candle cards |

## Scope

The gallery owns the example data and navigation. The component supplies the visible result.

## Laws

L1. Scrolling preserves the order of chart groups.

## Invariants

I1. Each summary follows its own series.
I2. Repeating an observation leaves the series and summary unchanged.

## Kit sections and images

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Replay | RotateCw precedes Replay on the persistent toolbar. Activation restarts animated charts. The device stacks stay fully drawn. |
| Trend summaries | TrendingUp in success color or TrendingDown in danger color follows the corresponding trend text. Use a separate rounded square for each legend color. |

### Light · Visitors, Traffic Sources, Browser Share, Plan Mix and Revenue by Region (partial)

[![Light · Visitors, Traffic Sources, Browser Share, Plan Mix and Revenue by Region (partial)](../../../design/explorer-review/reference/light/13-chart.jpg)](../../../design/explorer-review/reference/light/13-chart.jpg)

### Light · Plan Mix and Revenue by Region tail, Product Score, Alpha vs Beta, Review Grades, Beta Profile

[![Light · Plan Mix and Revenue by Region tail, Product Score, Alpha vs Beta, Review Grades, Beta Profile](../../../design/explorer-review/reference/light/13-chart-page2.jpg)](../../../design/explorer-review/reference/light/13-chart-page2.jpg)

### Light · Product Score and Alpha vs Beta tail, Review Grades, Beta Profile, Monthly Revenue, Revenue by Region

[![Light · Product Score and Alpha vs Beta tail, Review Grades, Beta Profile, Monthly Revenue, Revenue by Region](../../../design/explorer-review/reference/light/13-chart-page3.jpg)](../../../design/explorer-review/reference/light/13-chart-page3.jpg)

### Light · Review Grades and Beta Profile tail, Monthly Revenue, Revenue by Region, Visitors by Device, Signups

[![Light · Review Grades and Beta Profile tail, Monthly Revenue, Revenue by Region, Visitors by Device, Signups](../../../design/explorer-review/reference/light/13-chart-page4.jpg)](../../../design/explorer-review/reference/light/13-chart-page4.jpg)

### Light · Monthly Revenue and Revenue by Region tail, Visitors by Device, Signups, Orders, Refunds

[![Light · Monthly Revenue and Revenue by Region tail, Visitors by Device, Signups, Orders, Refunds](../../../design/explorer-review/reference/light/13-chart-page5.jpg)](../../../design/explorer-review/reference/light/13-chart-page5.jpg)

### Light · Visitors by Device and Signups tail, Orders, Refunds, Top Products, Page Views

[![Light · Visitors by Device and Signups tail, Orders, Refunds, Top Products, Page Views](../../../design/explorer-review/reference/light/13-chart-page6.jpg)](../../../design/explorer-review/reference/light/13-chart-page6.jpg)

### Light · Orders and Refunds tail, Top Products, Page Views, Net Cash Flow, Downloads

[![Light · Orders and Refunds tail, Top Products, Page Views, Net Cash Flow, Downloads](../../../design/explorer-review/reference/light/13-chart-page7.jpg)](../../../design/explorer-review/reference/light/13-chart-page7.jpg)

### Light · Top Products and Page Views tail, Net Cash Flow, Downloads, gradient Refunds and Page Views

[![Light · Top Products and Page Views tail, Net Cash Flow, Downloads, gradient Refunds and Page Views](../../../design/explorer-review/reference/light/13-chart-page8.jpg)](../../../design/explorer-review/reference/light/13-chart-page8.jpg)

### Light · Net Cash Flow and Downloads tail, gradient Refunds, Page Views, Top Products and Sessions

[![Light · Net Cash Flow and Downloads tail, gradient Refunds, Page Views, Top Products and Sessions](../../../design/explorer-review/reference/light/13-chart-page9.jpg)](../../../design/explorer-review/reference/light/13-chart-page9.jpg)

### Light · Refunds and Page Views tail, Top Products, Sessions, diagonal gradient Orders

[![Light · Refunds and Page Views tail, Top Products, Sessions, diagonal gradient Orders](../../../design/explorer-review/reference/light/13-chart-page10.jpg)](../../../design/explorer-review/reference/light/13-chart-page10.jpg)

### Light · Top Products and Sessions tail, diagonal gradient Orders, Monthly Recurring Revenue, Conversion Rate

[![Light · Top Products and Sessions tail, diagonal gradient Orders, Monthly Recurring Revenue, Conversion Rate](../../../design/explorer-review/reference/light/13-chart-page11.jpg)](../../../design/explorer-review/reference/light/13-chart-page11.jpg)

### Light · Orders tail, Monthly Recurring Revenue, Conversion Rate, Active Subscriptions, Deploys

[![Light · Orders tail, Monthly Recurring Revenue, Conversion Rate, Active Subscriptions, Deploys](../../../design/explorer-review/reference/light/13-chart-page12.jpg)](../../../design/explorer-review/reference/light/13-chart-page12.jpg)

### Light · Monthly Recurring Revenue and Conversion Rate tail, Active Subscriptions, Deploys, Active Users, Sessions

[![Light · Monthly Recurring Revenue and Conversion Rate tail, Active Subscriptions, Deploys, Active Users, Sessions](../../../design/explorer-review/reference/light/13-chart-page13.jpg)](../../../design/explorer-review/reference/light/13-chart-page13.jpg)

### Light · Active Subscriptions and Deploys tail, Active Users, Sessions, Revenue vs Last Year, Intraday Price

[![Light · Active Subscriptions and Deploys tail, Active Users, Sessions, Revenue vs Last Year, Intraday Price](../../../design/explorer-review/reference/light/13-chart-page14.jpg)](../../../design/explorer-review/reference/light/13-chart-page14.jpg)

### Light · Active Users and Sessions tail, Revenue vs Last Year, Intraday Price, ACME Daily daily and narrow bodies

[![Light · Active Users and Sessions tail, Revenue vs Last Year, Intraday Price, ACME Daily daily and narrow bodies](../../../design/explorer-review/reference/light/13-chart-page15.jpg)](../../../design/explorer-review/reference/light/13-chart-page15.jpg)

### Light · Revenue vs Last Year and Intraday Price tail, ACME Daily daily, narrow bodies, wide bodies and every tenth label

[![Light · Revenue vs Last Year and Intraday Price tail, ACME Daily daily, narrow bodies, wide bodies and every tenth label](../../../design/explorer-review/reference/light/13-chart-page16.jpg)](../../../design/explorer-review/reference/light/13-chart-page16.jpg)

### Light · ACME Daily first pair tail, wide bodies and every tenth label, both TSLA Income Statement flows

[![Light · ACME Daily first pair tail, wide bodies and every tenth label, both TSLA Income Statement flows](../../../design/explorer-review/reference/light/13-chart-page17.jpg)](../../../design/explorer-review/reference/light/13-chart-page17.jpg)

### Dark · Visitors, Traffic Sources, Browser Share, Plan Mix and Revenue by Region (partial)

[![Dark · Visitors, Traffic Sources, Browser Share, Plan Mix and Revenue by Region (partial)](../../../design/explorer-review/reference/dark/13-chart.jpg)](../../../design/explorer-review/reference/dark/13-chart.jpg)

<!-- end Kit sections -->

## Verification

Run each scenario with independent data. Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

### Named acceptance checks

[Explorer sections](../../../checks/explorer-coverage/06-visuals.md#chart) · [Reference images](../research/01-source.md#reference-images)

Record the actual observation and capture for each row in Local and signed Server modes.
Compare preview and detail. Report any missing example separately.
The observations below define expectations. They do not report product results.

For each card, compare its labels and geometry. Where selection is enabled, match the guide to the selected value.
Fiscal year (FY) identifies the reporting period.

| Named check | Expected observation | Source |
| --- | --- | --- |
| 01 Chart group 1 | The Visitors card starts the gallery with two series with a common baseline. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1606) |
| 02 Chart group 2 | The four pie cards follow Visitors. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1607) |
| 03 Chart group 3 | The four radar cards follow the pies. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1608) |
| 04 Chart group 4 | The fifteen bar cards follow the radar group. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1609) |
| 05 Chart group 5 | Four line cards follow the bars. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1626) |
| 06 Chart group 6 | The next four cards show areas over time. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1627) |
| 07 Chart group 7 | Four candle cards share the same 40 sessions. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1628) |
| 08 Chart group 8 | Two annual statements close the gallery in descending year order. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1634) |
| 09 AreaStacked | Desktop and Mobile share the same date axis. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1606) |
| 10 Pie | Traffic Sources uses full slices for visitor counts. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1607) |
| 11 PieDonut | Browser Share leaves the center open. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1607) |
| 12 PiePadAngle | Plan Mix separates the account slices with gaps. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1607) |
| 13 PieLabel | Revenue by Region labels slices with region names. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1607) |
| 14 Radar | Product Score shows the Alpha profile. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1608) |
| 15 RadarMultiple | Alpha and Beta share the same dimensions. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1608) |
| 16 RadarDots | Review Grades marks each Alpha value with a dot. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1608) |
| 17 RadarLinesOnly | Beta Profile uses an outline without a visible fill. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1608) |
| 18 Bar | Monthly Revenue shows money on the value axis. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1609) |
| 19 BarMixed | Revenue by Region uses different colors for different regions. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1609) |
| 20 BarStacked | Visitors by Device stacks Desktop, Mobile, Tablet and Watch. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1609) |
| 21 BarRounded | Signups has rounded bars and abbreviated counts. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1609) |
| 22 BarBottomAligned | Orders rise from the bottom axis. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1609) |
| 23 BarTopAligned | Refunds hang from the top axis. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1609) |
| 24 BarLeftAligned | Top Products extends right from the left edge. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1609) |
| 25 BarRightAligned | Page Views extends left from the right edge. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1609) |
| 26 BarNegative | Net Cash Flow places deficits and surpluses on opposite sides of zero. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1609) |
| 27 BarGradientBottom | Downloads uses a bottom-aligned gradient. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1609) |
| 28 BarGradientTop | Refunds uses a top-aligned gradient. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1609) |
| 29 BarGradientLeft | Page Views uses a left-aligned gradient. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1609) |
| 30 BarGradientRight | Top Products uses a right-aligned gradient. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1609) |
| 31 BarGradientPerBar | Each Sessions bar carries its own gradient. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1609) |
| 32 BarGradientDiagonal | Orders shows a diagonal gradient. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1609) |
| 33 Line | Monthly Recurring Revenue connects consecutive monthly amounts. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1626) |
| 34 LineLinear | Conversion Rate uses straight segments. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1626) |
| 35 LineStepAfter | Active Subscriptions holds the previous level until the next step. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1626) |
| 36 LineDots | Deploys marks each monthly value with a dot. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1626) |
| 37 Area | Active Users fills the area below the monthly series. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1627) |
| 38 AreaLinear | Sessions uses straight boundaries between monthly points. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1627) |
| 39 AreaGradient | Revenue vs Last Year distinguishes 2024 from 2025. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1627) |
| 40 AreaInProgress | Intraday Price leaves room for the remaining minutes. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1627) |
| 41 Candlestick | Daily shows the opening and closing prices for each session. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1628) |
| 42 CandlestickNarrow | Narrow bodies use half the available width. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1628) |
| 43 CandlestickWide | Wide bodies use the full width. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1628) |
| 44 CandlestickTickMargin | Every tenth label retains all forty sessions. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs#L1628) |
| 45 FY 2025 | Automotive contributes 82.056 billion dollars to the 2025 statement. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/fixtures/tsla-income-statement.json#L5) |
| 46 FY 2024 | Automotive contributes 87.604 billion dollars to the 2024 statement. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/fixtures/tsla-income-statement.json#L179) |

## Code layout

See the [proposed plan](../plans/03-story.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).

## Gallery contract

[Visual checks for every group](../checks/04-acceptance/visuals.md) · [Values](../checks/04-acceptance/values.md) · [Gallery scenarios](#scenarios)

Check 24 scenarios and the four rows of the resize outline in both delivery modes.
Reject extra controls, missing periods, incorrect data, clipped cards and an incomplete final row.
The final row of bars at two columns contains one full-width Orders card.

### Follow the selected points

The owner approves the same point highlight across the Chart gallery on 21 December 2026.
Use the [38 pointer examples](#read-values-with-the-pointer) for the targets and readings.
A series is a set of related values. Each selected series has its own marker at its actual score.

| Cards | Selection | Marker |
| --- | --- | --- |
| 1 | Visitors by date | Desktop and Mobile |
| 6–9 | Nearest radar spoke | One per product, including both Alpha and Beta in the comparison |
| 25–28 | Monthly line, step or dot | One at the selected reading |
| 29–32 | Area by month or minute | One per series, including both years in the comparison |
| 2–5, 10–24, 33–38 | Sector, bar, stack, candle or flow node | Retain the shape highlight and its tooltip |

[Visitors](../../../design/explorer-review/reference/light/13-chart.jpg) · [Radar](../../../design/explorer-review/reference/light/13-chart-page2.jpg) · [Monthly points](../../../design/explorer-review/reference/light/13-chart-page12.jpg) · [Area points](../../../design/explorer-review/reference/light/13-chart-page14.jpg)

Given the pointer starts outside a plot, when I select a point, then its dot appears at that reading.
The dot has an eight-point diameter and a one-point border in the background color.
A ring in the series color grows to a diameter of 20 points at 20 percent opacity.
When I change the selection, each dot and its ring move together without passing the new value.
When I leave the plot, the rings shrink and all temporary markers fade.
The six Review Grades dots and the fixed Deploys dots remain visible.
With reduced motion, I see the final selection immediately.

### Compare the desktop point markers

Open the [desktop captures](../checks/04-acceptance/native/narrow-review/). Compare `radar-light.png` and `radar-dark.png`.
Use `line-area-hover.png` for the line and area points.

Read each radar row from left to right. Compare the first score, the change of spoke and the second score.
After exit, the temporary markers disappear. The fixed dots remain on Review Grades.
The frame after input can still show the previous position. The timed checks measure intermediate positions.

### Follow the selected shape

The owner approves this extension on 21 December 2026.
Use the [sector examples](../../113-pie-chart/features/03-story.md#move-between-sectors) for cards 2 through 5.
Use the [category examples](../../111-bar-chart/features/03-story.md#follow-a-category) for cards 10 through 24.
The pointer readings and the order of all 38 cards stay the same.
