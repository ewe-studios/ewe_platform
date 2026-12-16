# Explorer integration and Foundation component inventory

This inventory identifies current checks from their source.
Use the [acceptance inventory](acceptance.md) for live host registrations.
The checks below exercise public state, emitted markup, reference frames, or transport boundaries, according to the layer.

## Explorer integration

The [Explorer integration target] has 49 test entries in 21 files at `7475ca071`.
The default feature registers 47 entries. The `desktop` feature adds a signed Switch check and a workspace tab decoder check.
The Server session module supplies 13 default entries, including the stateless catalog capability check.
It uses the reference store and applies application frames unless the row specifies another boundary.
The entries marked simulated desktop run through [desktop headless][headless suite].
The [registration review](review.md) gives the counts for each target.
Local tests drive registered actions through the native core. Signed Server tests use document action requests.
A platform value or a desktop decoder gives platform-specific frame evidence.

| Source or case family | Delivery and boundary | Assertion and numbered story | Relation to acceptance |
| --- | --- | --- | --- |
| [integration module], [local overlap] | Local native frames | 01 Read in my language. Named language cases retain private values. Both update orders preserve the translated label and refreshed list. Disposed controls cannot update a reopened view. | The two orders share browser and native outcome coverage. Frame ordering and disposed actions stay here. |
| [catalog], [story catalog] | Local native frames and registry | 07 Checkbox and the [Explorer plan](../../plans/component-explorer.md#structure). Open the workflow, retain selection, check cards, preserve search, and open all 28 story routes. | Browser catalog tests cover live navigation. The exact 84 reference keys and 28 story routes are structural evidence. |
| [collection] | Local native frames | 60 Virtual List. Maintain row identity and selected row across bounded pages and insertion. | Browser acceptance checks visible selection. Named row identity stays here. |
| [experience] | Local native frames | 101 Carousel and 104 Image keep the description through a missing image. 79 Dialog reports one terminal result. 77 Attachment and 82 Message preserve removal and draft through late results and full views. | Browser acceptance covers the same user outcomes. Frame replacement and replay remain integration. |
| [order] | Local native frames | 31 Number Input and 35 Form. Reject invalid quantities, retain named fields and accept a corrected order once. | Live cases repeat validation. Field identity and frame feedback stay here. |
| [settings] | Local native frames | 10 Switch and 26 Settings. Change once, preserve identity until reset, reject locked and stale commands. | Live cases check the visible count and focus. Duplicate and stale action handling stays here. |
| [workspace] | Local native frames and desktop decoder | 69 Tabs and 22 Popup Menu. Tab and overflow share selected state. Desktop decoding applies the named update. | Live cases check the draft and visible tab. Decoder evidence stays here. |
| [server sessions], signed setting, order and catalog cases | Signed Server session service and frame decoding | 10 Switch, 26 Settings, 35 Form and the [Explorer plan](../../plans/component-explorer.md#structure). Update one document, preserve fields, mount settings and open registered details. | Preserve token-bound inputs, mounted-view replacement and signed values through the desktop decoder. |
| [server sessions], document isolation, token expiration and collision | Signed Server session service | 01 and 73 have related document outcomes. No numbered component story defines token expiry and collision. | Service checks cover missing and invalid tokens, expiry, injected time and collision without eviction. Retain under session integration. |
| [server sessions], direction and file updates | Signed Server frames with native platform capabilities | 01 and 58 Layout Direction. Android capabilities permit direction updates. File updates remain scoped to their document. | Native direction on screen and spoken labels remain separate host evidence. |
| [Catalog capabilities] | Stateless Server frames | Compare Slider and Icon availability for browser and desktop clients at two protocol versions. | An unavailable action shows an update notice. A supported Slider exposes its range and step. |
| [table export] | Service boundary, registered in `desktop_headless` | 68 Data Table. Reject unknown and oversized export requests before destination creation. A valid 100-row export confirms one creation and the expected rows. | Replaces the direct invalid-input check with two isolated rejection cases and a positive control. |
| [DataTable renderer] | Simulated desktop renderer, Local and in-process Server | 68 DataTable. Check accessible selected rows, column and row geometry, independent viewports and wheel routing at the upper and lower edges. | The [DataTable migration record](datatable.md#assertion-map) maps the renderer and shared observations to the original checks. |
| [panel root], [server sessions], detail inventory | Local and signed Server frames | Open all 28 Collection, Interrupt and Message detail routes in each delivery mode. | Route availability is structural coverage. Individual outcomes appear below. |
| [panel Button], [panel Switch] | Local native frames | 02 Button and 10 Switch. Loading blocks another activation. Locked activation does not change state. Switch changes are Boolean and repeated changes are idempotent. | Preserve named action binding and duplicate handling. Live acceptance owns visible counters. |
| [Button detail renderer] | Simulated desktop renderer, Local and in-process Server | 02 Button. Match face bounds at renderer scale. Compare locked, idle Finish, ready Save and active Finish backgrounds at two widths. | The [Button detail acceptance cases](button-detail.md) check input and the accepted count. |
| [Button variant renderer] | Simulated desktop renderer, Local and in-process Server | 02 Button and 03 Button Group. Measure panel containment, compact and reset heights, progress and busy indicators, section order, group joins, and pointer reach. | The [Button variant migration](button-variants.md) maps these observations to the original checks. |
| [Collection Viewports renderer] | Simulated desktop renderer, Local and in-process Server | 63 Scrollbar. A horizontal wheel moves the first row left. The top position stays fixed, and moving the tracks keeps the row bounds. | The [Collection migration](collection-viewports.md) maps this check to the workflow. |
| [EditorDiff detail renderer] | Simulated desktop renderer, Local and in-process Server | 34 EditorDiff. Measure row alignment, label edges, the column gap and viewport containment during gutter toggles. Check paired wheel movement and fixed headings. | The [EditorDiff acceptance cases](editor-diff.md) check visible labels, source text, line numbers and scrolling. |
| [Date Picker renderer] | Simulated desktop renderer, Local and in-process Server | 38 Date Picker. Check the selected leap day, eight unselected blocked days and matching opener heights at both widths. | The [Date Picker migration record](date-picker.md) maps these checks to the original tests. |
| [panel Badge] | Simulated desktop renderer | Story 100. Keep Pinned separate from Document and inside the panel at two widths, in both reading directions and delivery modes. | The shared Badge scenario checks Document text and the Pinned accessible name. Renderer bounds stay here. |
| [Image renderer] | Simulated desktop renderer, Local and in-process Server | 104 Image. Check vector geometry and accessible names. Resolve chart assets through navigation, failure, retry, reset and gallery return. | The [Image migration record](image.md) maps the renderer observations and user outcomes. |
| [Chart interaction renderer] | Simulated desktop renderer, Local and in-process Server | 102 Chart and stories 110 to 116. Check card order and size, signed bar directions, radar updates and annual flow geometry. | Four checks run both modes. See the source observations in the [Chart interaction record](chart-interactions.md). |
| [NumberInput renderer] | Simulated desktop renderer, Local and in-process Server | 31 Number Input. Read the grouped decimal and measure six fields at 1320 and 640 pixels. | The [NumberInput migration](number-input.md) maps the renderer observations and user outcomes. |
| [panel Input] | Local native frames and formatting rules | 28 Input. Commit a typed draft, preserve decimal precision and partial code grouping, and omit desktop focus text on mobile. | Formatting cases are unit evidence. Mobile frame differences and draft submission are integration. |
| [Input renderer] | Simulated desktop renderer, Local and in-process Server | 28 Input and 30 Input Group. Check the separate accessible label, popup hit targets, measured heights, and the centered field column. | The [Input migration record](input.md#desktop-behavior-and-rendering) maps these checks to the original tests. |
| [panel Dialog], [panel Image], [panel Tabs] | Local native frames | 79 Dialog opens and closes by name. Share changes access after confirmation. 104 Image exposes source and alternative text. 69 Tabs keeps one selection and ignores repeats. | Share confirmation complements cancel and focus acceptance. Named destinations and duplicate selection stay here. |
| [panel Collections] | Local native frames | 68 Data Table keeps Notes after sort and pagination. 92 Empty adds a file. 59 List selects Item 50. 14 Pagination advances and exposes a locked control. 63 Scrollbar changes side. 67 Table changes style. 70 Tree selects a nested file. 60 Virtual List restores and advances. | The pagination outcome overlaps the desktop spec. Named properties, distinct routes, and selection after frame updates belong here. |
| [Calendar renderer] | Simulated desktop renderer, Local and in-process Server | 37 Calendar. Check inline examples, scroll axes, viewport bounds, weekday alignment and accessible day selection. | The [Calendar migration record](calendar.md) maps the renderer observations and user outcomes. |
| [Tree renderer] | Simulated desktop renderer, Local and in-process Server | 70 Tree. Check accessible rows and menu items, highlight paint, divider placement, focus and indentation, and repeatable root selection. | The [Tree migration record](tree.md) maps the renderer observations and user outcomes. |
| [Sidebar renderer] | Simulated desktop renderer, Local and in-process Server | 65 Sidebar and 10 Switch. Check Sidebar placement at two widths and toggled states in the accessibility tree. | The [Sidebar migration record](sidebar.md) maps these checks to the original tests. |
| [Dialog renderer and host fixture] | Simulated desktop renderer, Local and in-process Server. Modal traversal uses a local host fixture. | 79 Dialog. Check accessibility labels, fixed footer and scroll bounds, centered surfaces, content insets and focus traversal. | The [Dialog migration record](dialog.md) maps these checks to the original tests. |
| [panel GridLayout] | Simulated desktop, Local and in-process Server | 56 Grid Layout. Keep both drop targets inside the panel at wide and narrow widths. Focus the column control. Press Enter. Check that Activity appears below Status. | User move results and the one-column cell arrangement belong to the [GridLayout acceptance cases](grid-layout.md). |
| [panel Rating] | Simulated desktop renderer, Local and in-process Server | 12 Rating. Keep both fifth-star controls inside the panel at 1320 and 640 pixels. | The [Rating acceptance cases](rating-navigation.md) check pointer and keyboard input. |
| [panel Pagination] | Simulated desktop renderer, Local and in-process Server | 14 Pagination. Keep enabled and locked Next inside the panel at 1320 and 640 pixels. | The [Pagination acceptance cases](pagination-navigation.md) check pointer and keyboard input. |
| [panel Overlays] | Local native frames | 75 Alert removes the warning. 76 Alert Dialog dismisses after confirmation flow. 84 Notification deduplicates the first notice and shows the second. 85 Popover and 87 Sheet open and close. | Alert removal and modal visibility overlap live cases. Notice identity and named surface changes are complementary. |
| [Popover renderer] | Simulated desktop renderer, Local and in-process Server | 85 Popover. Check divider width, list viewport bounds, paint, window clipping and anchor placement. | The [Popover migration record](popover.md) maps the measurements to the original checks. |
| [panel Messages] | Local native frames | 77 Attachment ignores late completion after removal. 78 Bubble marks a reaction. 80 Diff advances and disables navigation with unchanged text. 83 Message Scroller completes the sample reply. | Attachment race overlaps browser acceptance. The reaction property, diff classes and streamed text stay here. |

### Additional simulated desktop renderer checks

| Source | Entries | Boundary and observations |
| --- | ---: | --- |
| [Avatar renderer] | 3 | Measure portrait and member bounds. Check image sources and accessibility roles. [Avatar](avatar.md) |
| [Chart style renderer] | 1 | Measure each rendered plot style and its painted marks. [Chart contracts](chart-contracts.md) |
| [Checkbox renderer] | 3 | Check option containment and indicator sizes. A Local host fixture verifies link registration and error handling. [Checkbox](checkbox.md) |
| [Progress renderer] | 1 | Measure the circular progress control at each size. [Progress](progress-control.md) |
| [Radio renderer] | 2 | Check layout and paint by size. Check the desktop host contract for the optional description. [Radio](radio.md) |
| [Slider renderer] | 4 | Check vertical track bounds and accessible labels and roles after reset. Two cases register separately in each delivery mode. [Slider](slider.md) |
| [Stepper renderer] | 2 | Compare the step positions on each axis and check marker paint at each size. [Stepper](stepper.md) |
| [Switch renderer] | 3 | Measure tracks, colors, viewport containment and keyboard position at two widths. [Switch](switch.md) |
| [Tabs renderer] | 5 | Check tab lists, accessibility, width caps, drag coordinates and row layout. [Tabs](tabs.md) |
| [Toggle renderer] | 1 | Measure the increase in Preview height at each size. [Toggle](toggle.md) |

### Simulated desktop sample and workflow checks

| Source | Delivery and boundary | Assertion and numbered story | Relation to acceptance |
| --- | --- | --- | --- |
| [Message sample renderer] | Simulated desktop, Local and in-process Server. The rejection case uses a Local host fixture. | 46 Clipboard host error. 82 and 83 Message and MessageScroller repeat retry and stream in one session. Measure the earlier reading position. | The [Message sample mapping](message-samples.md) traces copy, draft and reply observations. |
| [Gallery detail renderer] | Simulated desktop renderer in both modes | Measure independent rail scrolling, fixed compact heading and viewport bounds, and selected row containment. | [Shared Gallery cases](gallery-detail.md) read navigation, selection and focus. |
| [Owned outcome renderer and frames] | Local and in-process Server | Four checks replay action frames for panels, stories, categories and Gallery Share. One check measures Detail Share at two widths. | [Owned outcomes](owned-outcomes.md) record 142 distinct action-frame entries and eight simulated input entries. |

### Simulated desktop Sample route and Settings and Forms checks

| Source | Delivery and boundary | Assertion | Relation to acceptance |
| --- | --- | --- | --- |
| [Sample route renderer] | Simulated desktop in both modes | 19 checks replay named routes and measure media, layout, scroll and focus. The route checks keep one session. | The [Sample route migration](sample-routes.md) maps the shared outcomes and retained native evidence. |
| [Settings and Forms renderer] | Simulated desktop in both modes | Five checks measure results and fields. They check the mixed checkbox and visit the six workflow routes in one session. | The [Settings and Forms migration](settings-forms.md) maps the shared and renderer checks. |

## Foundation shared and component tests

The [Foundation test targets] register 2 unit, 42 shared, 53 component, 3 behavior matrix and 6 desktop inspection tests.
The [registration review](review.md#foundation-library-registration-totals) gives each Cargo target and its boundary.

| Source | Layer | Case families and numbered story |
| --- | --- | --- |
| [Input unit tests] | Unit | 28 Input preserves decimal sign and precision. The pattern formatter retains partial code groups. |
| [shared state] | Unit | 10 Switch accepts a new enabled value once. 07 Checkbox activates and computes mixed group state. 06 Toggle Group replaces or clears keys. 11 Slider clamps and scales a range. |
| [shared Button], [shared Checkbox], [shared settings and forms] | Component contract | 02 Button and 07 Checkbox emit named enabled and locked markup. 31 Number Input preserves invalid drafts and steps in range. 18 Kbd preserves literal keys and host modifiers. 30 Input Group separates editor and addon actions. |
| [shared slider], [whole number], [shared desktop layout] | Unit | 11 Slider covers pointer preview and commit, keyboard bounds, inverse mapping and paired thumbs. 31 Number Input covers grouping and range parsing. 55 Dock, 56 Grid Layout and 61 Resizable cover valid moves, restore and bounded resize. |
| [shared recovery], [shared Carousel], [shared Picture], [shared Rows], [shared Tabs] | Unit and component contract | 77 Attachment rejects removed or old retries. 101 Carousel tests edges, loop, page identity and signed actions. 104 Image keeps its named description. 60 Virtual List preserves a selection after insertion. 69 Tabs keeps the selected key in overflow. |
| [shared Plot], [shared Plot variants] | Unit and component contract | 109 Plot maps scales and rejects invalid geometry. 110 Area Chart, 111 Bar Chart, 112 Line Chart, 113 Pie Chart, 115 Candlestick Chart and 116 Sankey Chart check geometry and reported values. |
| [Chart drawing] | Component drawing contract | 111 Bar Chart checks gradient opacity and per-bar color in the drawing emitted by the public component. |
| [web components], activation, forms and selection | Markup and behavior contract | 02 Button, 05 Toggle, 06 Toggle Group, 07 Checkbox, 08 Radio, 09 Radio Group, 10 Switch, 11 Slider, 15 Select, 16 Combobox, 28 Input, 31 Number Input, 32 One-Time Password Input, 35 Form and 57 Group Box. Check roles, value bindings, disabled properties, named actions, and generated form input. |
| [web components], overlays and navigation | Markup and behavior contract | 19 Menu, 20 App Menu Bar, 21 Context Menu, 24 Toolbar, 52 Accordion, 54 Collapsible, 64 Separator, 69 Tabs, 73 Navigation Stack, 74 Scroll, 79 Dialog, 85 Popover, 86 Progress, 87 Sheet, 89 Skeleton, 91 Tooltip, 94 Toast and 99 Avatar. Check open state, accessible relationships, placement, swipe, navigation and fallback markup. |
| [behavior matrix] | Web renderer mechanism | Compare shipped component behavior options, inspect calls, and verify fragment and anchor binding. This infrastructure crosses numbered stories. |
| [window inspection tests] | Desktop observer boundary | Decode checked state and older reports without state, collect visible rows by role and prefix, retain native geometry, and sample capture pixels. Supplies evidence for 07 Checkbox, 12 Rating and 15 Select. |

The web component, shared rule, transport and observer checks complement live workflows.
For example, Select markup checks the listbox options and serialized form value.
The desktop Select case reads the complete visible results, native selection and disabled state.

[Explorer integration target]: ../../../../backends/foundation_ui/examples/component_explorer/Cargo.toml
[integration module]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/mod.rs
[local overlap]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/local_overlap.rs
[catalog]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/catalog.rs
[story catalog]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/story_catalog.rs
[collection]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/collection.rs
[experience]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/experience.rs
[order]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/order.rs
[settings]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/settings.rs
[workspace]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/workspace.rs
[server sessions]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/server_sessions.rs
[DataTable renderer]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/datatable_simulated_desktop.rs
[table export]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/table_export.rs
[panel root]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/mod.rs
[panel Button]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/button.rs
[Button detail renderer]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/button_simulated_desktop.rs
[Button variant renderer]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/button_variants_simulated_desktop.rs
[Collection Viewports renderer]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/collection_viewports_simulated_desktop.rs
[EditorDiff detail renderer]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/editor_diff_simulated_desktop.rs
[Date Picker renderer]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/date_picker_simulated_desktop.rs
[panel Badge]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/badge_simulated_desktop.rs
[panel Switch]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/switch.rs
[Image renderer]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/image_simulated_desktop.rs
[NumberInput renderer]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/number_input_simulated_desktop.rs
[Input renderer]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/input_simulated_desktop.rs
[panel Input]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/input.rs
[panel Dialog]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/dialog.rs
[panel Image]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/image.rs
[panel Tabs]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/tabs.rs
[panel Collections]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/collections.rs
[Calendar renderer]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/calendar_simulated_desktop.rs
[Tree renderer]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/tree_simulated_desktop.rs
[Sidebar renderer]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/sidebar_simulated_desktop.rs
[Dialog renderer and host fixture]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/dialog_simulated_desktop.rs
[panel GridLayout]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/grid_layout_simulated_desktop.rs
[panel Rating]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/rating_simulated_desktop.rs
[panel Pagination]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/pagination_simulated_desktop.rs
[panel Overlays]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/overlays.rs
[Popover renderer]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/popover_simulated_desktop.rs
[panel Messages]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/messages.rs
[Foundation test targets]: ../../../../backends/foundation_ui/Cargo.toml
[shared state]: ../../../../backends/foundation_ui/tests/shared/mod.rs
[shared Button]: ../../../../backends/foundation_ui/tests/shared/button.rs
[shared Checkbox]: ../../../../backends/foundation_ui/tests/shared/checkbox.rs
[shared settings and forms]: ../../../../backends/foundation_ui/tests/shared/settings_forms.rs
[shared slider]: ../../../../backends/foundation_ui/tests/shared/slider_gesture.rs
[whole number]: ../../../../backends/foundation_ui/tests/shared/whole_number.rs
[shared desktop layout]: ../../../../backends/foundation_ui/tests/shared/desktop_layout.rs
[shared recovery]: ../../../../backends/foundation_ui/tests/shared/recovery.rs
[shared Carousel]: ../../../../backends/foundation_ui/tests/shared/carousel.rs
[shared Picture]: ../../../../backends/foundation_ui/tests/shared/picture.rs
[shared Rows]: ../../../../backends/foundation_ui/tests/shared/rows.rs
[shared Tabs]: ../../../../backends/foundation_ui/tests/shared/tabs.rs
[shared Plot]: ../../../../backends/foundation_ui/tests/shared/plot.rs
[shared Plot variants]: ../../../../backends/foundation_ui/tests/shared/plot_variants.rs
[Chart interaction renderer]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/chart_interactions_simulated_desktop.rs
[Chart drawing]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/chart_drawing.rs
[web components]: ../../../../backends/foundation_ui/tests/components_tests.rs
[behavior matrix]: ../../../../backends/foundation_ui/tests/behaviour_matrix_tests.rs
[window inspection tests]: ../../../../backends/foundation_ui/tests/gpui_inspection/mod.rs

[Message sample renderer]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/message_samples_simulated_desktop.rs
[Gallery detail renderer]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/gallery_detail_simulated_desktop.rs
[Owned outcome renderer and frames]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/owned_outcomes_simulated_desktop.rs

[headless suite]: ../../../../backends/foundation_ui/examples/component_explorer/tests/desktop_headless/mod.rs
[Catalog capabilities]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/server_sessions.rs#L426
[Input unit tests]: ../../../../backends/foundation_ui/tests/units/input/mod.rs
[Avatar renderer]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/avatar_simulated_desktop.rs
[Chart style renderer]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/chart_simulated_desktop.rs
[Checkbox renderer]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/checkbox_simulated_desktop.rs
[Progress renderer]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/progress_simulated_desktop.rs
[Radio renderer]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/radio_simulated_desktop.rs
[Slider renderer]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/slider_simulated_desktop.rs
[Stepper renderer]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/stepper_simulated_desktop.rs
[Switch renderer]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/switch_simulated_desktop.rs
[Tabs renderer]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/tabs_simulated_desktop.rs
[Toggle renderer]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/toggle_simulated_desktop.rs

[Sample route renderer]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/sample_routes_simulated_desktop.rs
[Settings and Forms renderer]: ../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/settings_forms_simulated_desktop.rs
