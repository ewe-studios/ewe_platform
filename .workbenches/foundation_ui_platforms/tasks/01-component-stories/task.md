# Rebuild the component stories

Keep Story 01. Replace all other story folders. Work only in the shared foundation_ui checkout.
Use Kit revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d` at /Volumes/MacSSD/GitSources/src.Rust/src.gpui/gpui-kit.
Use one numbered folder per component. Each worker owns the entire story and all three features for each assigned component.
Use the existing checks/explorer-coverage source evidence. Read the Kit source. Use plain technical English.
Write STORY.md with Context, Product goals, Owner's outcome, Start, Behaviours, Examples with Narratives and Activities, Entities and aggregates, End, Checks, Authority and boundaries.
Write features/01-base.md, features/02-styled-component.md and features/03-story.md with concrete Gherkin Rule, Scenario, Given, When and Then.
Include context, actions, scope, laws, invariants and verification. Separate headless behavior, themed presentation and gallery acceptance.
Use matching file names in plans/ for proposed test and implementation plans. Link source evidence in research/01-source.md.
Include links to Kit code pinned to the revision. Include the exact registered type such as ButtonStory in 03-story.md when applicable.
Use real source paths. Distinguish shared examples from dedicated registrations. Never invent a module, approval or passing result.
Write checks/01-coverage/check.md. Use trigger during-writing and this command from the workbench directory with the actual numbered folder.
`python3 -B checks/story-coverage/check.py --story 02-button`
Include purpose, prerequisites, command, expected observation and exit code, failure meaning and evidence. Link all records from the story.
Give every feature meaningful component-specific scenarios. Use the applicable reference images. Link children by their numbered paths.
Keep all generator scripts in the assigned task folder with worker-specific names. Remove temporary scripts after verification.
Only the coordinator changes shared files and publishes. No product changes. Check all generated records before reporting.

## controls

```text
02-button Button
03-button-group ButtonGroup
04-dropdown-button DropdownButton
05-toggle Toggle
06-toggle-group ToggleGroup
07-checkbox Checkbox
08-radio Radio
09-radio-group RadioGroup
10-switch Switch
11-slider Slider
12-rating Rating
13-stepper Stepper
14-pagination Pagination
15-select Select
16-combobox Combobox
17-command Command
18-kbd Kbd
19-menu Menu
20-app-menu-bar AppMenuBar
21-context-menu ContextMenu
22-popup-menu PopupMenu
23-native-menu NativeMenu
24-toolbar Toolbar
25-toolbar-group ToolbarGroup
26-settings Settings
27-searchable-list SearchableList
```

## forms

```text
28-input Input
29-textarea Textarea
30-input-group InputGroup
31-number-input NumberInput
32-otp-input OtpInput
33-editor Editor
34-editor-diff EditorDiff
35-form Form
36-questionnaire Questionnaire
37-calendar Calendar
38-date-picker DatePicker
39-time-field TimeField
40-color-picker ColorPicker
41-color-select ColorSelect
42-speech Speech
43-speech-button SpeechButton
44-speech-indicator SpeechIndicator
45-speech-waveform SpeechWaveform
46-clipboard Clipboard
47-label Label
48-text Text
49-link Link
50-description-list DescriptionList
51-live-region LiveRegion
```

## layout

```text
52-accordion Accordion
53-breadcrumb Breadcrumb
54-collapsible Collapsible
55-dock Dock
56-grid-layout GridLayout
57-group-box GroupBox
58-layout-direction LayoutDirection
59-list List
60-virtual-list VirtualList
61-resizable Resizable
62-reveal-tab-focus RevealTabFocus
63-scrollbar Scrollbar
64-separator Separator
65-sidebar Sidebar
66-status-bar StatusBar
67-table Table
68-data-table DataTable
69-tabs Tabs
70-tree Tree
71-title-bar TitleBar
72-window-border WindowBorder
73-navigation-stack NavigationStack
74-scroll Scroll
```

## feedback

```text
75-alert Alert
76-alert-dialog AlertDialog
77-attachment Attachment
78-bubble Bubble
79-dialog Dialog
80-diff Diff
81-hover-card HoverCard
82-message Message
83-message-scroller MessageScroller
84-notification Notification
85-popover Popover
86-progress Progress
87-sheet Sheet
88-shimmer Shimmer
89-skeleton Skeleton
90-spinner Spinner
91-tooltip Tooltip
92-empty Empty
93-popup Popup
94-toast Toast
95-history History
96-highlighter Highlighter
97-touch-selection TouchSelection
```

## media

```text
98-welcome Welcome
99-avatar Avatar
100-badge Badge
101-carousel Carousel
102-chart Chart
103-icon Icon
104-image Image
105-marker Marker
106-tag Tag
107-theme-colors ThemeColors
108-shell Shell
109-plot Plot
110-area-chart AreaChart
111-bar-chart BarChart
112-line-chart LineChart
113-pie-chart PieChart
114-radar-chart RadarChart
115-candlestick-chart CandlestickChart
116-sankey-chart SankeyChart
117-inspector Inspector
118-root Root
119-avatar-group AvatarGroup
```

## Acceptance review on 16 December 2026

The owner pauses all product implementation. Keep the current product changes in place.
Assign one component to each reviewer. The first group covers the first 48 Gallery assignments through Notification.
The next group starts with NumberInput. Use the [source order](../../source-map.md#gallery-assignments).
The coordinator owns shared test registrations and shared workflow files unless one reviewer has an explicit assignment.

### Check the expected appearance

1. Read the Kit story, component and base source at the specified revision.
2. Open each local reference at its original size. Record its width and height in pixels.
3. Link the applicable image beside each section in the feature and in `checks/04-acceptance/visuals.md`.
4. Identify the content area and the origin for each measurement. Separate image pixels from source layout units.
5. Record section order, captions, text, values, counts, icons, colors, fonts, borders and corner shapes.
6. Record widths, heights, relative sizes, edge alignment, gaps, insets, wrapping, clipping and scroll behavior.
7. Identify each visible state. Use source evidence for states outside the images. Mark missing evidence.
8. Compare the first view with the view after input. Check focus, selection, disabled behavior and reversal where applicable.
9. Keep application examples separate from Kit examples. Identify extra controls that change the example.

### Verify each result

- Write one observable result for each action in the shared acceptance specification.
- Use the same examples for Local and Server. Put surface operations in the driver.
- Make the check fail for a wrong value, a missing item, an extra item and incorrect placement.
- Verify exact observations. A visible control alone does not establish the correct content or action.
- Record the test name and result. Record any limit of the driver and the manual comparison it requires.
- Verify each scenario against the source, the image and the running application separately.
- Keep a mismatch open even if the old executable test passes.
- Keep the document check, executable result and live review separate. Only the coordinator closes a reviewed assignment.
