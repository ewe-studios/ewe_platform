# Visual component results

The `foundation_ui` library has a public Carousel and a Picture description fallback.
Carousel supports named navigation, bounded and looping selection, and named page controls.
It can show one or more items in horizontal or vertical order.
Picture retains a visible description with or without an available source.

All four package commands in the check pass on the assigned macOS worktree.
The component test target passes 25 cases. The documentation test also passes.
The WebAssembly build compiles the same public components.

## Desktop acceptance cases

The initial headless run fails all 26 visual, language, and navigation cases at their expected assertions.
Three menu cases extend this suite. The final macOS run passes all 29 cases with zero ignored.
The combined desktop run also passes 41 language and 30 integration cases.
The first Icon fixture lacked an explicit accessible button label. The public Button supplies it.
The first Breadcrumb fixture loses a space between template text tokens. One text value preserves it.

The live region follow-up first fails because the native metadata method is absent.
The macOS desktop suite then passes all 30 cases. The new case checks roles, priorities, and atomic updates on native accessibility nodes.

The arrow-key follow-up first fails because the desktop action policy is absent.
The macOS desktop suite passes all 32 cases after the policy and host routing are present.
The new cases verify command dispatch, vertical order, Arabic reading direction, and text entry.

The GPUI simulated platform checks the rendered viewport at 320 by 120 pixels.
The last field starts below the viewport. Tab and Shift+Tab reveal all 14 fields in order.
The first swipe run shows that a finished gesture leaves the carousel on its first image.
The final macOS run passes all 34 checks. The swipe check dispatches the actual named actions.
It checks a forward touch swipe, a reverse trackpad swipe, and cancellation and continuation.

The desktop paints signed bars and radar contours through the named DrawingSurface.
The Update action changes Tuesday from 7 to 9 in its radar geometry and readable summary.
The portable plot suite passes six checks for axes, line, area, bar, pie, candlestick and Sankey geometry.
The desktop plot suite checks a named painted mark from each chart family.
The first guide check fails when a pointer over Tuesday produces no guide.
The production host then paints a guide at Tuesday. The arrow keys return to the same value.
Escape removes the guide.
The wire suite passes all 104 checks. This includes invalid geometry, size limits, and older desktop delivery.

| Control | Headless behavior | Remaining acceptance |
| --- | --- | --- |
| Avatar | Use initials and keep an overflow count when a portrait is unavailable. | Observe the asset loader when an existing portrait fails. |
| Badge | Cap the count, omit zero, preserve the dot and icon, and dispatch the attached command once. | Check indicator placement when visual work resumes. |
| Carousel | Dispatch named actions through a known unavailable picture. Resolve arrows by axis and reading direction. Move once after a completed swipe. | Verify physical inputs and complete the Linux pointer adapter. |
| Chart | Paint and update signed bars and radar. Paint line, area, stacked bars, pie, candlestick and Sankey marks. Select the same named guide with pointer and keyboard. | Check physical input and appearance when desktop window checks resume. |
| DescriptionList | Keep named pairs in order with their spans and separator. | Compare the different layouts on a desktop surface. |
| Icon | Replace the bound asset and preserve the Search command name and action. | Add inline vector data to the native asset path. |
| Image | Mount an available source and keep the fallback description when the source is absent. | Observe failure from the live asset loader. |
| Marker | Keep a status label and prefer the caller's icon to a loading indicator. | Verify the motion styles and reduced-motion behavior. |
| Tag | Preserve Warning across filled and outline style classes. | Check appearance in the host theme. |
| Label | Mask a private value and preserve the exact public match. | Check rich label reading and wrapping on the host. |
| LayoutDirection | Apply Arabic direction and preserve the literal file name and action. | Check logical button placement on the host. |
| LiveRegion | Preserve separate priorities and reject a duplicate status update. Map polite status and assertive alert roles on the desktop. | Observe speech and focus with assistive input. |
| ThemeColors | Keep preview and current palettes separate and apply the preview once. | Check the resulting shell appearance. |
| Accordion | Check single and multiple expansion and an unavailable trigger. | Check focus order inside interactive content. |
| Breadcrumb | Dispatch the named Documents route and keep the current place as text. | Check the desktop link role and mirrored separators. |
| Collapsible | Check nested actions in the expanded view and their removal when closed. | Observe focus when a parent closes around a child. |
| Dock | Keep the selected named panel across close and reopen. | Add drag placement and persisted region layout. |
| GridLayout | Preserve both named tiles through one-column reflow without resize actions. | Add editing actions and check collision handling. |
| GroupBox | Preserve independently named group and child commands. | Check the filled and outlined appearances. |
| Resizable | Clamp the pane to its configured minimum. | Add divider input and check fixed pane behavior. |
| Separator | Preserve the label and expose no activation. | Compare line and orientation appearance. |
| Shell | Mount one panel for the selected feed. | Verify the native shell window controls when window work resumes. |
| Sidebar | Preserve the named selected route and collapse trigger. | Check compact icon and offcanvas layout. |
| StatusBar | Preserve logical start, center, and end slots. | Measure slot placement with different end content. |
| Tabs | Dispatch the overflow selection and exclude the disabled Profile action. | Check keyboard focus and restore it after the panel returns. |
| Welcome | Mount a single named introduction scroll region. | Add and verify selectable desktop text. |
| RevealTabFocus | Dispatch Tab and Shift+Tab through all 14 named fields. Measure each focused field inside the viewport. | Check physical input when window verification resumes. |
| Menu | Open without dispatch and close after one named action. | Check keyboard shortcuts, context entry, and focus return. |
| NativeMenu | Project checked and disabled system items and route the enabled command through the desktop binding. | Observe selection through the operating system menu. |
| DropdownButton | Separate primary activation from the format trigger and block both when locked. | Check anchor placement when visual work resumes. |

[Commands](check.md) · [Findings](learnings.md)
