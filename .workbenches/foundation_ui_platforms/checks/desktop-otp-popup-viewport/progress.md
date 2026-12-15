# Desktop verification codes, popups, and viewport results

The first verification-code regression fails because the desktop has no digit-entry policy.
The native action test passes after the field submits on completion.

The first popup regression fails because the public popup cannot resolve a named trigger.
The desktop host now passes the measured trigger bounds to the existing overlay positioner.

[Verification-code issue #2358](https://github.com/ewe-studios/ewe_platform/issues/2358) · [Popup issue #2357](https://github.com/ewe-studios/ewe_platform/issues/2357) · [Viewport issue #2356](https://github.com/ewe-studios/ewe_platform/issues/2356)

The simulated desktop suite passes 46 checks on macOS.
It sends six key events and confirms one code submission without Enter.
It measures the popup above a trigger at the bottom edge.
The first conversation test fails because the host does not track its viewport.
After the fix, the same named row keeps its pixel position when a prior row enters the view.

The full simulated desktop command passes 119 checks each on macOS and Dark Tower Linux.
Desktop Language passes 46, Desktop Visual Components passes 34, and Native Integration passes 39.
No tests are ignored. Linux verifies all 53 tested source files against the archive manifest.
Cargo refreshes the sparse registry index after checking the pinned dependency archives.

## Virtual collection and remote actions

The first acceptance build cannot resolve the virtual viewport action on a desktop node.
The updated macOS desktop language target passes all 50 tests without ignored tests.
A simulated wheel loads distant rows and returns to the selected row.
The updated range preserves a five-pixel wheel offset and applies the configured row limit.
A named reveal moves the viewport to its request. A disabled list has no active viewport or selection action.

The server test sends native action frames through an in-process dispatcher.
The server accepts the typed draft, opens and cancels the named dialog, and returns focus to the opener.
It also replaces a named collection row and keeps a popup above a trigger near the bottom edge.

## Joint desktop acceptance

macOS and Dark Tower Linux each pass all 132 headless desktop checks.
Desktop Language passes 50, Desktop Visual Components passes 43, and Native Integration passes 39.
No tests are ignored. The Dark Tower fixture verifies the 90 source paths against the archive manifest.
The source archive digest is `43110b486a8692940693ac34ffdb919e09a407a7785b5e6edc512762926b221b`.

The public component suite passes 41 tests. The wire suite passes 104 tests.
The wire check covers the native viewport event gate and generated bindings.

## Windows retry

The scoped Windows workflow stopped in its [Plan job](https://github.com/ewe-studios/ewe_platform/actions/runs/49350575021/job/151870441201).
Locked Cargo metadata rejected the Explorer web lock after the shared `libm` dependency changed.
The existing [lockfile issue #2318](https://github.com/ewe-studios/ewe_platform/issues/2318) tracks the blocker.
Signed revision `4a6f8b65eb4e92bf8dea7b438d80a6baf2fd3ff4` repairs that lock.
The [package-scoped retry](https://github.com/ewe-studios/ewe_platform/actions/runs/49353516204) is in progress.
