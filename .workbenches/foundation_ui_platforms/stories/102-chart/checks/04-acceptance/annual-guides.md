# Read Automotive and check the editable preview

[Issue 2856](https://github.com/ewe-studios/ewe_platform/issues/2856) follows the
[gallery scenarios](../../features/03-story.md#scenarios).
The reference shows [both annual reports](../../../../design/explorer-review/reference/light/13-chart-page17.jpg)
and [the product comparison](../../../../design/explorer-review/reference/light/13-chart-page2.jpg).
In each amount, B means one billion United States dollars.

## Read the painted tooltip

Open Chart in local and signed server modes.
Scroll to the last two reports. Point inside the Automotive rectangle of each plot.
The table uses the [original amounts](values.md#2025-annual-in-united-states-dollars).
Read the lines in order. Neither tooltip includes a growth rate.

| Report | First line | Second line |
| --- | --- | --- |
| 2025 | `Automotive $82.06B` | None |
| 2024 | `Automotive` | `$87.60B` |

Both modes originally returned only `Automotive` for both years.
The driver now points to the center of each painted rectangle.
It saves the last painted tooltip. The scenario compares the full text, including the line break.
The keyboard still identifies the node by name.
Check visible node labels and ribbon emphasis separately.

## Check the effect of a preview change

1. Find Chart and read seven visits for Tuesday.
2. Open Chart. Read the first two days of April. Save both radar profiles.
3. Return to the gallery. Use the keyboard to update visits. Read nine visits.
4. Open Chart again. Read the April values and save both profiles.
5. Return and choose Reset. Read seven visits.
6. Open Chart again. Read the April values and compare the three pairs of profiles.

A temporary change left Tuesday at seven after Update.
The revised comparison stopped at nine expected visits, before comparing the radar profiles.
The test uses the original Update and Reset actions after this check.

## Verification on macOS

Run the desktop headless target with these filters in the component explorer package.

| Filter | Scope |
| --- | --- |
| `::automotive_20` | Two reports in each of two modes |
| `chart_radar_keeps_both_series_when_preview_visits_change` | One registration exercises both modes |
| `::right_reads_automotive_node` | Keyboard navigation to the original node name |

The four pointer checks failed before the change. They passed with the two report formats.
The preview comparison passed with both original actions.

### Additional annual regression checks

The monthly pointer build at `7de86fee4` passes all 25 additional macOS headless registrations.
The table counts each registration once. It excludes the original seven focused checks.
The local and signed server checks use the same desktop driver.

| Check | Passed |
| --- | ---: |
| Home, Right, Escape and pointer return on both years in both modes | 16 |
| Annual summaries for both years in both modes | 4 |
| Remaining keyboard combinations for Automotive | 2 |
| Replay at the last pair in both modes | 2 |
| Positive node and ribbon geometry across both modes | 1 |

These checks do not establish exact label layout, link opacity or ribbon hit testing.
