# DatePicker gallery review

[Acceptance scenarios](gallery.feature) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/21-datepicker.jpg)
- [View 2](../../../../design/explorer-review/reference/light/21-datepicker-page2.jpg)

## Desktop fixture

Use 8 March 2028 at 09:00 in Local and signed Server. Keep the December examples for comparison.
The first capture shows 15 December 2026 at 11:10. The lower capture shows 11:32.
The initial reports both read `Value: None`. Date changes update the first report. Time edits update the second.
Only Default and the two ranges write the first report.

Check the exact headings and descriptions in [the cases](gallery.feature).
At 1320 × 1000 and 640 × 760, measure eleven centered fields in seven sections.
Each field spans 280 pixels. XSmall, Small, Medium and Large use heights of 20, 24, 32 and 44 pixels.
Check the 12-pixel gaps in both three-field groups.
Default and Date range start with a trailing clear cross. All other fields show Calendar.
Clear replaces the cross with Calendar. Check the secondary background and missing frame on Without appearance.
Check the open calendar separately. Only Date range shows two months.
Move to February before selecting leap day in Empty range. Return to March for the second date.
Check that Escape discards an unfinished replacement and restores focus.
Check both range preset lists and all three single presets. Last Month subtracts 30 days.
Check the year list from 1927 through 2028. The upper bound in the source is exclusive.
Record each mode separately. A missing observation leaves the case open.

[Measured Kit sections](visuals.md)

## Desktop observation gaps

The examples use the existing March fixture. They do not set the clock to either December capture.
The driver expects named section containers, headings and descriptions under `date-picker-section-<section>`.
It reads each trailing image from `<field>-icon` and the arrows from the previous and next controls.
The current panel lacks these named observations. It also lacks month navigation, year choices and a named period control.
A missing target fails its case. The product work remains paused.
Verify the count of emitted changes, spoken announcements, blocked-day accessibility state and exact December values separately.
Use the [visual checklist](visuals.md) for details outside the driver.
