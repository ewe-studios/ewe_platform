# Plot source index

This index links reference material for review. It records no owner approval or product result.

## Questions and answers (Q&A)

**Where does the example run?** This example shares `ChartStory`. Kit has no separate Plot registration. Plot supplies the scale and guide for the shared example.

**What needs comparison?** Map 1 and 3 to 100 and 0 respectively. Compare the moving guide with the monthly revenue reading.

## Evidence

[Explorer coverage](../../../checks/explorer-coverage/06-visuals.md#chart) · [Module inventory](../../../checks/explorer-coverage/reference-modules.md)

- [crates/story/src/gallery.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L79)
- [crates/story/src/stories/chart_story/chart_story.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/chart_story/chart_story.rs)
- [crates/base/src/plot/scale/linear.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/plot/scale/linear.rs)
- [crates/component/src/plot/tooltip.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/plot/tooltip.rs)

## Reference images

Shared example in the Chart. No dedicated Kit capture exists for this story.
The Monthly Revenue and Visitors by Device examples show plot context. Verify guide movement separately.

- [Light Kit capture continuation 3](../../../design/explorer-review/reference/light/13-chart-page3.jpg)
- [Light Kit capture continuation 4](../../../design/explorer-review/reference/light/13-chart-page4.jpg)
- [Light Kit capture continuation 5](../../../design/explorer-review/reference/light/13-chart-page5.jpg)

[Story](../STORY.md)
