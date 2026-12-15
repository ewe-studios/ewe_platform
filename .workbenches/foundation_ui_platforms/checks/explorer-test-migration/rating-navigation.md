# Rating navigation test migration

[Issue 2510](https://github.com/ewe-studios/ewe_platform/issues/2510) tracks the separation of behavior and renderer checks.
The [Rating story](../../stories/12-rating/STORY.md) describes editable and read-only examples.
The [original desktop test](https://github.com/ewe-studios/ewe_platform/blob/1e1d82a6cea385caf8a1ebfcafbeb9f8d41b9366/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/desktop_review_layout.rs#L32-L52) combines star behavior with panel dimensions.

## Assertion map

The [acceptance specification](../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/rating/navigation/spec.rs) runs each case with a fresh fixture.
It registers six cases in Local mode and six in in-process Server mode.
The [renderer check](../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/rating_simulated_desktop.rs) runs both modes.

| Original observation | Replacement | Expected observation |
| --- | --- | --- |
| The editable and locked final stars fit at 1320 and 640 pixels. | `both_final_stars_stay_inside_the_panel` | Both named bounds stay inside the horizontal bounds of the panel at both widths. The height is 760 pixels. |
| The editable fifth star is checked after a pointer click. | `clicking_the_editable_fifth_star_selects_five` | The fifth star changes from clear to checked. |
| Focus fails on the locked fifth star. | `the_locked_fifth_star_refuses_focus` | The focus attempt returns false. |
| The locked third star is checked after a click on the locked fifth star. | `clicking_the_locked_fifth_star_preserves_three` | The third star remains checked. The fifth stays clear. |
| The editable fourth star receives focus. Right moves focus to the editable fifth star. | `right_moves_focus_from_the_fourth_to_the_fifth_star` | The setup focuses the fourth star. The fifth star has focus after Right. |
| Enter leaves the editable fifth star checked after Right moves focus to it. | `enter_keeps_the_fifth_star_selected_after_right` | The fifth star stays checked after Enter. |
| Additional Enter transition | `enter_on_the_fifth_star_selects_five` | The focused fifth star changes from clear to checked when four is selected before Enter. |

Each fixture resizes to 1320 pixels and then to 640 pixels, as in the original test.
For later actions, the Given steps repeat the earlier inputs in their original order.
The original Enter sequence keeps the selected fifth star in focus after Right.
For the additional Enter case, setup selects four and focuses five after it repeats Right.
This setup makes the Enter result observable as a change in the displayed rating.

## Story evidence

The [base feature](../../stories/12-rating/features/01-base.md) selects the fourth star from two.
The [gallery feature](../../stories/12-rating/features/03-story.md) clicks the fourth star of a read-only rating at two.
This migration uses the desktop review fixture. It clicks the fifth star of an editable rating at two and a locked rating at three.
The [styled feature](../../stories/12-rating/features/02-styled-component.md) checks the appearance of selected and clear stars.
The renderer test checks horizontal fit.

The [live Rating specification](../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/rating/spec.rs) covers the shared value, color, filled-star click, size and change count.
[Issue 2509](https://github.com/ewe-studios/ewe_platform/issues/2509) remains open for the Rating example and its change count.
The navigation cases observe selection and focus through the simulated desktop.
Live desktop, signed Server, browser, Apple mobile, Android, and Kit visual evidence need separate checks.

## Controlled observations

| Case | Controlled observation | Expected failure |
| --- | --- | --- |
| Editable click | Report the fifth star as clear after the click. | The editable fifth-star selection check fails. |
| Locked focus | Report success for the locked focus attempt. | The focus refusal check fails. |
| Locked click | Report the third star as clear after the click. | The preserved rating check fails. |
| Right | Report focus on the fourth star after Right. | The fifth-star focus check fails. |
| Enter after Right | Report the fifth star as clear after Enter. | The retained selection check fails. |
| Enter from four | Omit Enter while the fifth star is clear. | The fifth-star selection check fails. |
| Renderer containment | Move a final star's observed bound beyond the panel. | The panel containment check fails. |
