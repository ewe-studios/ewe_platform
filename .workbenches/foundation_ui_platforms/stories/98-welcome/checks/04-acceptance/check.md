# Welcome gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/welcome_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/01-introduction.jpg)
- [View 2](../../../../design/explorer-review/reference/light/01-introduction-page2.jpg)

[Section measurements and manual checks](visuals.md)

Run the 12 cases in Local and signed Server modes. Use a fresh gallery for each case.
The desktop suite uses the Welcome route for Introduction. It checks the article directly after entry.
Compare the request for each link without opening an external application.
Record the first failing action and actual result. Keep visual review separate from execution.

## Shared sidebar evidence for issue 2817

[Base plan](../../plans/01-base.md#shared-sidebar-audit-for-issue-2817) · [Gallery plan](../../plans/03-story.md#shared-sidebar-audit-for-issue-2817) · [Combobox measurements](../../../16-combobox/checks/04-acceptance/visuals.md)

Run the shared sidebar checks from the repository root on the Mac.

```sh
cargo test --locked --profile uat -p component_explorer --features desktop-headless-acceptance --test desktop_headless -- --test-threads=2 detail_sidebar:: combobox::desktop::desktop_local::open_combobox combobox::desktop::desktop_in_process_server::open_combobox
```

The previous check subtracted the expected pane origin from the observed frame position.
At revision `e5668f61f`, the pane started at 256 and the frame started at 271.
The old calculation gave 16. Both desktop modes measured a left gutter of 15 and a right gutter of 16.

The Mac passed 12 shared sidebar cases and one Combobox opening case in each mode.
The driver reads the viewport and frame independently. The checks compare the following results.

- At 1141 × 1399, the painted divider occupies column 254 in both themes.
- The [Kit theme](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/theme/default-theme.json) sets the rail and divider colors.
  The light rail uses `#fafafa` and `#e5e5e5`. The dark rail uses `#0a0a0a` and `#262626`.
- Tab moves from the search field to the filtered row. The painted focus border uses `#4169e1` in both themes.
- The pane and scroll viewport start at 255. Each has a width of 886.
- The title and description boxes start at 271. The first frame starts at (271, 203) and measures 854 × 66.
- The frame has 16 points on each side. The heading stays fixed when the lower examples appear.
- The rail appears at 841 points and disappears at 840 points. The hidden search and row reject focus.
- At 640 and 390 points, the pane starts at zero. Each gutter measures 16 points.
- Widening restores the filtered choice. Enter on Back after scrolling restores the filtered card and its focus.

These checks measure shared layout and input. Keep the Introduction article and text ink review separate.
