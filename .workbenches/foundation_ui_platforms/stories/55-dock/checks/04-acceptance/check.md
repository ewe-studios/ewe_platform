# Dock gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dock_story.rs)

Compare the full page with each Kit image. Dock uses one workspace.

- [View 1](../../../../design/explorer-review/reference/light/25-dock.jpg)

## Desktop verification

Use the [visual checks](visuals.md) and the Dock specification (`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/dock/spec.rs`).
Run the 19 scenarios in file order in each mode. Each case uses a fresh fixture.
Run one desktop case at a time. Keep its window in front during pointer actions.
The driver uses Swift on macOS, xdotool on Linux and PowerShell on Windows.
The desktop needs permission to send pointer events.
Check the seven exact titles and bodies. Reject duplicate panels, wrong active tabs and layout changes during a locked drag.
Compare the image at its original size. Check requested sizes in a wide window separately.
The observer needs named group bounds, divider bounds, icons and active bodies. Missing observations fail the case.
Keep visual verification open until the [remaining evidence](visuals.md#remaining-visual-evidence) is available.

Run the [manual paint checks](visuals.md#manual-paint-checks-for-both-desktop-modes) after the divider and edge cases.
Record both modes. A missing divider element alone cannot prove that its painted line disappeared.
