//! Verify injectable `NativePickerBackend` projection, suppression, dispatch, and fallback.

use std::sync::{Arc, Mutex};

use foundation_ui::{
    components::{
        Button, NativePicker, NativePickerKind, PickerPresentation,
        menus::{DropdownButton, Menu, MenuCommand, MenuEntry},
        pickers::{Select, SelectActions, SelectOption, SelectState},
    },
    gpui::NativeMenuCommand,
};
use foundation_ui_native::{
    NativeCore, NativePlatform,
    desktop::{
        DesktopView, FallbackNativePickerBackend, NativeMenuRequest, NativePickerBackend,
        NativePickerOutcome,
    },
};
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction},
    html,
    view::{RenderPlatform, ViewIds, index_content},
};
use foundation_ui_wire::{OwnedFrame, WireLimits};

#[derive(Debug)]
struct RecordedItem {
    name: String,
    checked: bool,
    disabled: bool,
    is_separator: bool,
    command: Option<NativeMenuCommand>,
}

#[derive(Debug)]
struct RecordedRequest {
    anchor: String,
    items: Vec<RecordedItem>,
    dismiss_action: Option<String>,
}

type PendingCallback = Box<dyn FnOnce(NativePickerOutcome) + Send>;

#[derive(Default)]
struct MockPickerState {
    claim: bool,
    requests: Vec<RecordedRequest>,
    pending_callback: Option<PendingCallback>,
}

struct MockNativePickerBackend {
    state: Mutex<MockPickerState>,
}

impl MockNativePickerBackend {
    fn claiming() -> Self {
        Self {
            state: Mutex::new(MockPickerState {
                claim: true,
                requests: Vec::new(),
                pending_callback: None,
            }),
        }
    }

    fn request_count(&self) -> usize {
        self.state.lock().map_or(0, |guard| guard.requests.len())
    }

    fn last_request_items(&self) -> Vec<(String, bool, bool, bool)> {
        self.state.lock().map_or_else(
            |_| Vec::new(),
            |guard| {
                guard.requests.last().map_or_default(|req| {
                    req.items
                        .iter()
                        .map(|item| {
                            (
                                item.name.clone(),
                                item.checked,
                                item.disabled,
                                item.is_separator,
                            )
                        })
                        .collect()
                })
            },
        )
    }

    fn last_request_anchor(&self) -> Option<String> {
        self.state
            .lock()
            .ok()
            .and_then(|guard| guard.requests.last().map(|req| req.anchor.clone()))
    }

    fn last_request_dismiss_action(&self) -> Option<String> {
        self.state.lock().ok().and_then(|guard| {
            guard
                .requests
                .last()
                .and_then(|req| req.dismiss_action.clone())
        })
    }

    fn command_for_index(&self, index: usize) -> Option<NativeMenuCommand> {
        self.state
            .lock()
            .ok()
            .and_then(|guard| guard.requests.last()?.items.get(index)?.command.clone())
    }

    fn resolve_pending(&self, outcome: NativePickerOutcome) -> bool {
        let callback = self
            .state
            .lock()
            .ok()
            .and_then(|mut guard| guard.pending_callback.take());
        if let Some(callback) = callback {
            callback(outcome);
            true
        } else {
            false
        }
    }
}

impl NativePickerBackend for MockNativePickerBackend {
    fn present_dropdown(
        &self,
        request: NativeMenuRequest,
        callback: Box<dyn FnOnce(NativePickerOutcome) + Send>,
    ) -> bool {
        let mut guard = self.state.lock().expect("Lock mock picker state");
        let items = request
            .items
            .iter()
            .map(|item| match item {
                gpui::MenuItem::Separator => RecordedItem {
                    name: String::new(),
                    checked: false,
                    disabled: false,
                    is_separator: true,
                    command: None,
                },
                gpui::MenuItem::Action {
                    name,
                    action,
                    checked,
                    disabled,
                    ..
                } => RecordedItem {
                    name: name.to_string(),
                    checked: *checked,
                    disabled: *disabled,
                    is_separator: false,
                    command: action.as_any().downcast_ref::<NativeMenuCommand>().cloned(),
                },
                gpui::MenuItem::Submenu(submenu) => RecordedItem {
                    name: submenu.name.to_string(),
                    checked: false,
                    disabled: submenu.disabled,
                    is_separator: false,
                    command: None,
                },
                gpui::MenuItem::SystemMenu(_) => RecordedItem {
                    name: String::new(),
                    checked: false,
                    disabled: false,
                    is_separator: false,
                    command: None,
                },
            })
            .collect();
        guard.requests.push(RecordedRequest {
            anchor: request.anchor,
            items,
            dismiss_action: request.dismiss_action,
        });
        if guard.claim {
            guard.pending_callback = Some(callback);
            true
        } else {
            false
        }
    }
}

