# Stepper gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/stepper_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/72-stepper.jpg)

Use [the section measurements](visuals.md) for each case. Check Local and signed in-process Server separately.
Record actual results and differences. Product comparison remains pending.

## Manual comparison

1. Open Stepper in English with the light theme at 1141 × 1399 pixels. Select Medium.
2. Compare each frame with the [Kit measurements](visuals.md). Check heading starts, outer borders, margins and caption baselines.
3. Compare Calendar, Inbox, Frame and Info with the four Kit outlines. Reject colored emoji or icons inside labels.
4. Compare Building2, Asterisk, Folder and CircleCheck from top to bottom. Check every description against its title.
5. Count ten lines. Compare their endpoints and colors with the [connector table](visuals.md#connector-measurements).
6. Select horizontal Step 3 and vertical Step 4. Both last lines turn dark. No line continues beyond either marker.
7. Return both groups to Step 2. Only the first line in each group stays dark.
8. Choose Shipping. Check that only the Calendar to Inbox line turns dark in Icon Stepper.
9. Select centered Step 3. Both lines darken. Numbers 1, 2 and 3 stay centered above their labels.
10. Select extra small. Check empty circles and readable captions. Return to Medium and check all numbers and icons.
11. Move keyboard focus to Preview. Check the ring. Hover and press Preview to compare the two secondary fills.
12. Open Options and check Disabled. Reopen Options and verify the check mark. Try Finish and verify unchanged selections.
13. Reduce the window width to 640 pixels. Scroll each section into view. Check for cropped captions, overlapping text or missing steps.

The driver checks painted rectangles and control bounds. Inspect final compositing, glyphs, font weights, focus and menu paint manually.
Record each discrepancy with the mode, size, input and screenshot.
