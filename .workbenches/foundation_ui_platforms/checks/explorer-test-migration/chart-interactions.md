# Chart interaction and renderer checks

[Issue 2510][issue] tracks this migration from commit `99fd05e4f`.
The [Chart gallery feature][chart-gallery] defines the gallery order and the role of the annual reports.
A guide shows the label and value of a selected mark.

The [shared scenarios][spec] use one trigger per fresh fixture.
The [desktop registration][registration] runs the same 185 scenarios in Local and in-process Server modes.
The [desktop driver][driver] sends input and reads the visible and accessible results.
The [renderer checks][renderer] measure painted marks and card placement through the simulated desktop.
The [existing Chart geometry and drawing checks][chart-contracts] provide the style observations.

## Assertion map

| Original source | Shared scenario and expected observation | Desktop renderer observation |
| --- | --- | --- |
| [Card groups and order][old-layout] | | [Card placement][layout] opens every group and card at 1320 and 640 by 760 pixels. Each plot has positive width and height. Each card fits within its group vertically. Card positions increase in top-to-bottom and left-to-right order. |
| [Reach and read the first guide][old-first-guide] | [Home][home] focuses each of the 38 charts. Home displays the first guide. The visible summary and accessible text contain its label. The four candle examples also report Monday open 3, high 9, low 1 and close 7. | The desktop fixture checks that the plot fits inside the visible viewport after scrolling. |
| [Next guide, dismiss and hover][old-next-guide] | [Right][right] changes the guide from the first value. [Escape][escape] clears the guide after Right. [Hover][hover] restores the exact first label after the keyboard steps and dismissal. Each check runs at 640 by 760 pixels for every chart. | The desktop driver obtains the painted first guide point for the pointer input. |
| [Positive and negative bars][old-signed] | [Signed adjustment][signed] reports `Adjustment: -3` after scroll. | [Signed bar marks][signed-paint] start at the same horizontal coordinate. The positive mark ends to the right and the negative mark ends to the left. |
| [Two radar weeks][old-radar] | [Radar week names][radar] finds `Current week` and `Prior week` in the summary after scroll. | [Radar marks][radar-paint] differ between the two weeks before the update. |
| [Pointer and keyboard update][old-update] | [Increase Tuesday visits][update] runs once by pointer and once by keyboard. The signed bar, two-week radar, stacked area and smooth line summaries show `Tuesday: 9`. The accessible text contains each complete updated summary. | [Radar marks][radar-paint] keep the first and third current-week points and move the Tuesday point to the right. The complete prior week stays fixed. Both input methods run. |
| [Keyboard reset and Back][old-reset] | [Reset][reset] restores `Tuesday: 7` in the radar summary after each increase input. [Back][back] restores the gallery preview with `Tuesday: 7` after both update and reset pairs. | [Radar marks][radar-paint] return to the complete original current week after each reset. |
| [Annual first guide and period][old-period] | [Open the annual guide][annual-home] checks `2025 Annual (FY 2025)` and `2024 Annual (FY 2024)` separately. Automotive revenue reads `82056000000` and `87604000000`, respectively. The first guide matches the first flow label. | |
| [Annual income items][old-nodes] | [Open the annual guide][annual-home] finds the labels of all 13 income items in each report summary. | [Annual flow paint][annual-paint] checks that each item has four corners and positive width and height. |
| [Annual guide order][old-flows] | [Right on a flow][annual-right] checks the remaining 11 flows against their reported labels for each year. [Right after the final flow][annual-node] reads `Automotive` as the first node. | [Annual flow paint][annual-paint] checks at least four painted points for each of the 12 ribbons in both reports. |

The desktop chart fixture opens the panel through the Components catalog.
The guide cases use the narrow window.
Visit updates and annual report cases use the default desktop window of 1320 by 900 pixels.
The report uses FY for fiscal year.

## Related features

- [Area Chart gallery][area] and [Line Chart gallery][line] describe the traffic examples.
- [Bar Chart style][bar] and [Radar Chart style][radar-style] describe the signed comparison and two profiles.
- [Pie Chart gallery][pie] and [Candlestick Chart gallery][candlestick] describe the share and price cards.
- [Sankey Chart gallery][sankey] and the [annual report fixture][reports] describe the two periods.

## Controlled wrong observations

Each probe changes one captured result before its assertion. The failure must name that exact assertion.

| Case | Temporary observation |
| --- | --- |
| Home | Clear the summary or its accessible flag. For candles, replace Monday's open value in a separate probe. |
| Right | Return the first guide label again. |
| Escape | Return a visible guide. |
| Hover | Return an empty guide observation. |
| Signed adjustment | Return `Adjustment: 3`. |
| Radar week names | Remove `Prior week` from the observed summary. |
| Update | Change one summary to `Tuesday: 7` or clear its accessible flag. Apply each change in a separate probe. |
| Reset | Return a radar summary with `Tuesday: 9`. |
| Back | Return a gallery preview with `Tuesday: 9`. |
| Annual Home | Substitute the other period’s revenue or an unrelated first flow. Remove the period or an item label from the summary. |
| Annual Right | Return a different flow label. |
| Final annual Right | Return the last flow label. |
| Card placement | Replace the plot width with zero, move a card outside its group or repeat a card position. |
| Signed bar marks | Move the negative bar’s origin or move its endpoint to its origin. |
| Radar marks | Make the two weeks equal before the update. Change Monday, Wednesday, the prior week or the restored series. Keep Tuesday fixed after update. |
| Annual flow paint | Remove a node corner, use a node with no area or use an empty ribbon. |

