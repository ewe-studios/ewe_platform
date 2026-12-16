# Desktop Image review

## 15 December 2026

[Issue 2435](https://github.com/ewe-studios/ewe_platform/issues/2435) tracks the [Image checklist](../explorer-coverage/06-visuals.md#image).
The shared macOS run uses the working copy based on `b6f92fda5`.
The [original Image tests](https://github.com/ewe-studios/ewe_platform/blob/a543cfb5ca5946c8a94f26e98718448fc74cc376/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/image_review.rs) ran without a visible window.
Each test used Local mode and an in-process Server service. The vector example uses Scalable Vector Graphics (SVG).
The [historical host fixture](https://github.com/ewe-studios/ewe_platform/blob/b6f92fda5bf0a5c7775d44ed5abaa9b2011a54f9/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/mod.rs#L46) builds the local service.

| Test | First run | Verification |
| --- | --- | --- |
| `vector_example_centers_the_bundled_image_inside_the_detail` | Missing Remote SVG heading | Pass |
| `failed_chart_retains_its_description_across_pointer_and_keyboard_navigation` | Pass | Pass |
| `named_image_preview_carries_its_state_through_detail_and_back` | Separate regression | Pass |
| `components_back_restores_the_scrolled_image_arrow_and_filter` | Separate regression | Pass |
| `image_detail_browses_past_an_unavailable_second_image` | Separate regression | Pass |

The [visual sample test](https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/sample_routes.rs#L59) also passes.
The [workflow integration test](../../../../backends/foundation_ui/examples/component_explorer/tests/integration/experience.rs#L36) passes for the three visual routes.
These checks cover different paths. The workflow uses its own description and navigation state.

The vector test checks the SVG file path, accessible name, heading order and placement.
It checks a 96-point square inside a 180-point-high frame at 1320 × 1000 and 640 × 760 points.
The frame measures 480 points across in the wide layout. It stays inside the scroll area at both widths.

The chart test checks the position, picture source, full description and accessible names after each action.
Pointer and keyboard input move one step. Both ends reject further movement.
The failed second image keeps its description after a visit to the third and first images.
Back restores the filter and focus. The preview keeps the failure. Retry restores the second image.
Reset restores the first image and clears the failure on the second.

The shared owner keeps the following logs in `/Volumes/MacSSD/worktrees/ui-component-coverage/artefacts/review/detail-shell/`.

- `reference-followup-next-panels-baseline.log` records the initial results.
- `reference-followup-next-panels-checkpoint.log` records the verification. The desktop run reports 16 passes. All 29 failures affect other panels. All three integration checks pass.

Use these filters in the managed desktop environment to repeat the Image checks.

```sh
cargo test --locked --profile uat -p component_explorer --features desktop-headless-acceptance --test desktop_headless -- image assigned_visual_sample_outcomes
cargo test --locked --profile uat -p component_explorer --features desktop-headless-acceptance --test integration -- a_missing_image_keeps_its_description_and_does_not_block_navigation
```

Keep the [remote source and visual checks](learnings.md) open. Linux and Windows need separate runs.

## 16 December 2026

The [Image migration record](../explorer-test-migration/image.md) maps the original checks to shared acceptance and renderer verification.
The [renderer checks](../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/image_simulated_desktop.rs) use a simulated desktop in Local and in-process Server modes.
Live signed Server, native device, browser and Kit visual evidence remain pending.