#[derive(Clone, Debug)]
struct PickerFixtureState {
    select_open: bool,
    selected: String,
    dropdown_open: bool,
    last_command: String,
    presentation: PickerPresentation,
    searchable: bool,
}

struct PickerFixture {
    state: Arc<Mutex<PickerFixtureState>>,
}

impl PickerFixture {
    fn render(&self) -> foundation_ui_runtime::view::template_types::Html {
        let state = self.state.lock().expect("Lock fixture state").clone();
        let select = Select::new(
            "fruit-select",
            "Choose a fruit",
            SelectActions::new(
                "host:native_picker_fixture",
                "host:native_picker_fixture",
                "host:native_picker_fixture",
            ),
            vec![
                SelectOption::new("apple", "Apple"),
                SelectOption::new("banana", "Banana"),
                SelectOption::new("cherry", "Cherry").with_enabled(false),
            ],
        )
        .with_searchable(state.searchable)
        .with_presentation(state.presentation);
        let mut select_state = SelectState::with_selected(state.selected.clone());
        if state.select_open {
            select_state.open();
        }
        let select_view = select.render(&select_state, true);

        let menu = Menu::new(
            "export-menu",
            "Export",
            Button::new(
                "export-menu-trigger",
                "Export",
                "host:native_picker_fixture",
            )
            .with_value("export-menu"),
            vec![
                MenuEntry::Command(MenuCommand::new(
                    "export-csv",
                    "Export CSV",
                    "host:native_picker_fixture",
                    "cmd:csv",
                )),
                MenuEntry::Separator,
                MenuEntry::Command(
                    MenuCommand::new(
                        "export-pdf",
                        "Export PDF",
                        "host:native_picker_fixture",
                        "cmd:pdf",
                    )
                    .with_enabled(false),
                ),
            ],
        )
        .with_popup_anchor("export-menu-trigger");
        let dropdown = DropdownButton::new(
            "export-dropdown",
            Button::new("export-primary", "Run", "host:native_picker_fixture")
                .with_value("cmd:primary"),
            menu,
        )
        .with_presentation(state.presentation)
        .render(state.dropdown_open);

        html! {
            <Stack id="native-picker-root" padding="16" spacing="12">
                <Text id="selected-output">{state.selected}</Text>
                <Text id="command-output">{state.last_command}</Text>
                {select_view}
                {dropdown}
            </Stack>
        }
    }
}

#[foundation_ui_runtime::view_defaults(name = "native_picker_fixture")]
impl RenderPlatform for PickerFixture {
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        if event.event_name == "tap" {
            let mut state = self.state.lock().expect("Lock fixture state");
            match event.input_value.as_str() {
                "open" => state.select_open = true,
                "close" => state.select_open = false,
                "apple" | "banana" | "cherry" => {
                    state.selected = event.input_value;
                    state.select_open = false;
                }
                "export-menu" => state.dropdown_open = !state.dropdown_open,
                "cmd:csv" | "cmd:pdf" | "cmd:primary" => {
                    state.last_command = event.input_value;
                    state.dropdown_open = false;
                }
                _ => {}
            }
        }
        index_content(ctx, self.render()).await
    }
}

fn build_fixture(
    presentation: PickerPresentation,
    searchable: bool,
) -> (Arc<NativeCore>, DesktopView, Arc<Mutex<PickerFixtureState>>) {
    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    let state = Arc::new(Mutex::new(PickerFixtureState {
        select_open: false,
        selected: "apple".into(),
        dropdown_open: false,
        last_command: "none".into(),
        presentation,
        searchable,
    }));
    let mut actions = ActionRegistry::new();
    actions
        .register(PickerFixture {
            state: Arc::clone(&state),
        })
        .expect("Register native picker fixture");
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
    let bytes =
        foundation_core::valtron::block_on_future_scoped(core.open_index::<PickerFixture>())
            .expect("Open native picker fixture");
    let limits = WireLimits::default();
    let frame = OwnedFrame::new(bytes, &limits).expect("Verify native picker frame");
    let view = DesktopView::from_frame(&frame, &limits).expect("Mount native picker view");
    (core, view, state)
}

