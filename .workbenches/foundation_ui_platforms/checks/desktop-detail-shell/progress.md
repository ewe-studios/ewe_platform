# Desktop component detail shell

The [approved detail plan](../../stories/04-navigate/plans/01-outcome-explorer.md#desktop-component-details) keeps the Components and Stories galleries.

The first headless run failed all three new checks for the expected reasons.
The wide search and fixed description were absent. The wide rail search could not receive focus.

The native detail shell adds a separate component search and shows the current component in the list.
The heading stays outside the example viewport. The rail has its own viewport.
The desktop detail keeps the catalog tabs and hides the gallery heading and introductory text.
The rail reveals the selected component if its row starts below the fold.
A narrow window hides the rail and moves focus from it to Back.
Back restores the gallery's separate search, scroll position and focus.

## Verification

Run Component Explorer's `desktop_headless` target with `desktop-headless-acceptance`.
The shell tests use the `detail_shell::` filter. Each test runs in Local and signed Server modes.
The Calendar tests use the same named vertical viewport.

All three shell tests pass in both modes. They check independent wheel movement and the fixed heading.
They also check rail selection, saved gallery search and focus, resize, and access to Stories.
The final macOS regression passes 67 headless tests and 44 integration tests, with none ignored.
The Calendar wheel tests keep each axis independent. See `desktop-shell-compact-full.log` in the evidence directory below.
No Foundation window opens for these checks.

## Rendered evidence

The temporary pixel diagnostic paints the Explorer with the pinned Metal renderer and a simulated window.
The diagnostic creates no native window. Its source and dependency changes stay outside the delivery.

The captures use 1320 by 1000 and 640 by 760 point viewports.
Each image has two pixels per point.
The [wide Calendar capture](/Volumes/MacMaster/ewe-artefacts/ui-component-coverage/detail-shell/pixels-final-light/1320x1000-light/components/Calendar.png) shows the compact heading and retained catalog tabs.
The [wide Input capture](/Volumes/MacMaster/ewe-artefacts/ui-component-coverage/detail-shell/pixels-final-light/1320x1000-light/components/Input.png) shows the selected rail row in view. See [issue 2449](https://github.com/ewe-studios/ewe_platform/issues/2449).
The [narrow Calendar capture](/Volumes/MacMaster/ewe-artefacts/ui-component-coverage/detail-shell/pixels-final-light/640x760-light/components/Calendar.png) shows the centered Back button and full-width detail.
The light sweep covers all 84 component panels and 28 workflow routes at both widths.
Each width also records both galleries, open Share, and two lower Calendar views.
The dark sweep records five panels and three workflows at both widths, with the same additional states.
The [image index](/Volumes/MacMaster/ewe-artefacts/ui-component-coverage/detail-shell/raster-final-images.tsv) verifies all 260 images and gives their dimensions and checksums.
The [render and test records](/Volumes/MacMaster/ewe-artefacts/ui-component-coverage/detail-shell) also include the source and diagnostic binary digests.