## Verification

The arm64 macOS desktop target passes the three original tests and all 374 replacements in the same build.
It also passes the earlier chart style geometry test with the shared Chart fixture.
The source comparison maps 35 assertion sites from the three original tests to these replacements.

The fault run makes all 370 shared cases fail at their intended assertions.
Multiple observations in Home, Update and the annual report produce 494 shared failure runs.
Fourteen renderer faults each fail at their intended assertion in Local and in-process Server modes.
All 522 temporary failures occur at the intended assertions. Source bytes match the clean sources after the run.

The exact test list grows from 2,256 to 2,630 after registration.
Retirement removes only the three original names. The final list has 2,627 tests.
The clean rebuild passes all 374 replacements again. Rust formatting, Git diff, source links and story coverage pass.

Live signed Server delivery, physical device input, browsers, Apple mobile, Android, and screen reader use still need verification.
The image review also remains open for both themes, both reading directions and larger text.

[issue]: https://github.com/ewe-studios/ewe_platform/issues/2510
[chart-gallery]: ../../stories/102-chart/features/03-story.md#scenarios
[area]: ../../stories/110-area-chart/features/03-story.md#scenarios
[bar]: ../../stories/111-bar-chart/features/02-styled-component.md#scenarios
[line]: ../../stories/112-line-chart/features/03-story.md#scenarios
[pie]: ../../stories/113-pie-chart/features/03-story.md#scenarios
[radar-style]: ../../stories/114-radar-chart/features/02-styled-component.md#scenarios
[candlestick]: ../../stories/115-candlestick-chart/features/03-story.md#scenarios
[sankey]: ../../stories/116-sankey-chart/features/03-story.md#scenarios
[reports]: ../desktop-chart-review/fixtures/README.md
[chart-contracts]: chart-contracts.md
[registration]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/chart/desktop.rs
[driver]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/chart/infra/drivers/desktop.rs
[spec]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/chart/spec.rs
[home]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/chart/spec.rs#L8
[right]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/chart/spec.rs#L15
[escape]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/chart/spec.rs#L22
[hover]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/chart/spec.rs#L29
[signed]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/chart/spec.rs#L38
[radar]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/chart/spec.rs#L44
[update]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/chart/spec.rs#L50
[reset]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/chart/spec.rs#L56
[back]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/chart/spec.rs#L63
[annual-home]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/chart/spec.rs#L72
[annual-right]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/chart/spec.rs#L84
[annual-node]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/chart/spec.rs#L97
[renderer]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/chart_interactions_simulated_desktop.rs
[layout]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/chart_interactions_simulated_desktop.rs#L68
[signed-paint]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/chart_interactions_simulated_desktop.rs#L109
[radar-paint]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/chart_interactions_simulated_desktop.rs#L122
[annual-paint]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/chart_interactions_simulated_desktop.rs#L154
[old-layout]: https://github.com/ewe-studios/ewe_platform/blob/99fd05e4f08c8a4819a22ff119cb7fb1670b36a2/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/chart_review.rs#L40-L73
[old-first-guide]: https://github.com/ewe-studios/ewe_platform/blob/99fd05e4f08c8a4819a22ff119cb7fb1670b36a2/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/chart_review.rs#L74-L94
[old-next-guide]: https://github.com/ewe-studios/ewe_platform/blob/99fd05e4f08c8a4819a22ff119cb7fb1670b36a2/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/chart_review.rs#L95-L101
[old-signed]: https://github.com/ewe-studios/ewe_platform/blob/99fd05e4f08c8a4819a22ff119cb7fb1670b36a2/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/chart_review.rs#L106-L122
[old-radar]: https://github.com/ewe-studios/ewe_platform/blob/99fd05e4f08c8a4819a22ff119cb7fb1670b36a2/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/chart_review.rs#L123-L129
[old-update]: https://github.com/ewe-studios/ewe_platform/blob/99fd05e4f08c8a4819a22ff119cb7fb1670b36a2/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/chart_review.rs#L130-L161
[old-reset]: https://github.com/ewe-studios/ewe_platform/blob/99fd05e4f08c8a4819a22ff119cb7fb1670b36a2/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/chart_review.rs#L162-L177
[old-period]: https://github.com/ewe-studios/ewe_platform/blob/99fd05e4f08c8a4819a22ff119cb7fb1670b36a2/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/chart_review.rs#L181-L198
[old-nodes]: https://github.com/ewe-studios/ewe_platform/blob/99fd05e4f08c8a4819a22ff119cb7fb1670b36a2/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/chart_review.rs#L199-L221
[old-flows]: https://github.com/ewe-studios/ewe_platform/blob/99fd05e4f08c8a4819a22ff119cb7fb1670b36a2/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/chart_review.rs#L222-L231
