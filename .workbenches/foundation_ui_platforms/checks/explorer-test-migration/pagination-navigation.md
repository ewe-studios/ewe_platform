# Pagination navigation test migration

[Issue 2510](https://github.com/ewe-studios/ewe_platform/issues/2510) tracks the separation of user outcomes from renderer geometry.
[Story 14](../../stories/14-pagination/STORY.md) covers navigation through numbered result pages.

The [navigation specification][navigation] replaces the user observations from `desktop_review_pagination_keeps_next_visible_and_operable`.
The [renderer test][renderer] retains containment of both Next controls.

| Original assertion | Replacement observation |
| --- | --- |
| At widths 1320 and 640, both Next controls fit horizontally within the panel. | `pagination_next_controls_fit_inside_the_panel` checks both left and right edges at each width in both modes. The height stays 760. |
| A pointer click on editable Next shows exactly `Page 2 of 50`. | `clicking_next_shows_page_two` checks the full summary after a click on Next. |
| The locked Next control refuses focus after that click. | `locked_next_refuses_focus` clicks Next in its setup and checks that the focus attempt returns false. |
| Editable Next accepts focus. Enter then shows exactly `Page 3 of 50`. | `enter_on_next_shows_page_three` reproduces the click and locked focus attempt in its setup. It checks editable focus before Enter and the full summary after Enter. |

Each of the three acceptance scenarios opens a fresh panel in Local and in-process Server modes.
Each panel resizes to 1320 and then 640 pixels before the navigation steps.
The [simulated desktop driver][driver] observes input through the existing named controls.

## Story coverage

The migrated cases cover the old desktop review's Next actions and focus checks.
The [gallery feature](../../stories/14-pagination/features/03-story.md) also specifies numbered page choice, Previous, compact navigation and an independent disabled example.
The [live desktop specification][live] keeps its separate Local and signed Server scenarios and accepted change counts.
The [owned outcome migration](owned-outcomes.md) keeps the named frame action and reset checks from the [original panel tests][owned].

[Issue 2509](https://github.com/ewe-studios/ewe_platform/issues/2509) still tracks differences in the Explorer examples.
The [desktop review findings](../desktop-pagination-review/learnings.md) record the independent disabled example at page four of ten.
The new focus check verifies that locked Next refuses focus and leaves the independent page and change-count checks to the gallery specification.

## Verification

The scoped Rust format check passes on the Mac.
The desktop target expects six acceptance cases and one renderer case, which exercises both modes.
Runtime verification and retirement of the old case belong to the combined layout check.

| Observation | Controlled change | Expected failure |
| --- | --- | --- |
| Click summary | Return `Page 1 of 50` from the click observation. | The page two assertion fails in both modes. The later setups also fail. |
| Locked Next focus | Report that locked Next accepts focus. | The locked focus check fails in both modes, including the Enter setup. |
| Editable Next focus | Report that editable Next refuses focus. | The Enter setup fails in both modes. |
| Enter summary | Return `Page 2 of 50` from the Enter observation. | The page three assertion fails in both modes. |
| Horizontal containment | Place the observed right edge beyond the panel. | The renderer containment check fails. |

Live desktop, signed Server, browser, Apple mobile, Android and Kit visual verification require separate evidence.

[navigation]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/pagination/navigation/spec.rs
[driver]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/pagination/navigation/infra/drivers/desktop.rs
[renderer]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/pagination_simulated_desktop.rs
[live]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/pagination/spec.rs
[owned]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/owned_outcomes.rs
