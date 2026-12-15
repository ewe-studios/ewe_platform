# Avatar test migration

[Avatar](../../stories/99-avatar/STORY.md) defines portrait priority and fallback.
[AvatarGroup](../../stories/119-avatar-group/STORY.md) defines the member limit and overflow indicators.
The [shared scenarios](../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/avatar/spec.rs) use fresh data for each case.
The [renderer checks](../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/avatar_simulated_desktop.rs) retain measurements and image evidence.

| Original `avatar_review.rs` test | Acceptance replacement | Renderer evidence |
| --- | --- | --- |
| `remove_and_restore_the_portrait_without_changing_the_other_examples` | Read the initial portrait, initials and accessible image names. Click Remove and check both other examples. Go back and check the initials and card focus. Reopen Avatar, restore with Enter, and check focus. Reset a removed portrait separately. | Check the three image roles and names. Read the initial file name and the absent source after removal. Resolve the unnamed image. Return to the detail, restore with Enter, and compare the source. Remove and reset again to compare the source. |
| `groups_limit_members_and_keep_their_overflow_indicators_separate` | Read the first three and first five members. Enable and disable overflow separately. Compare the default ellipsis, the initials count and the limited group ellipsis. | Resolve each visible member. Check that the first hidden member in each group has no bounds. Check that each optional indicator has no bounds before and after the toggle sequence. |
| `toolbar_resizes_each_example_except_the_two_custom_portraits` | Start at Medium. Select Extra Small, Small, Large and Medium separately. Reset from Large and check Medium. | Measure eight standard examples at 16, 24, 48 and 80 pixels. Resolve the two custom images and measure each at 100 pixels after every choice. |

## Setup and scope

The desktop fixture starts with overflow off. The limited group always shows its own ellipsis.
The named portrait, the unnamed portrait and the separate initials example have independent observations.
The fixture runs the real application on a simulated window. The Server case uses the in-process service.
Live signed Server, native device and browser evidence remain pending.
Border, corner radius, visual comparison and reading direction remain separate from this migration.

## Mac verification

Use the Mac with an Apple Silicon processor and the configured target and cache.

```sh
export CARGO_HOME=/Volumes/MacSSD/worktrees/foundation_ui/cache
cargo test --locked -p component_explorer --test desktop_headless --features desktop-headless-acceptance avatar
```

The clean run passed all 29 cases in 166 seconds. Discovery listed 13 Local, 13 in-process Server and three renderer cases.
Discovery listed no tests under the former `avatar_review` module.

After the clean run, the keyboard scenario restored the original Back and reopen setup.
Both updated delivery cases passed with the filter `enter_restores_the_portrait_and_keeps_focus`.

The controlled wrong-observation run failed all 29 cases at the intended assertions.
The acceptance cases rejected wrong portrait, initials, focus, image labels, group membership, overflow and size selection.
The renderer cases rejected a wrong image source, unexpected bounds for a hidden member and a wrong measured width.
The two updated keyboard cases also rejected the wrong focus observation.
The tests used clean source copies after probe compilation. The temporary copies and logs were removed.