// WHY: BuiltIn Select and DropdownButton must never invoke NativePickerBackend.
#[cfg(feature = "desktop-headless-tests")]
#[test]
fn builtin_select_and_dropdown_never_invoke_native_picker_backend() {
    use foundation_ui_native::desktop::{HeadlessDesktop, px, size};

    let (core, view, _) = build_fixture(PickerPresentation::BuiltIn, false);
    let backend = Arc::new(MockNativePickerBackend::claiming());
    let mut host = HeadlessDesktop::open_with_core(view, Some(core), size(px(800.0), px(600.0)));
    host.set_native_picker_backend(Arc::clone(&backend) as _);

    assert!(host.invoke_named("fruit-select-trigger"));
    host.redraw();
    assert_eq!(backend.request_count(), 0);
    assert!(host.active_native_popup().is_none());
    assert!(
        host.named_bounds("fruit-select-menu").is_some(),
        "BuiltIn Select popup must render via GPUI overlay"
    );

    assert!(host.invoke_named("export-menu-trigger"));
    host.redraw();
    assert_eq!(backend.request_count(), 0);
    assert!(host.active_native_popup().is_none());
    assert!(
        host.named_bounds("export-menu-entries").is_some(),
        "BuiltIn DropdownButton popup must render via GPUI overlay"
    );
}

// WHY: Native Select must project options, suppress custom popup, dispatch Selected, and handle Dismissed.
#[cfg(feature = "desktop-headless-tests")]
#[test]
fn native_select_projects_suppresses_dispatches_and_dismisses() {
    use foundation_ui_native::desktop::{HeadlessDesktop, px, size};

    let (core, view, _) = build_fixture(PickerPresentation::Native, false);
    let backend = Arc::new(MockNativePickerBackend::claiming());
    let mut host = HeadlessDesktop::open_with_core(view, Some(core), size(px(800.0), px(600.0)));
    host.set_native_picker_backend(Arc::clone(&backend) as _);

    assert!(host.invoke_named("fruit-select-trigger"));
    host.redraw();
    assert_eq!(backend.request_count(), 1);
    assert_eq!(
        backend.last_request_anchor().as_deref(),
        Some("fruit-select-trigger")
    );
    assert_eq!(
        backend.last_request_dismiss_action().as_deref(),
        Some("host:native_picker_fixture")
    );
    assert_eq!(
        backend.last_request_items(),
        vec![
            ("Apple".into(), true, false, false),
            ("Banana".into(), false, false, false),
            ("Cherry".into(), false, true, false),
        ]
    );
    assert_eq!(
        host.active_native_popup().as_deref(),
        Some("fruit-select-trigger")
    );
    assert!(
        host.named_bounds("fruit-select-menu").is_none(),
        "Claimed native Select must suppress custom GPUI popup"
    );

    // Select "Banana" through the native picker callback.
    let banana_cmd = backend
        .command_for_index(1)
        .expect("Read Banana NativeMenuCommand");
    assert!(backend.resolve_pending(NativePickerOutcome::Selected(banana_cmd)));
    host.redraw();
    assert_eq!(
        host.named_text("selected-output").as_deref(),
        Some("banana")
    );
    assert!(host.active_native_popup().is_none());

    // Open again and dismiss without selecting an item.
    assert!(host.invoke_named("fruit-select-trigger"));
    host.redraw();
    assert_eq!(backend.request_count(), 2);
    assert_eq!(
        host.active_native_popup().as_deref(),
        Some("fruit-select-trigger")
    );
    assert!(backend.resolve_pending(NativePickerOutcome::Dismissed));
    host.redraw();
    assert!(host.active_native_popup().is_none());
    assert!(host.named_bounds("fruit-select-menu").is_none());
}

