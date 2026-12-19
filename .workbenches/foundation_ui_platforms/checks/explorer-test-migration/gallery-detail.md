# Gallery detail check migration

## Check the responsive sidebar

Compare the [approved desktop prototype](../../design/gallery/desktop-review-proposal.html) with the Components overview.
Use the [desktop preview](../../design/gallery/desktop-review-proposal.png) for the wide layout.
Use the [navigation tests](../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/gallery_navigation.rs) to check the controls.
The Kit captures specify individual component examples. A component detail replaces the overview.

Run the Mac checks from the assigned worktree.

```sh
CARGO_PROFILE_DEV_CODEGEN_BACKEND=llvm cargo test --locked -p component_explorer --features desktop-headless-acceptance --test desktop_headless -- gallery_navigation gallery_detail_integration --test-threads=4
```

| Window width in points | Expected navigation |
| --- | --- |
| 1,320 and 841 | The header shows Foundation. The sidebar stays open. The menu stays hidden. |
| 840, 728 and 640 | The header shows the menu. The sidebar opens over the page. |
| 840 to 841 and back | The sidebar returns to its closed state in the narrow window. |

1. Search for Button. Open the menu and select Button.
2. Return to Components. Check that the query and the filtered cards remain.
3. Open the menu again. Click outside the sidebar. Check that the underlying page stays in place.
4. Repeat with Escape. Check that the menu regains focus.
5. Select Stories. Open the menu and choose All categories. Check that Stories stays active.

