# Check Vertical Carousel without a desktop window

Run this check on an Apple silicon Mac with Xcode, its Metal compiler, and Rust 1.100.0.
Use the assigned worktree and its configured Cargo storage.
Use Kit revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`. See the [pinned source](../../source-map.md).
The commands use the cached packages in Kit's lockfile.

From the Foundation worktree root, copy the pinned source to a private directory.
The example below uses the pinned preview from the Kit review.

```sh
check="$PWD/.workbenches/foundation_ui_platforms/checks/kit-headless"
preview="$PWD/.artefacts/kit-spec-review/kit-only/preview"
proof="$PWD/.artefacts/kit-spec-review/kit-headless-replay"
mkdir -p "$proof/checkout" "$proof/tmp"
rsync -a --exclude=.git --exclude=target "$preview/" "$proof/checkout/"
ln -s "$PWD/target" "$proof/checkout/target"
cp "$check/run.zsh" "$proof/"
zsh "$proof/run.zsh" kit > "$proof/kit.log" 2>&1
patch -d "$proof/checkout" -p1 < "$check/vertical-state.patch"
patch -d "$proof/checkout" -p1 < "$check/vertical-geometry.patch"
mkdir -p "$proof/checkout/crates/story/examples"
cp "$check/vertical_headless.rs" "$proof/checkout/crates/story/examples/"
zsh "$proof/run.zsh" vertical > "$proof/vertical.log" 2>&1
```

The patches expose selection and viewport bounds for the check.
The example mounts the pinned Carousel story in the Kit root.
It uses the real Metal renderer and dispatches input within a test window.
This setup excludes the surrounding gallery navigation and gallery scroll container.

## Expected results

| Input | Selected card | Metal image |
| --- | --- | --- |
| Initial state | 1 | Cards 1 and 2 |
| Click projected Next | 1 | The same cards and no change at the click point |
| Tab to Vertical | 1 | A focus ring around both cards |
| Down | 2 | Cards 2 and 3 |
| Right | 2 | The same cards and ring |
| Up | 1 | Cards 1 and 2 with the ring |

The Mac run passed all inputs and saved six images.
The viewport measures 256 by 192 points. The projected Next center is 32 points below its bottom.
Tab changes 14,352 pixels in the sampled viewport border band.
The focus ring follows the outer viewport edge around both cards.
The projected click matches the initial crop. Right matches Down. Up matches Tab.
The [six Metal captures](vertical-frames.png) show the same order as the table.
Read the top row from left to right and then the bottom row.

Kit also passes 495 simulated integration cases and one simulated profile workflow.
The Metal rendering harness reports 17 checks and prints 20 pass lines with presentation variants.
Four Metal driver checks pass.
These suites cover component families such as input, menus, overlays, collections, date selection, and tables.

The first Carousel run used layout coordinates relative to the viewport.
These coordinates gave an invalid click target and caused the focus pixel assertion to fail.
The geometry accessor now uses the window coordinates of the scroll track.

Keep the logs and images with the run. Remove only the private replay directory when these files are no longer needed.