// WHY: Native DropdownButton must project menu entries, suppress custom popup, and dispatch selection or dismissal.
#[cfg(feature = "desktop-headless-tests")]
#[test]
fn native_dropdown_button_projects_suppresses_dispatches_and_dismisses() {
    use foundation_ui_native::desktop::{HeadlessDesktop, px, size};

    let (core, view, _) = build_fixture(PickerPresentation::Native, false);
    let backend = Arc::new(MockNativePickerBackend::claiming());
    let mut host = HeadlessDesktop::open_with_core(view, Some(core), size(px(800.0), px(600.0)));
    host.set_native_picker_backend(Arc::clone(&backend) as _);

    assert!(host.invoke_named("export-menu-trigger"));
    host.redraw();
    assert_eq!(backend.request_count(), 1);
    assert_eq!(
        backend.last_request_anchor().as_deref(),
        Some("export-menu-trigger")
    );
    assert_eq!(
        backend.last_request_items(),
        vec![
            ("Export CSV".into(), false, false, false),
            (String::new(), false, false, true),
            ("Export PDF".into(), false, true, false),
        ]
    );
    assert_eq!(
        host.active_native_popup().as_deref(),
        Some("export-menu-trigger")
    );
    assert!(
        host.named_bounds("export-menu-entries").is_none(),
        "Claimed native DropdownButton must suppress custom GPUI popup"
    );

    let csv_cmd = backend
        .command_for_index(0)
        .expect("Read Export CSV NativeMenuCommand");
    assert!(backend.resolve_pending(NativePickerOutcome::Selected(csv_cmd)));
    host.redraw();
    assert_eq!(
        host.named_text("command-output").as_deref(),
        Some("cmd:csv")
    );
    assert!(host.active_native_popup().is_none());

    // Open again and dismiss without selecting an item.
    assert!(host.invoke_named("export-menu-trigger"));
    host.redraw();
    assert_eq!(backend.request_count(), 2);
    assert!(backend.resolve_pending(NativePickerOutcome::Dismissed));
    host.redraw();
    assert!(host.active_native_popup().is_none());
    assert!(host.named_bounds("export-menu-entries").is_none());
}

// WHY: Searchable Select popups must fall back to BuiltIn so live search typing stays available.
#[cfg(feature = "desktop-headless-tests")]
#[test]
fn searchable_native_select_falls_back_to_builtin_overlay() {
    use foundation_ui_native::desktop::{HeadlessDesktop, px, size};

    let (core, view, _) = build_fixture(PickerPresentation::Native, true);
    let backend = Arc::new(MockNativePickerBackend::claiming());
    let mut host = HeadlessDesktop::open_with_core(view, Some(core), size(px(800.0), px(600.0)));
    host.set_native_picker_backend(Arc::clone(&backend) as _);

    assert!(host.invoke_named("fruit-select-trigger"));
    host.redraw();
    assert_eq!(backend.request_count(), 0);
    assert!(host.active_native_popup().is_none());
    assert!(
        host.named_bounds("fruit-select-menu").is_some(),
        "Searchable native Select must render its built-in GPUI popup"
    );
}

// WHY: FallbackNativePickerBackend must render custom GPUI popups unchanged.
#[cfg(feature = "desktop-headless-tests")]
#[test]
fn fallback_native_picker_backend_renders_custom_popup_unchanged() {
    use foundation_ui_native::desktop::{HeadlessDesktop, px, size};

    let (core, view, _) = build_fixture(PickerPresentation::Native, false);
    let mut host = HeadlessDesktop::open_with_core(view, Some(core), size(px(800.0), px(600.0)));
    host.set_native_picker_backend(Arc::new(FallbackNativePickerBackend));

    assert!(host.invoke_named("fruit-select-trigger"));
    host.redraw();
    assert!(host.active_native_popup().is_none());
    assert!(
        host.named_bounds("fruit-select-menu").is_some(),
        "Fallback backend must render custom Select popup unchanged"
    );

    assert!(host.invoke_named("export-menu-trigger"));
    host.redraw();
    assert!(host.active_native_popup().is_none());
    assert!(
        host.named_bounds("export-menu-entries").is_some(),
        "Fallback backend must render custom DropdownButton popup unchanged"
    );
}

#[derive(Default)]
struct MockDialogBackend {
    invocations: Mutex<Vec<String>>,
    open_file_reply: Mutex<Option<String>>,
    open_files_reply: Mutex<Vec<String>>,
    open_folder_reply: Mutex<Option<String>>,
    save_file_reply: Mutex<Option<String>>,
    open_image_reply: Mutex<Option<String>>,
    color_reply: Mutex<Option<String>>,
    font_reply: Mutex<Option<String>>,
}