Local and in-process Server tests use the same inputs. These checks do not test a remote window.
[Issue 2662](https://github.com/ewe-studios/ewe_platform/issues/2662) records the earlier failure at 841 points.

## Original checks

[Issue 2510][issue] tracks these three [original desktop tests][original].
The [Explorer plan][plan] owns these catalog and detail workflows.
The [Button][button], [Calendar][calendar] and [Input][input] gallery features identify the panels that the workflow opens.
The [Shell story][shell] owns the separate market price example.

The [shared specification][spec] creates a fresh fixture for each scenario.
The [desktop registration][registration] defines 12 Local cases and 12 in-process Server cases.
The [desktop driver][driver] sends the original input and reads the resulting state.
The [layout checks][renderer] run three renderer tests in both modes.

## Original assertions and actions

The table maps 44 explicit assertions, including the named Enter assertion in the original open helper.
It also maps all 13 required bounds lookups.
Earlier actions from each test run in Given. Each shared When sends one input.

| Original lines | Expected result | Replacement |
| --- | --- | --- |
| [7–9][old-open] | Every named activation can focus the target and send Enter. | The driver calls `enter_named`. The [steps][dsl] require success for each setup action and activation. |
| [11–20][old-wheel] | The named scroll area has bounds. The vertical pointer wheel enters four points from its right edge, at its vertical center. | The driver keeps the coordinates, wheel direction, pointer source and redraw. A missing scroll area fails the action. |
| [27–30][old-search] | The catalog heading and introduction are initially visible. Entering “calendar” hides the Button card. | [Search the catalog][search] checks the starting state and the hidden card. |
| [31–39][old-open-calendar] and [42][old-selected-calendar] | Open Calendar with Enter. Back gains focus. The catalog heading and introduction hide. Stories and the detail search stay visible. Calendar is selected. | [Open filtered Calendar][open-calendar] checks all six observations. |
| [39–47][old-rail] | The detail search ends at or before the title starts. Calendar moves up after a wheel input of −220 pixels. The full example rectangle stays fixed. | [Scroll the wide rail][wide-rail] keeps the bounds lookups and all three comparisons. |
| [49–50][old-filter-rail] | Entering “button” in the scrolled detail rail hides the Calendar row. | [Filter the detail rail][filter-rail] applies the query after the original wheel step. |
| [51–58][old-choose-button] | Open Button with Enter. The heading reads “Button”. The Button row is selected and focused. The rail query reads “button”. | [Choose Button][choose-button] checks the heading, selection flag, query and focus. |
| [60–69][old-return-calendar] | Back restores the catalog heading, introduction and “calendar” query. Button stays hidden. Calendar is visible and its link gains focus. | [Return to the filtered catalog][return-calendar] crosses the same panel route and checks all six observations. |
| [76–92][old-compact] | At 640 by 590 points, the description ends at or before the viewport starts. A wheel input of −240 pixels moves the sample up. The title, description and viewport rectangles stay fixed. | [Scroll the compact example][compact-scroll] carries all five bounds comparisons and their lookups. |
| [93][old-compact-back] | Back still accepts Enter after the compact example scroll. | [Reach Back after wheel input][compact-back] checks the return from the original named Enter input. |
| [101–105][old-input-row] | Open Input with Enter and redraw. The full vertical extent of the selected Input row is inside the rail. | [Read the selected row bounds][input-row] keeps both vertical inequalities. |
| [106–108][old-narrow] | The rail search can take focus at the wide size. At 640 by 760 points, its bounds are absent. | [Narrow Input][narrow-input] requires wide search focus in Given and checks that the field hides. |
| [109][old-reject-search] | Focus on the hidden narrow search is rejected. | [Try focus on the hidden search][reject-search] requires rejection. |
| [110–112][old-reject-row] | Focus on the hidden Input row is rejected. Back still has focus. The detail heading is visible. | [Try focus on the hidden row][reject-row] includes the earlier failed search focus in Given. |
| [114–117][old-widen] | At 1320 by 900 points, the rail search returns. Input remains selected and the heading still reads “Input”. | [Widen Input][widen-input] checks all three observations. |
| [118–119][old-return-input] | Back returns focus to the Input link after widening. | [Return from Input][return-input] checks the catalog link focus. |
| [121–125][old-stories] | Enter on Stories shows the catalog heading, introduction and language story group. The detail search is absent. | [Open Stories][stories] starts after returning from widened Input and checks all four observations. |

Both searches use the existing desktop helper. It focuses the search field, types the query and submits it with Enter.
Visibility uses named bounds as in the original checks. Selection uses the original selected flag.
The compact Back case checks the host result for the key input. The catalog return cases also check focus and visible state.

## Controlled wrong observations

Change one captured value per run. Repeat the change in each delivery mode.

| Replacement | Temporary change |
| --- | --- |
| [Search the catalog][search] | Report Button as visible. Also check each initial masthead observation with an absent element. |
| [Open filtered Calendar][open-calendar] | Report wrong focus or reverse one visibility result. Also report Calendar as unselected. |
| [Scroll the wide rail][wide-rail] | Move the search edge past the title. Report an unchanged Calendar row position or changed example bounds in separate runs. |
| [Filter the detail rail][filter-rail] | Report Calendar as visible. |
| [Choose Button][choose-button] | Report Calendar as the heading, false selection, an empty query or focus on Back. |
| [Return to the filtered catalog][return-calendar] | Change the query to “button”, report focus on Back or reverse one visibility result. |
| [Scroll the compact example][compact-scroll] | Move the description below the viewport start. Keep the sample top unchanged or alter a fixed rectangle in separate runs. |
| [Reach Back after wheel input][compact-back] | Return input rejection for Back. |
| [Read the selected row bounds][input-row] | Put the selected row top above the rail or the bottom below the rail. |
| [Narrow Input][narrow-input] | Report the search as visible after resize. Also report rejection for the wide search focus in Given. |
| [Try focus on the hidden search][reject-search] | Return input success for the hidden search. |
| [Try focus on the hidden row][reject-row] | Return input success for the hidden row. Also report wrong focus or an absent heading. |
| [Widen Input][widen-input] | Report an absent search, false selection or the wrong heading. |
| [Return from Input][return-input] | Report focus on Back after returning. |
| [Open Stories][stories] | Report the language group as absent. Also reverse each other visibility result in a separate run. |

## Verification and limits

Rust formatting and desktop metadata compilation passed on the Mac.
The source audit matched all 44 assertions and 13 bounds lookups.
It resolved 19 pinned historical links and 25 local links.
The Mac test build uses the default profile and the assigned Cargo storage.

```sh
export CARGO_HOME=/Volumes/MacSSD/worktrees/foundation_ui/cache
cargo test --locked -j 2 -p component_explorer --test desktop_headless --features desktop-headless-acceptance --no-run
```

The combined Messages, Gallery detail and owned workflow run uses exact test names.
The build adds 142 owned frame checks, 48 simulated desktop outcome checks and 10 integration checks.

| Run | Result | Elapsed test seconds |
| --- | --- | --- |
| Before retirement | All 11 originals and 200 replacements pass. Discovery lists 2,915 tests. | 98.51 |
| Changed observations | All 352 runs fail at their expected assertion lines. | 211.89 |
| After retirement | All 200 replacements pass. Discovery lists 2,904 tests and drops only the 11 originals. | 97.35 |

The runner restores the temporary edits byte for byte before retirement and the final build.
Scoped Rust formatting, Git whitespace and coverage checks for all 118 stories pass.

All three originals, 24 shared registrations and three renderer registrations pass.
The changed results produce 90 expected failures.
Both delivery modes detect changes to captured bounds, visibility, focus, selection, text, and input results.
Signed Server, physical keyboard and pointer input, screen reader, browser, Apple mobile, Android and Kit visual checks remain open.
The exact window dimensions, rail wheel routing and bounds comparisons are desktop renderer evidence.

[issue]: https://github.com/ewe-studios/ewe_platform/issues/2510
[original]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/detail_shell.rs
[plan]: ../../plans/component-explorer.md
[button]: ../../stories/02-button/features/03-story.md
[calendar]: ../../stories/37-calendar/features/03-story.md
[input]: ../../stories/28-input/features/03-story.md
[shell]: ../../stories/108-shell/STORY.md
[spec]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/gallery_detail/spec.rs
[dsl]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/gallery_detail/dsl.rs
[registration]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/gallery_detail/desktop.rs
[driver]: ../../../../backends/foundation_ui/examples/component_explorer/tests/infra/simulated_gallery_detail.rs
[renderer]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/gallery_detail_simulated_desktop.rs
[search]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/gallery_detail/spec.rs#L20
[open-calendar]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/gallery_detail/spec.rs#L30
[filter-rail]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/gallery_detail/spec.rs#L47
[choose-button]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/gallery_detail/spec.rs#L57
[return-calendar]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/gallery_detail/spec.rs#L72
[compact-back]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/gallery_detail/spec.rs#L92
[narrow-input]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/gallery_detail/spec.rs#L99
[reject-search]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/gallery_detail/spec.rs#L107
[reject-row]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/gallery_detail/spec.rs#L116
[widen-input]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/gallery_detail/spec.rs#L125
[return-input]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/gallery_detail/spec.rs#L139
[stories]: ../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/gallery_detail/spec.rs#L148
[wide-rail]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/gallery_detail_simulated_desktop.rs#L12
[compact-scroll]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/gallery_detail_simulated_desktop.rs#L48
[input-row]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/gallery_detail_simulated_desktop.rs#L86
[old-open]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/detail_shell.rs#L7-L9
[old-wheel]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/detail_shell.rs#L11-L20
[old-search]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/detail_shell.rs#L27-L30
[old-open-calendar]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/detail_shell.rs#L31-L39
[old-selected-calendar]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/detail_shell.rs#L42
[old-rail]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/detail_shell.rs#L39-L47
[old-filter-rail]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/detail_shell.rs#L49-L50
[old-choose-button]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/detail_shell.rs#L51-L58
[old-return-calendar]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/detail_shell.rs#L60-L69
[old-compact]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/detail_shell.rs#L76-L92
[old-compact-back]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/detail_shell.rs#L93
[old-input-row]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/detail_shell.rs#L101-L105
[old-narrow]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/detail_shell.rs#L106-L108
[old-reject-search]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/detail_shell.rs#L109
[old-reject-row]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/detail_shell.rs#L110-L112
[old-widen]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/detail_shell.rs#L114-L117
[old-return-input]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/detail_shell.rs#L118-L119
[old-stories]: https://github.com/ewe-studios/ewe_platform/blob/e96eed71df896502fa94e3883aae6c65c0e8c6ee/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/detail_shell.rs#L121-L125
