# Historical Foundation Explorer results

The compact baseline used simulated desktop windows and the macOS Metal renderer.
The simulated windows measured 1320 × 1000 and 640 × 760 logical points, with two pixels per point.
See the [detail shell verification](../../checks/desktop-detail-shell/progress.md), [desktop corrections](corrections-2026-12-15/README.md) and [reference follow-up results](reference-followup/README.md).

## Findings from the compact baseline

- The compact shell keeps the heading fixed and opens Input with its selected rail row visible.
- Calendar shows three inline reference examples and the travel example below. [Month and year navigation parity remains open](https://github.com/ewe-studios/ewe_platform/issues/2435).
- Rating, Pagination and GridLayout clip content at 640 points. [Issue 2445](https://github.com/ewe-studios/ewe_platform/issues/2445)
- EditorDiff puts before and after lines together without a visual gutter. [Issue 2446](https://github.com/ewe-studios/ewe_platform/issues/2446)
- Disabled and enabled Button samples have similar visual weight. [Issue 2450](https://github.com/ewe-studios/ewe_platform/issues/2450)
- Story detail return labels differ among families. [Issue 2451](https://github.com/ewe-studios/ewe_platform/issues/2451)
- The Badge pin obscures part of its attached text. [Issue 2452](https://github.com/ewe-studios/ewe_platform/issues/2452)

## Product revision and test results

The signed product change is [428342b6c0b55fe3a073c70ad04f61d7e0e057c5](https://github.com/ewe-studios/ewe_platform/commit/428342b6c0b55fe3a073c70ad04f61d7e0e057c5).
The temporary diagnostic binary has Secure Hash Algorithm 256-bit (SHA-256) digest `45491f61832fbfdb2b4c589e401da40d4d86dca55dac9253400fae59ecbf494c`.
The product tests pass 67 desktop headless and 44 integration cases, with zero ignored.

## Browser gallery and native hosts

The Server mode gallery ran in Chromium on macOS at widths of 1320 and 390 pixels in both themes.
The checkbox group showed Notes selected and displayed a mixed state.
The gallery used three columns on desktop and one on phone. Both widths fit without horizontal scrolling.
The browser restored scroll position and keyboard focus after opening a detail or related story and returning.
The macOS Local host mounted all six previews in one column.
Android Server opened the interactive catalog with a source build of the platform library.
Native adaptive layout, focus, scroll and remaining platform checks were open at the time of the review.

## Language case on iOS and Android

The generated iPhone Server host opened the file menu with a translated command.
The photo count used French. The file names remained `File` and `Archive`.
The Android Server host displayed the language case with native Material controls.
It opened the file menu once. The refreshed entry read `Archive`, and the selected photo remained 2.
See the [language evidence](../../stories/01-read-in-my-language/evidence.md) for the command, refresh and return steps.