impl MockDialogBackend {
    fn configured() -> Self {
        Self {
            invocations: Mutex::new(Vec::new()),
            open_file_reply: Mutex::new(Some("/tmp/demo.txt".into())),
            open_files_reply: Mutex::new(vec!["/tmp/a.txt".into(), "/tmp/b.txt".into()]),
            open_folder_reply: Mutex::new(Some("/tmp/workspace".into())),
            save_file_reply: Mutex::new(Some("/tmp/export.txt".into())),
            open_image_reply: Mutex::new(Some("/tmp/photo.png".into())),
            color_reply: Mutex::new(Some("#FF3366".into())),
            font_reply: Mutex::new(Some("Helvetica 18pt".into())),
        }
    }

    fn record(&self, kind: &str, anchor: &str) {
        if let Ok(mut guard) = self.invocations.lock() {
            guard.push(format!("{kind}:{anchor}"));
        }
    }

    fn invocations(&self) -> Vec<String> {
        self.invocations
            .lock()
            .map_or_else(|_| Vec::new(), |guard| guard.clone())
    }
}

impl NativePickerBackend for MockDialogBackend {
    fn present_dropdown(
        &self,
        _request: NativeMenuRequest,
        _callback: Box<dyn FnOnce(NativePickerOutcome) + Send>,
    ) -> bool {
        false
    }

    fn present_open_file(
        &self,
        anchor: &str,
        _extensions: &[String],
        callback: Box<dyn FnOnce(Option<String>) + Send>,
    ) -> bool {
        self.record("open_file", anchor);
        let reply = self.open_file_reply.lock().ok().and_then(|g| g.clone());
        callback(reply);
        true
    }

    fn present_open_files(
        &self,
        anchor: &str,
        _extensions: &[String],
        callback: Box<dyn FnOnce(Vec<String>) + Send>,
    ) -> bool {
        self.record("open_files", anchor);
        let reply = self
            .open_files_reply
            .lock()
            .map_or_else(|_| Vec::new(), |g| g.clone());
        callback(reply);
        true
    }

    fn present_open_folder(
        &self,
        anchor: &str,
        callback: Box<dyn FnOnce(Option<String>) + Send>,
    ) -> bool {
        self.record("open_folder", anchor);
        let reply = self.open_folder_reply.lock().ok().and_then(|g| g.clone());
        callback(reply);
        true
    }

    fn present_save_file(
        &self,
        anchor: &str,
        default_name: Option<&str>,
        callback: Box<dyn FnOnce(Option<String>) + Send>,
    ) -> bool {
        self.record("save_file", default_name.unwrap_or(anchor));
        let reply = self.save_file_reply.lock().ok().and_then(|g| g.clone());
        callback(reply);
        true
    }

    fn present_open_image(
        &self,
        anchor: &str,
        callback: Box<dyn FnOnce(Option<String>) + Send>,
    ) -> bool {
        self.record("open_image", anchor);
        let reply = self.open_image_reply.lock().ok().and_then(|g| g.clone());
        callback(reply);
        true
    }

    fn present_color_panel(
        &self,
        anchor: &str,
        initial_hex: Option<&str>,
        callback: Box<dyn FnOnce(Option<String>) + Send>,
    ) -> bool {
        self.record("color_panel", initial_hex.unwrap_or(anchor));
        let reply = self.color_reply.lock().ok().and_then(|g| g.clone());
        callback(reply);
        true
    }

    fn present_font_panel(
        &self,
        anchor: &str,
        initial_font: Option<&str>,
        callback: Box<dyn FnOnce(Option<String>) + Send>,
    ) -> bool {
        self.record("font_panel", initial_font.unwrap_or(anchor));
        let reply = self.font_reply.lock().ok().and_then(|g| g.clone());
        callback(reply);
        true
    }
}

#[derive(Default)]
struct DialogFixtureState {
    last_value: String,
}

struct DialogFixture {
    state: Arc<Mutex<DialogFixtureState>>,
}

