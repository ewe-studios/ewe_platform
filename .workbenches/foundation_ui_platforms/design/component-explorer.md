# Component explorer screens

## Test correction references

The [test plan](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/plans/01-outcome-explorer.md#correct-existing-tests-first) keeps the existing desktop layout.
Use the [desktop preview](gallery/desktop-review-proposal.png) to locate each example.
These light images show the reference examples. They do not prove behavior.

- [03-alert](explorer-review/reference/light/03-alert.jpg)
- [03-alert-page2](explorer-review/reference/light/03-alert-page2.jpg)
- [38-kbd](explorer-review/reference/light/38-kbd.jpg)
- [51-pagination](explorer-review/reference/light/51-pagination.jpg)
- [56-rating](explorer-review/reference/light/56-rating.jpg)
- [60-select](explorer-review/reference/light/60-select.jpg)
- [60-select-page2](explorer-review/reference/light/60-select-page2.jpg)
- [76-tag](explorer-review/reference/light/76-tag.jpg)
- [82-tooltip](explorer-review/reference/light/82-tooltip.jpg)

Only [Alert](explorer-review/reference/dark/03-alert.jpg) has a dark reference in this group.
Keep the six missing dark references open. Do not infer visual results from labels.

## Interactive gallery proposal

The owner requests a large rounded card for each component. Each card shows a preview, a name and a short description.
People can use the sample or open the complete example. The owner approves the proposed card design for implementation on 14 December 2026.

[Current browser capture](gallery/baseline.png) · [Desktop proposal](gallery/gallery-desktop.png) · [Phone proposal](gallery/gallery-phone.png)

The design examples illustrate intended coverage. Only registered, working panels appear in the application.
The [gallery plan](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/plans/01-outcome-gallery.md) defines interactions and verification.

### Desktop

![Proposed desktop gallery with a preview and a separate detail link for each component](gallery/gallery-desktop.png)

### Phone

![Proposed phone gallery with one card across and room for touch input](gallery/gallery-phone.png)

### Reading and interaction

1. Select Components or Stories. Search by name or filter Components by category.
2. Try a control in the preview. Keep the gallery open and show the changed state immediately.
3. Select the title, description or arrow to open one complete demonstration.
4. Return to the same card. Keep its state, filters, scroll position and keyboard focus.

Use one link for the name, description and arrow. Give the link a clear focus outline.
Keep each sample control separate from the link. Show its own focus indicator.
Use a lighter border on dark surfaces. Maintain visible outlines for checked, mixed, disabled and focused states.
Let translated names and descriptions wrap. Increase the card height before clipping a control or label.

## Verified browser gallery

These captures show Server mode in Chromium on macOS. The checkbox group has Notes selected and shows a mixed state.
The desktop viewport is 1320 pixels wide. The phone viewport is 390 pixels wide.

| Viewport | Light | Dark |
| --- | --- | --- |
| Desktop | [Light capture](gallery/verified-server-desktop-light.png) | [Dark capture](gallery/verified-server-desktop-dark.png) |
| Phone | [Light capture](gallery/verified-server-phone-light.png) | [Dark capture](gallery/verified-server-phone-dark.png) |

The browser shows three columns at desktop width and one at phone width. Both widths fit without horizontal scrolling.
The browser restores the scroll position and keyboard focus after the detail and related story round trips.
The macOS Local host mounts all six previews in one column. [Native macOS capture](gallery/verified-local-macos.png)
Android Server opens the interactive catalog with a current source build of the platform library.
Native adaptive layout, focus, scroll, and remaining platform checks are open.

## Original layouts and captures

The following records show the earlier layouts and running language cases.


These layouts show the proposed controls. Replace each diagram with a linked capture after verifying the corresponding host.
Keep a record of the expected states with each capture.

## Two catalog sections

These wireframes show the proposed navigation. The existing phone captures below show the earlier language workflow only.

### Wide screen

The left pane keeps the search and selection. The right pane shows the selected example.

```text
[Components]   Stories      │ Settings / Checkbox
Find  [ check           ]   │
                            │ State        Mixed
Settings                    │ Size         Default
  › Checkbox                │
                            │ [−] All files
                            │ [✓] Notes    [ ] Photos
                            │
                            │ Selected     1 of 2
                            │ [Reset]      [Open related story]
```

### Narrow screen

Each arrow shows a separate screen. Back restores the previous search, scroll position and focus.

```text
[Components]  Stories       →   ‹ Components        Checkbox
Find [ check        ]           Settings
                                [−] All files
Settings                        [✓] Notes
  Checkbox          ›           [ ] Photos
                                Selected 1 of 2
                                [Reset]
                                [Open related story]
                                           ↓
 Components  [Stories]      →   ‹ Stories           Change a setting
 02  Change a setting ›         Product updates          [Off]
                                Locked preference         [On] Locked
                                Accepted changes          0
                                [Reset]    [Back to Checkbox]
```

Open related story goes directly to the story detail. The Stories list also opens that detail.
Keep the component state separate from the story state. Announce the selected section and the new heading.
Use the host focus indicator. Keep controls visible at large text sizes and in both reading directions.

### Capture checklist

Capture the searchable list, mixed checkbox, checked state, locked switch and restored selection on wide and narrow hosts.
Capture the last field after forward navigation and the first field after reverse navigation in Reveal Tab Focus.
Record the host, revision, delivery mode, theme, text size and active control with each capture.
Keep these proposals separate from verified screenshots.

## Wide window

The left column selects a working example. The right column displays the actual component and its application state.

```text
Components                   Change a setting  /  Switch
Find a component             Product updates

Change a setting             Product updates         [ Off ]
  Switch                     Locked preference       [ On  ]  Locked

                             Accepted changes        0
                             Last action             None

                             Reset example
```

## Narrow window

The catalog opens a detail screen. Back restores the selected item and the catalog scroll position.

```text
‹ Components          Switch

Product updates       [ On ]
Locked preference     [ On ]  Locked

Accepted changes      1
Last action           Product updates on

Reset example
```

Use the shared theme and host text size. Keep the focus indicator visible.
Let labels wrap. Give the two controls distinct accessible names. Support light and dark appearance.
Describe the locked state with text and the native disabled property.
Do not announce the same state twice. Keep diagnostic text separate from the accessible control name.
Only show examples with working implementations. Keep unfinished items in the [catalog](../catalog.md).

## Language case on iOS

The navigation title fits the narrow screen. The file controls and language options use separate groups.
The case heading stays readable. The native button and the private file name remain distinct.

![French language case running in Apple Device Hub](language-ios-server.png)

This capture shows the generated iPhone server host after the translated command opens the file menu.
The photo count uses French. The file names remain `File` and `Archive`.
See the [language evidence](../stories/01-read-in-my-language/evidence.md) for the command, refresh and return steps.

## Language case on Android

The generated Android host uses the native Material controls. The longer case heading wraps within the screen.
The scroll view keeps the language choices reachable.

![French language case running on the Android emulator](language-android-server.png)

The file menu has opened once. The refreshed entry reads `Archive` and the selected photo remains 2.

## Stories tab

[Desktop before](stories/before-desktop.png) · [Desktop proposal](stories/gallery.png) · [Phone before](stories/before-phone.png) · [Phone proposal](stories/phone.png)

The [Stories plan](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/plans/01-outcome-gallery.md#stories-tab) covers all 28 cases.
Each card shows the starting state of one case. The arrow opens that case.

## Share a file

[Desktop before](share/before-desktop.png) · [Desktop proposal](share/desktop.png) · [Phone before](share/before-phone.png) · [Phone proposal](share/phone.png)

The [dialog plan](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/07-interrupt/plans/01-outcome-share.md) uses sample data. The application sends no files or messages.
