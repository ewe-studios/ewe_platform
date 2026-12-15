# Badge test migration

[Story 100](../../stories/100-badge/STORY.md) defines the unread count, display limit and dot outcomes.
The [shared specification](../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/badge/spec.rs) uses fresh data for each scenario.
The [renderer tests](../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/badge_simulated_desktop.rs) retain desktop geometry, accessibility tree and paint contracts.

| Original `badge_review.rs` test | Acceptance replacement | Renderer evidence |
| --- | --- | --- |
| `inbox_keeps_the_actual_count_and_the_dot_stays_numberless` | Read 3. Press Enter to show 99+ and name 103. Keep keyboard focus. Click to restore 3. Activate Inbox directly and reset separately. Keep the numberless Available dot. | Check each accessibility name once throughout the original action sequence. |
| `icons_and_portraits_compare_small_and_capped_counts_in_order` | Compare 3 and 99+ on icons and portraits in separate scenarios. Read the exact notifications and message descriptions. | Compare left-to-right order and top alignment. Check each accessibility name once. |
| `status_icons_and_nested_badges_keep_each_description` | Read Verified and Favorite. Read each nested count, dot, icon and description. Read the count and dot in the Color examples. | Check each original icon bound and each accessibility name once. |
| `size_changes_keep_the_two_indicators_apart_and_preserve_colors` | Check the default Medium selection. Select Extra Small, Small, Large and Medium in separate scenarios. | Check each size, fixed dot and portrait sizes, nested separation, and twelve original paint colors. |
| `clearing_unread_messages_hides_only_the_count` | Clear the inbox. Keep Inbox, Available and Pinned. Activate the cleared inbox in a separate scenario to restore 3. | Check the hidden unread bounds and unique accessibility names after Clear and after restoring the count. |

## Setup and scope

The current Explorer fixture starts at 3. The story starts its exact-count example at 103.
For the exact-count setup, Given activates Inbox to seed 103 and verifies 99+ and its accessible description.
The Enter scenario instead checks the transition from 3 to 103 with one key activation.
The tests preserve the existing Explorer fixture and do not change product behavior.

The desktop target uses the simulated window and the real Explorer application.
Local and in-process Server fixtures register their acceptance scenarios independently.
The desktop registration uses the scoped Valtron boundary. The simulated window stays on the thread that creates it.
The Server fixture negotiates with the in-process service.
Live signed Server delivery and live desktop, browser, Apple mobile and Android results remain pending.
The paint tests retain the current desktop colors. Comparison with Kit reference images remains separate.

## Mac verification

Use the Mac with an Apple Silicon processor.
Cargo uses the configured `foundation_ui` target and cache.

```sh
export CARGO_HOME=/Volumes/MacSSD/worktrees/foundation_ui/cache
cargo test --locked -p component_explorer --test desktop_headless --features desktop-headless-acceptance badge
```

The clean run passes 39 cases. This includes 17 Local cases, 17 in-process Server cases and four Badge renderer tests.
The filter also matches the existing badge pin layout test. It passes.
Test discovery lists each delivery mode separately. It lists no case under the retired `badge_review` module.

The controlled wrong-result run selects the 38 migrated cases. Every case fails at its intended assertion.
The run changes captured counts, accessible names, visibility, focus or size selection after the scenario action.
The renderer checks reject a wrong tree label, reversed order, absent icon bounds and an incorrect paint color.
The test sources match their clean copies byte for byte after restoration. The temporary copies and log were removed.
