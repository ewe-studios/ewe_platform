# offscreen_trial

Worktree: .worktrees/foundation_ui

Workbench: foundation_ui_platforms

## Assignment

Mac. Check if the existing pinned Kit build supports a temporary offscreen frame and input proof without an active window. No product edits.

## 1 · blocked

Pinned GPUI 0.3.0 provides test-support HeadlessAppContext, Metal screenshot capture and synthetic input. Cached Kit story artifacts fail metadata compatibility with the test-support core. Rust 1.100.0 reads the Kit artifacts, but its compatible core lacks HeadlessAppContext. No Carousel frame or input ran. A matching test-support build is required.

Evidence: .artefacts/kit-spec-review/offscreen-trial/alternate-+1.100.0.log
