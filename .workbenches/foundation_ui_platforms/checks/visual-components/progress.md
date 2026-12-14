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

The native image loader rejects a corrupt registered file and paints the readable Picture alternative and Avatar initials.
Retry replaces the Picture source with the registered valid file while the Avatar keeps its fallback.
The inline Icon paints a typed vector inside a Search button. Enter runs the named Search action once.
The first compatibility check finds a child on the vocabulary 17 button.
Both final macOS inline checks pass. The vocabulary 17 and 18 frames keep a leaf button and run its named action.

The language checks first lose focus during a complete Arabic view change.
The highlighted label also exposes its Chinese match as a separate accessibility node.
The macOS language run passes all seven checks after both fixes.
The row mirrors and retains the named Save command. The highlighted text wraps as one readable label.
The signed asset and language change passes 146 native checks on macOS and 146 on Linux.

The badge starts below its button before the overlay fix. The final badge check measures both logical end edges and clicks the attached action.
The status bar begins with adjacent children. The final check measures unequal slot widths with each pair of optional end regions.
The compact sidebar begins at its expanded width. Its compact and offcanvas modes reduce width and keep the reachable named actions.
The marker begins without appearance choices or typed content. Its final check measures the row alignment and the separator and border lines.
The check observes both loading animations. The simulated motion preference makes both static and keeps the status text readable.
The macOS decoration run passes all four cases.

The named route checks open two lists with the same control names, separate filters, and separate scroll positions.
Both initial runs move the second list by 96 pixels when it first opens.
The final local and server action checks return to the same filter, row position, and focused control.
The return checks also remove or disable the focused row and confirm that it does not regain focus.
The signed route history change passes 172 native checks on macOS and 172 on Linux.

The server image check first fails because the host has no separate image registry for server views.
The final macOS check reads a negotiated server action reply and resolves the exact application-approved key.
An unregistered lookalike key and an absolute file path retain their readable alternatives.

The first workspace acceptance build lacks desktop width-responsive tabs and nested Sidebar groups.
The first native run verifies grouped Sidebar route return and one Shell view for a repeated feed selection.
The palette case verifies distinct sample and shell colors. Apply updates only the requested palette.
DescriptionList retains the pair order after its orientation changes. The native host draws the bordered outline.
The system menu check initially lacks launcher setup and a headless dispatcher.
The native menu check installs the same projected menus as the desktop launcher. The nested item dispatches once.
The responsive tabs check resizes the window in both directions. It transfers focus when the selected tab moves into More.
The full macOS Visual test target passes 67 checks with zero ignored.

| Control | Headless behavior | Remaining acceptance |
| --- | --- | --- |
| Avatar | Use initials and keep an overflow count. The native loader also paints initials when a registered portrait fails to decode. | Check portrait crop and fallback appearance when window checks resume. |
| Badge | Cap the count and omit zero. Overlay the indicator at the logical top end. Click the attached action through the overlay. | Check appearance when window checks resume. |
| Carousel | Dispatch named actions through a known unavailable picture. Resolve arrows by axis and reading direction. Move once after a completed swipe. | Verify physical inputs and complete the Linux pointer adapter. |
| Chart | Paint and update signed bars and radar. Paint line, area, stacked bars, pie, candlestick and Sankey marks. Select the same named guide with pointer and keyboard. | Check physical input and appearance when desktop window checks resume. |
| DescriptionList | Measure horizontal and vertical pair bounds, the painted border and the separator order. | Check appearance when window checks resume. |
| Icon | Replace a bound asset or paint an inline vector. Preserve an icon-only Search button's accessible name and named action. | Check icon appearance when window checks resume. |
| Image | Keep the description when a source is absent or fails to decode. Recover through the named Retry action. | Check physical presentation and crop. |
| Marker | Measure logical alignment and painted decorations. Use caller icons, spinner and typed shimmer. Keep the status readable with reduced motion. | Check physical appearance and automatic system preference updates. |
| Tag | Preserve Warning across filled and outline style classes. | Check appearance in the host theme. |
| Label | Mask private text. Render highlighted Unicode as one accessible label and measure its wrap at two widths. | Observe appearance and reading with assistive input. |
| LayoutDirection | Mirror named buttons when an Arabic frame replaces the view. Retain the focused action and run it through Enter. | Check appearance when window checks resume. |
| LiveRegion | Preserve separate priorities and reject a duplicate status update. Map polite status and assertive alert roles on the desktop. | Observe speech and focus with assistive input. |
| ThemeColors | Check the painted sample and shell colors before Preview, after Preview, and after Apply. | Check appearance when window checks resume. |
| Accordion | Open with Enter and Tab into the enabled panel. Keep a locked trigger inactive. | Check physical input. |
| Breadcrumb | Activate the named Documents link. Keep the current place as text. Measure the mirrored order and separator. | Check appearance and physical input. |
| Collapsible | Preserve nested actions when open. Restore the named opener after a pushed frame closes around its focused child. | Check physical input. |
| Dock | Drag a panel to a named split. Save the group, panel and active selection. Retain the selected panel after close and reopen. | Check physical drag and final appearance. |
| GridLayout | Reflow named tiles without duplicates. Reject a locked or occupied tile move. Commit an available move once. | Check physical drag and final appearance. |
| GroupBox | Preserve independently named group and child commands. | Check the filled and outlined appearances. |
| Resizable | Drag to a clamped preview and commit once. Move the named divider with End. Preserve the fixed pane at both checked widths. | Check physical input and final appearance. |
| Separator | Preserve the label and expose no activation. | Compare line and orientation appearance. |
| Shell | Select a named feed with Enter. Mount only its panel and keep the view count stable on repeated selection. | Verify native window controls when window work resumes. |
| Sidebar | Measure compact, offcanvas and fixed widths. Select a nested route, update its breadcrumb, and restore the same route, header and footer after reopen. | Check appearance and physical input. |
| StatusBar | Measure all optional slot combinations with unequal slot widths. Mirror the logical start and end. | Check status bar appearance in the host theme. |
| Tabs | Skip locked controls and restore child focus on return. Resize to move named tabs into More and back. Keep selection and reject a disabled item. | Check physical input and appearance. |
| Welcome | Mount one named introduction document. Select text, scroll, and copy through the simulated clipboard. | Check physical selection and appearance. |
| RevealTabFocus | Dispatch Tab and Shift+Tab through all 14 named fields. Measure each focused field inside the viewport. | Check physical input when window verification resumes. |
| Menu | Open a nested menu, run the named Search action by shortcut, and return focus to its opener on dismissal. | Check physical input. |
| NativeMenu | Install the projected menu in the simulated application. Dispatch the nested enabled item once and reject the locked item. | Observe selection through the operating system menu. |
| DropdownButton | Separate primary activation from the format trigger. Block both when locked and measure the popup against its trigger at the bottom edge. | Check appearance and physical input. |

[Commands](check.md) · [Findings](learnings.md)
