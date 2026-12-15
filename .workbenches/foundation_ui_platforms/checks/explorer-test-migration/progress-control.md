# Progress test migration

[Story 86](../../stories/86-progress/STORY.md) describes upload progress.
The [shared specification](../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/progress/spec.rs) gives each scenario a fresh Explorer.
The [desktop registrations](../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/progress/desktop.rs) run each scenario in Local and in-process Server modes.
The [renderer check](../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/progress_simulated_desktop.rs) measures the final width of the circle in both modes.
A tick is one advance of the simulated animation clock. This record gives time in milliseconds (ms).

| Former test | Acceptance scenarios | Renderer check |
| --- | --- | --- |
| `presets_share_one_value_across_preview_and_detail` | The gallery starts at 25 percent (25%). The detail keeps the gallery's 75% value and shows the upload label, transferred amount, and analysis label. Each of the four presets updates both displays. Only the chosen preset is selected. The gallery circle keeps 100% after return. | |
| `loading_keeps_the_upload_value_and_hides_the_analysis_percentage` | Click Loading with the pointer. The upload keeps 25%. The bar reports calculation and the circle reports preparation. The upload reaches 75% while the circle still reports preparation. Turning off Loading restores both percentages, the estimate, and the description. | |
| `circular_sizes_preserve_the_upload_and_expose_the_selection` | Medium starts selected. Enter selects each size and keeps the 25% value. The scenario checks keyboard focus on the selected size. | The ring stays 80 pixels wide for all four toolbar sizes. |
| `cancel_stops_both_displays_and_play_can_finish_again` | Start shows 60%. Cancel marks both displays. Play starts at 0%. One 15 ms tick shows 2%. After cancellation, 30 ms leaves both displays cancelled. A new play reaches 100% after fifty 15 ms ticks. Reset during play restores Sample upload and keeps it after 30 ms. | |

## Setup and scope

The desktop fixture uses a simulated window with the real Explorer application.
The Server fixture negotiates with the in-process service. Live signed Server delivery and device checks remain pending.

## Mac verification

Use the configured `foundation_ui` target and package cache.

```sh
export CARGO_HOME=/Volumes/MacSSD/worktrees/foundation_ui/cache
cargo test --locked -p component_explorer --test desktop_headless --features desktop-headless-acceptance -- \
  progress:: progress_integration::
```

The clean Mac run passes 41 tests. It includes 20 Local scenarios, 20 in-process Server scenarios, and one renderer check.
The renderer check runs in both modes. Test discovery lists both delivery modes separately.

The controlled run changes captured results after each scenario action. It also changes the expected width from 80 to 81 pixels.
All 41 tests fail at their intended assertions. After the controlled build, the test sources match the clean copies byte for byte.
The temporary binaries and logs were removed after verification.
