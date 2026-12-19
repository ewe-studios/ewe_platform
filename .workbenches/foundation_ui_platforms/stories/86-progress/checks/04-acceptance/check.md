# Progress gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/progress_story.rs)

Run each of the fourteen scenarios in Local and in-process Server modes.
Use the [visual measurements and manual checks](visuals.md) for both sections.
Record the actual menu order, labels, bounds, loading motion and final value for each mode.
A matching file digest alone cannot verify these outcomes.

- [View 1](../../../../design/explorer-review/reference/light/53-progress.jpg)

## Desktop observations


**Pending local test mapping.** The paths and case names below refer to the local worktree. This documentation update excludes the revised tests.

The executable examples (`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/progress/spec.rs`) follow the scenario order.
The desktop driver (`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/progress/infra/drivers/desktop.rs`) measures an English window at the Kit capture size.
Each mode has fourteen separate cases.

The current panel exposes individual preset buttons and extra upload actions.
It lacks the grouped menus, named cards, named section descriptions and centered percentage required for comparison.
The tests expect these observation names under the `progress-` prefix.

- Use `size`, `value`, `options`, `play` and `play-icon` for toolbar controls and the Play image.
- Use `upload-heading`, `upload-description`, `circular-heading` and `circular-description` for the section text.
- Use `upload-card` and `circular-card` for the inner cards.
- Read the estimate and analysis description in the same locations during Loading.
- Read the ring percentage through `radial` only when the ring has a value.

A missing observation fails its case. Product implementation remains paused.