impl DialogFixture {
    fn render(&self) -> foundation_ui_runtime::view::template_types::Html {
        let value = self
            .state
            .lock()
            .expect("Lock dialog fixture state")
            .last_value
            .clone();
        let open_file = NativePicker::new(
            "dlg-open-file",
            "Open File",
            NativePickerKind::OpenFile,
            "host:native_dialog_fixture",
        )
        .render(true);
        let open_files = NativePicker::new(
            "dlg-open-files",
            "Open Files",
            NativePickerKind::OpenFiles,
            "host:native_dialog_fixture",
        )
        .render(true);
        let open_folder = NativePicker::new(
            "dlg-open-folder",
            "Open Folder",
            NativePickerKind::OpenFolder,
            "host:native_dialog_fixture",
        )
        .render(true);
        let save_file = NativePicker::new(
            "dlg-save-file",
            "Save File",
            NativePickerKind::SaveFile,
            "host:native_dialog_fixture",
        )
        .with_value("report.txt")
        .render(true);
        let open_image = NativePicker::new(
            "dlg-open-image",
            "Open Image",
            NativePickerKind::OpenImage,
            "host:native_dialog_fixture",
        )
        .render(true);
        let color_panel = NativePicker::new(
            "dlg-color",
            "Color Panel",
            NativePickerKind::ColorPanel,
            "host:native_dialog_fixture",
        )
        .with_value("#112233")
        .render(true);
        let font_panel = NativePicker::new(
            "dlg-font",
            "Font Panel",
            NativePickerKind::FontPanel,
            "host:native_dialog_fixture",
        )
        .with_value("SF Pro 14pt")
        .render(true);

        html! {
            <Stack id="native-dialog-root" padding="16" spacing="8">
                <Text id="dialog-result">{value}</Text>
                {open_file}
                {open_files}
                {open_folder}
                {save_file}
                {open_image}
                {color_panel}
                {font_panel}
            </Stack>
        }
    }
}

#[foundation_ui_runtime::view_defaults(name = "native_dialog_fixture")]
impl RenderPlatform for DialogFixture {
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        if event.event_name == "tap" {
            let mut state = self.state.lock().expect("Lock dialog fixture state");
            state.last_value = event.input_value;
        }
        index_content(ctx, self.render()).await
    }
}

// WHY: All seven NativePicker dialog kinds must dispatch through NativePickerBackend and return results in EventInput.value.
#[cfg(feature = "desktop-headless-tests")]
#[test]
fn native_picker_dialogs_dispatch_through_backend_and_deliver_values() {
    use foundation_ui_native::desktop::{HeadlessDesktop, px, size};

    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    let state = Arc::new(Mutex::new(DialogFixtureState {
        last_value: "none".into(),
    }));
    let mut actions = ActionRegistry::new();
    actions
        .register(DialogFixture {
            state: Arc::clone(&state),
        })
        .expect("Register native dialog fixture");
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
    let bytes =
        foundation_core::valtron::block_on_future_scoped(core.open_index::<DialogFixture>())
            .expect("Open native dialog fixture");
    let limits = WireLimits::default();
    let frame = OwnedFrame::new(bytes, &limits).expect("Verify native dialog frame");
    let view = DesktopView::from_frame(&frame, &limits).expect("Mount native dialog view");

    let backend = Arc::new(MockDialogBackend::configured());
    let mut host = HeadlessDesktop::open_with_core(view, Some(core), size(px(800.0), px(600.0)));
    host.set_native_picker_backend(Arc::clone(&backend) as _);

    let cases = [
        ("dlg-open-file", "/tmp/demo.txt"),
        ("dlg-open-files", "/tmp/a.txt\n/tmp/b.txt"),
        ("dlg-open-folder", "/tmp/workspace"),
        ("dlg-save-file", "/tmp/export.txt"),
        ("dlg-open-image", "/tmp/photo.png"),
        ("dlg-color", "#FF3366"),
        ("dlg-font", "Helvetica 18pt"),
    ];

    for (button_id, expected_value) in cases {
        assert!(host.invoke_named(button_id), "Invoke {button_id}");
        host.redraw();
        assert_eq!(
            host.named_text("dialog-result").as_deref(),
            Some(expected_value),
            "Unexpected value for {button_id}"
        );
    }

    assert_eq!(
        backend.invocations(),
        vec![
            "open_file:dlg-open-file",
            "open_files:dlg-open-files",
            "open_folder:dlg-open-folder",
            "save_file:report.txt",
            "open_image:dlg-open-image",
            "color_panel:#112233",
            "font_panel:SF Pro 14pt",
        ]
    );
}
