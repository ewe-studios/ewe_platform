# Kbd gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/kbd_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/38-kbd.jpg)

Use the [measured comparison](visuals.md) for all three sections.
Run the [four gallery scenarios and nine focused checks](../../../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/kbd/spec.rs) in both desktop fixtures.
Use English, light appearance and default text scale. Repeat at the reference width for absolute row geometry.
On Linux and Windows read Shift+Win+P, Ctrl+Win+T, Win+-, Win++, Esc, Backspace, / and Enter.
Repeat the first two and last in Outlined. Keep Label unchanged.
Record failures separately from missing measurements. A test listing does not verify a rendering.

## Painted symbols

Use Python 3 and ImageMagick 7 on the Mac.
Follow the [capture and manual steps](visuals.md#mac-procedure-for-local-and-signed-server).
From this directory, supply the actual window file for each mode.

```sh
python3 -B check_ink.py "$LOCAL_KBD_CAPTURE"
python3 -B check_ink.py "$SIGNED_KBD_CAPTURE"
```

The [checker](check_ink.py) uses the original Kit image as its reference.
It requires 85 percent overlap for each separate span of ink.
It allows extra ink up to 15 percent of the reference ink per hint.
These comparison tolerances allow small rendering differences. They do not change the measured dimensions.
The checker also verifies the minus and both plus strokes independently.
Expect 15 hints, zero problems and exit code zero for each mode.
A missing file, wrong image size or failed comparison leaves the check open.
