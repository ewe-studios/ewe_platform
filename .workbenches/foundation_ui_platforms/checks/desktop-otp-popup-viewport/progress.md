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

Viewport row retention is verified. The application still needs an event for loading the next virtual range from viewport input.
