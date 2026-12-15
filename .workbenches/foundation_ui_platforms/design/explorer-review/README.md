# Explorer desktop capture review

[Open the comparison index](overview.html) · [Compare dark captures](overview.html#dark) · [Image checksums](images.tsv) · [Desktop corrections](corrections-2026-12-15/README.md) · [Reference follow-up captures](reference-followup/overview.html)

Open the local Hypertext Markup Language (HTML) file in a browser to compare captures. Search by component name, then select a thumbnail to open the original image. The index uses files in this directory and needs no server.

## Capture sets

| Set | Coverage | Source |
| --- | --- | --- |
| [GPUI Kit light reference](reference/light/) | 84 panel captures and 41 continuation pages | [Reference revision](https://github.com/longbridge/gpui-kit/tree/18cbaf6b64be0cc9d06115526bec6abb172bd21d). Three panels marked visual only require a build with debug assertions off in GPUI. See [issue 2441](https://github.com/ewe-studios/ewe_platform/issues/2441). |
| [GPUI Kit dark reference](reference/dark/) | 12 panel captures and one open Dialog state | Same reference revision. |
| [Compact baseline light](foundation/) | 84 components and 28 workflows at each of two widths, plus alternate states and galleries | [Detail shell verification](../../checks/desktop-detail-shell/progress.md#verification). |
| [Compact baseline dark](overview.html#dark) | 13 representative captures at each of two widths | Same Foundation capture binary as the light set. |
| [Reference follow-up](reference-followup/README.md) | Eight panels and the quantity correction workflow at two widths and in both themes, with alternate states | [Signed product revision](https://github.com/ewe-studios/ewe_platform/commit/3bea8267d2e829559577bf4d439cbbc5d24c9d9d) |
| [Plan baselines](baseline/) | Prior Foundation Calendar at both widths and the original reference captures used in the plan | [Approved Explorer task brief](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/plans/01-outcome-explorer.md). |

The compact baseline Foundation captures use simulated desktop windows and the macOS Metal renderer. The 1320 × 1000 and 640 × 760 dimensions are logical points, with two pixels per point.

## Findings from the compact baseline

- The compact shell keeps the heading fixed and opens Input with its selected rail row visible.
- Calendar shows three inline reference examples and the travel example below. [Month and year navigation parity remains open](https://github.com/ewe-studios/ewe_platform/issues/2435).
- Rating, Pagination and GridLayout clip content at 640 points. [Issue 2445](https://github.com/ewe-studios/ewe_platform/issues/2445)
- EditorDiff puts before and after lines together without a visual gutter. [Issue 2446](https://github.com/ewe-studios/ewe_platform/issues/2446)
- Disabled and enabled Button samples have similar visual weight. [Issue 2450](https://github.com/ewe-studios/ewe_platform/issues/2450)
- Story detail return labels differ among families. [Issue 2451](https://github.com/ewe-studios/ewe_platform/issues/2451)
- The Badge pin obscures part of its attached text. [Issue 2452](https://github.com/ewe-studios/ewe_platform/issues/2452)

## Foundation record

The signed product change is [428342b6c0b55fe3a073c70ad04f61d7e0e057c5](https://github.com/ewe-studios/ewe_platform/commit/428342b6c0b55fe3a073c70ad04f61d7e0e057c5).
The temporary diagnostic binary has Secure Hash Algorithm 256-bit (SHA-256) digest `45491f61832fbfdb2b4c589e401da40d4d86dca55dac9253400fae59ecbf494c`.
The product tests pass 67 desktop headless and 44 integration cases, with zero ignored.
