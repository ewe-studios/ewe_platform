//! Check menu controls through desktop actions without creating a window.

use std::sync::{Arc, Mutex};

use foundation_core::valtron::valtron_test;
use foundation_ui::{
    components::{
        menus::{AppMenuBar, DropdownButton, Menu, MenuCommand, MenuEntry, NativeMenu},
        Button,
    },
    gpui::NativeMenuCommand,
};
use foundation_ui_native::{
    desktop::{DesktopNode, DesktopView},
    NativeCore, NativePlatform,
};
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction},
    html,
    view::{index_content, template_types::Html, RenderPlatform, ViewIds},
};
use foundation_ui_wire::{OwnedFrame, WireLimits};

use super::named;

#[derive(Clone, Copy)]
enum Kind {
    Menu,
    Native,
    Split,
    LockedSplit,
    #[cfg(feature = "desktop-headless-tests")]
    Keyboard,
    #[cfg(feature = "desktop-headless-tests")]
    AppBar,
}

struct MenuFixture(Mutex<State>);

#[derive(Clone, Copy)]
struct State {
    kind: Kind,
    open: bool,
    nested_open: bool,
    count: usize,
    result: &'static str,
}

fn view(state: State) -> Html {
    let trigger = Button::new(
        "menu-trigger",
        "Open menu",
        "host:desktop_menu_fixture_open",
    );
    let choose = "host:desktop_menu_fixture_choose";
    let menu = match state.kind {
        Kind::Menu => Menu::new(
            "menu",
            "Commands",
            trigger,
            vec![MenuEntry::Command(MenuCommand::new(
                "search-menu-item",
                "Search",
                choose,
                "search",
            ))],
        )
        .render(state.open),
        Kind::Native => native_menu_definition().render(state.open),
        #[cfg(feature = "desktop-headless-tests")]
        Kind::Keyboard => {
            let nested = Menu::new(
                "workspace-commands",
                "Workspace commands",
                Button::new(
                    "workspace-trigger",
                    "Workspace",
                    "host:desktop_menu_fixture_open",
                )
                .with_value("workspace"),
                vec![MenuEntry::Command(MenuCommand::new(
                    "search-menu-item",
                    "Search",
                    choose,
                    "search",
                ))],
            );
            NativeMenu::new(Menu::new(
                "commands",
                "Commands",
                trigger,
                vec![
                    MenuEntry::Command(
                        MenuCommand::new("locked-menu-item", "Locked", choose, "locked")
                            .with_enabled(false),
                    ),
                    MenuEntry::Submenu(nested, state.nested_open),
                ],
            ))
            .render(state.open)
        }

        #[cfg(feature = "desktop-headless-tests")]
        Kind::AppBar => {
            let bar = app_menu_bar_fixture(Some(1)).render();
            let result = state.result;
            let count = state.count.to_string();
            return html! {
                <Stack id="app-bar-fixture">
                    {bar}
                    <Button id="outside-focus" class="button-passive">Outside</Button>
                    <Text id="result">{result}</Text>
                    <Text id="count">{count}</Text>
                </Stack>
            };
        }
        Kind::Split | Kind::LockedSplit => {
            let options = Menu::new(
                "export-menu",
                "Formats",
                trigger,
                vec![MenuEntry::Command(MenuCommand::new(
                    "pdf-menu-item",
                    "PDF",
                    choose,
                    "pdf",
                ))],
            );
            DropdownButton::new(
                "split-export",
                Button::new(
                    "primary-export",
                    "Export",
                    "host:desktop_menu_fixture_default_export",
                ),
                options,
            )
            .with_enabled(matches!(state.kind, Kind::Split))
            .render(state.open)
        }
    };
    let result = state.result;
    let count = state.count.to_string();
    html! { <Stack id="menu-fixture">{menu}<Text id="result">{result}</Text><Text id="count">{count}</Text></Stack> }
}

fn native_menu() -> gpui::Menu {
    native_menu_definition().as_gpui_menu()
}

fn native_menu_definition() -> NativeMenu {
    let opener = "host:desktop_menu_fixture_open";
    let choose = "host:desktop_menu_fixture_choose";
    let formats = Menu::new(
        "formats",
        "Formats",
        Button::new("formats-trigger", "Formats", opener),
        vec![
            MenuEntry::Command(
                MenuCommand::new("pdf-menu-item", "PDF", choose, "pdf").with_checked(true),
            ),
            MenuEntry::Command(
                MenuCommand::new("locked-menu-item", "Locked", choose, "locked")
                    .with_enabled(false),
            ),
        ],
    );
    NativeMenu::new(Menu::new(
        "native-menu",
        "Export",
        Button::new("menu-trigger", "Open menu", opener),
        vec![MenuEntry::Submenu(formats, true)],
    ))
}

struct Index;
struct OpenMenu;
struct Choose;
struct DefaultExport;

#[foundation_ui_runtime::view_defaults(name = "desktop_menu_fixture")]
impl RenderPlatform for Index {
    async fn web(&self, ctx: &Context, _: Interaction<()>) -> ActionResult {
        let fixture = ctx.get::<MenuFixture>().expect("Get menu state");
        let state = *fixture.0.lock().expect("Read menu state");
        index_content(ctx, view(state)).await
    }
}

#[foundation_ui_runtime::view_defaults(name = "desktop_menu_fixture_open")]
impl RenderPlatform for OpenMenu {
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        update(ctx, |state| {
            if event.input_value == "workspace" {
                state.nested_open = !state.nested_open;
            } else {
                state.open = !state.open;
                state.nested_open = false;
            }
        })
        .await
    }
}

#[foundation_ui_runtime::view_defaults(name = "desktop_menu_fixture_choose")]
impl RenderPlatform for Choose {
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        update(ctx, |state| {
            state.open = false;
            state.nested_open = false;
            state.count += 1;
            state.result = match event.input_value.as_str() {
                "search" => "Search selected",
                "pdf" => "PDF selected",
                _ => "Unexpected selection",
            };
        })
        .await
    }
}

#[foundation_ui_runtime::view_defaults(name = "desktop_menu_fixture_default_export")]
impl RenderPlatform for DefaultExport {
    async fn web(&self, ctx: &Context, _: Interaction<()>) -> ActionResult {
        update(ctx, |state| {
            state.count += 1;
            state.result = "Current view exported";
        })
        .await
    }
}

async fn update(ctx: &Context, edit: impl FnOnce(&mut State) + Send) -> ActionResult {
    let fixture = ctx.get::<MenuFixture>().expect("Get menu state");
    let state = {
        let mut state = fixture.0.lock().expect("Change menu state");
        edit(&mut state);
        *state
    };
    index_content(ctx, view(state)).await
}

async fn mount(kind: Kind) -> (Arc<NativeCore>, DesktopView) {
    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    ctx.store(MenuFixture(Mutex::new(State {
        kind,
        open: false,
        nested_open: false,
        count: 0,
        result: "Ready",
    })));
    let mut actions = ActionRegistry::new();
    actions.register(Index).unwrap();
    actions.register(OpenMenu).unwrap();
    actions.register(Choose).unwrap();
    actions.register(DefaultExport).unwrap();
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
    let bytes = core
        .open_index::<Index>()
        .await
        .expect("Open the menu fixture");
    (core, decode(bytes))
}

fn decode(bytes: Vec<u8>) -> DesktopView {
    let limits = WireLimits::default();
    let frame = OwnedFrame::new(bytes, &limits).expect("Read a native menu frame");
    DesktopView::from_frame(&frame, &limits).expect("Mount the desktop menu frame")
}

async fn press(core: &NativeCore, control: &DesktopNode) -> DesktopView {
    let (action, event) = control
        .tap_action()
        .expect("Find the named command binding");
    let result = core
        .trigger(action.into(), event)
        .await
        .expect("Dispatch the menu action");
    decode(result.expect("Receive the updated menu"))
}

// WHY: Opening a menu must not invoke the command that it contains.
// WHAT: Open the menu, dispatch Search once, and close the menu with its result visible.
#[valtron_test]
async fn menu_opens_then_dispatches_one_named_command() {
    let (core, closed) = mount(Kind::Menu).await;
    let trigger = named(closed.root(), "menu-trigger").expect("Find the menu trigger");
    let open = press(&core, trigger).await;
    assert_eq!(named(open.root(), "count").unwrap().text(), Some("0"));
    let search = named(open.root(), "search-menu-item").expect("Find the Search command");
    let closed = press(&core, search).await;
    assert_eq!(
        named(closed.root(), "result").unwrap().text(),
        Some("Search selected")
    );
    assert_eq!(named(closed.root(), "count").unwrap().text(), Some("1"));
    assert!(named(closed.root(), "search-menu-item").is_none());
}

// WHY: The system menu and its desktop fallback must dispatch the same nested command.
// WHAT: Compare their native action identities and verify that a disabled row dispatches nothing.
#[valtron_test]
async fn native_menu_keeps_nested_commands_and_disables_locked_entries() {
    let command = {
        let projected = native_menu();
        let empty = NativeMenu::new(Menu::new(
            "empty-menu",
            "Empty",
            Button::new("empty-trigger", "Empty", "host:desktop_menu_fixture_open"),
            vec![],
        ))
        .as_gpui_menu();
        assert!(empty.disabled);
        assert!(empty.items.is_empty());
        let [gpui::MenuItem::Submenu(formats)] = projected.items.as_slice() else {
            panic!("Expected the system Formats submenu");
        };
        let [gpui::MenuItem::Action {
            action,
            checked: true,
            disabled: false,
            ..
        }, gpui::MenuItem::Action { disabled: true, .. }] = formats.items.as_slice()
        else {
            panic!("Expected one enabled and one disabled system menu item");
        };
        (&**action as &dyn std::any::Any)
            .downcast_ref::<NativeMenuCommand>()
            .expect("Find the named native command")
            .clone()
    };
    let (core, closed) = mount(Kind::Native).await;
    let open = press(&core, named(closed.root(), "menu-trigger").unwrap()).await;
    let pdf = named(open.root(), "pdf-menu-item").expect("Find the fallback PDF command");
    assert_eq!(
        pdf.tap_action().unwrap().0,
        "host:desktop_menu_fixture_choose"
    );
    assert!(named(open.root(), "locked-menu-item")
        .unwrap()
        .tap_action()
        .is_none());
    let (action, input) = closed
        .native_menu_action(&command)
        .expect("Resolve the native menu command");
    assert_eq!(input.value, "pdf");
    let bytes = core
        .trigger(action.into(), input)
        .await
        .expect("Dispatch the native menu command")
        .expect("Receive the result");
    let after = decode(bytes);
    assert_eq!(
        named(after.root(), "result").unwrap().text(),
        Some("PDF selected")
    );
    assert_eq!(named(after.root(), "count").unwrap().text(), Some("1"));
}

// WHY: A split button needs separate actions for the main button and the chevron.
// WHAT: Export once, open formats without exporting again, and then choose the report format.
#[valtron_test]
async fn dropdown_button_keeps_primary_action_and_menu_trigger_separate() {
    let (core, closed) = mount(Kind::Split).await;
    let export = named(closed.root(), "primary-export").expect("Find primary Export");
    let after_default = press(&core, export).await;
    assert_eq!(
        named(after_default.root(), "result").unwrap().text(),
        Some("Current view exported")
    );
    let dropdown =
        named(after_default.root(), "menu-trigger").expect("Find the separate format trigger");
    let open = press(&core, dropdown).await;
    assert_eq!(named(open.root(), "count").unwrap().text(), Some("1"));
    let after_format = press(&core, named(open.root(), "pdf-menu-item").unwrap()).await;
    assert_eq!(
        named(after_format.root(), "result").unwrap().text(),
        Some("PDF selected")
    );
    assert_eq!(
        named(after_format.root(), "count").unwrap().text(),
        Some("2")
    );
    let (_, locked) = mount(Kind::LockedSplit).await;
    assert!(named(locked.root(), "primary-export")
        .unwrap()
        .tap_action()
        .is_none());
    assert!(named(locked.root(), "menu-trigger")
        .unwrap()
        .tap_action()
        .is_none());
}

#[cfg(feature = "desktop-headless-tests")]
#[valtron_test]
async fn nested_menu_keys_restore_focus_and_share_the_shortcut_action() {
    use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
    let (core, view) = mount(Kind::Keyboard).await;
    let mut host = HeadlessDesktop::open_with_core(view, Some(core), size(px(400.0), px(260.0)));
    host.bind_key(gpui::KeyBinding::new(
        "ctrl-f",
        NativeMenuCommand::new(
            "search-menu-item".into(),
            "host:desktop_menu_fixture_choose".into(),
            "search".into(),
        ),
        None,
    ));

    assert!(host.focus_named("menu-trigger"));
    host.press_key("down");
    host.redraw();
    assert_eq!(host.focused_name().as_deref(), Some("workspace-trigger"));
    host.press_key("right");
    host.redraw();
    assert_eq!(host.focused_name().as_deref(), Some("search-menu-item"));
    host.press_key("escape");
    host.redraw();
    assert_eq!(host.focused_name().as_deref(), Some("workspace-trigger"));
    assert_eq!(host.named_text("count").as_deref(), Some("0"));
    host.press_key("right");
    host.press_key("enter");
    host.redraw();
    assert_eq!(host.focused_name().as_deref(), Some("menu-trigger"));
    assert_eq!(
        host.named_text("result").as_deref(),
        Some("Search selected")
    );
    assert_eq!(host.named_text("count").as_deref(), Some("1"));
    host.press_key("ctrl-f");
    host.redraw();
    assert_eq!(host.focused_name().as_deref(), Some("menu-trigger"));
    assert_eq!(
        host.named_text("result").as_deref(),
        Some("Search selected")
    );
    assert_eq!(host.named_text("count").as_deref(), Some("2"));
}

// WHY: A launched native menu must use its named command and respect current availability.
// WHAT: Install its projected menu tree, then dispatch enabled and disabled actions through GPUI.
#[cfg(feature = "desktop-headless-tests")]
#[valtron_test]
async fn native_menu_installs_the_projected_menu_and_dispatches_one_nested_action() {
    use foundation_resources::BundledLaunchAssets;
    use foundation_ui_native::desktop::{px, size, HeadlessDesktop, LaunchAssets};
    use gpui::OwnedMenuItem;

    let (core, view) = mount(Kind::Native).await;
    let mut launch = LaunchAssets::new(
        BundledLaunchAssets {
            png: include_bytes!("../acceptance/hello/app/public/splash.png"),
            light: 0,
            dark: 0,
        },
        "Native menu",
    )
    .with_system_menus([native_menu()]);
    let mut host = HeadlessDesktop::open_with_core(view, Some(core), size(px(640.), px(360.)));
    host.install_system_menus(&mut launch);
    assert!(host.focus_named("menu-trigger"));
    let menus = host.system_menus();
    let [export] = menus.as_slice() else {
        panic!("Expected the desktop Export menu")
    };
    let [OwnedMenuItem::Submenu(formats)] = export.items.as_slice() else {
        panic!("Expected nested formats")
    };
    let [OwnedMenuItem::Action {
        action: enabled,
        checked: true,
        disabled: false,
        ..
    }, OwnedMenuItem::Action {
        action: locked,
        disabled: true,
        ..
    }] = formats.items.as_slice()
    else {
        panic!("Expected one checked command and one locked command")
    };
    host.dispatch_action(locked.boxed_clone());
    assert_eq!(host.named_text("count").as_deref(), Some("0"));
    host.dispatch_action(enabled.boxed_clone());
    assert_eq!(host.named_text("result").as_deref(), Some("PDF selected"));
    assert_eq!(host.named_text("count").as_deref(), Some("1"));
}

fn app_menu_bar_fixture(active: Option<usize>) -> AppMenuBar {
    let choose = "host:desktop_menu_fixture_choose";
    let sub = Menu::new(
        "language",
        "Language",
        Button::passive("language-trigger", "Language"),
        vec![MenuEntry::Command(
            MenuCommand::new("lang-fr", "Français", choose, "pdf").with_checked(true),
        )],
    );
    let file = Menu::new(
        "file",
        "File",
        Button::passive("file-trigger", "File"),
        vec![
            MenuEntry::Command(
                MenuCommand::new("open-menu-item", "Open...", choose, "search")
                    .with_shortcut("primary-o"),
            ),
            MenuEntry::Submenu(sub, false),
            MenuEntry::Separator,
            MenuEntry::Command(
                MenuCommand::new("locked-menu-item", "Locked", choose, "locked")
                    .with_enabled(false),
            ),
        ],
    );
    let edit = Menu::new(
        "edit",
        "Edit",
        Button::passive("edit-trigger", "Edit"),
        vec![MenuEntry::Command(MenuCommand::new(
            "pdf-menu-item",
            "Copy",
            choose,
            "pdf",
        ))],
    );
    AppMenuBar::new("app-bar", "Application menu", vec![file, edit]).with_active(active)
}

// WHY: Base AppMenuBar behavior must work without a renderer and keep at most one menu open.
// WHAT: Start with File open, move right once so Edit opens and File closes, then press Escape.
#[test]
fn app_menu_bar_base_moves_right_from_file_to_edit_and_escapes() {
    let mut bar = app_menu_bar_fixture(Some(0));
    assert_eq!(bar.active(), Some(0));
    assert!(bar.is_menu_open("file"));
    assert!(!bar.is_menu_open("edit"));

    assert_eq!(bar.move_right(), Some(1));
    assert_eq!(bar.active(), Some(1));
    assert!(bar.is_menu_open("edit"));
    assert!(!bar.is_menu_open("file"));

    assert!(bar.escape());
    assert_eq!(bar.active(), None);
    assert!(!bar.is_menu_open("edit"));
    assert!(!bar.is_menu_open("file"));
}

// WHY: AppMenuBar must project system menus, move between headings, restore focus on Escape,
//      respect disabled items, and route primary shortcuts through the mounted command.
// WHAT: Mount an AppMenuBar view in HeadlessDesktop and verify projection, keyboard, and shortcut.
#[cfg(feature = "desktop-headless-tests")]
#[valtron_test]
async fn app_menu_bar_projects_system_menus_and_routes_keyboard_and_shortcuts() {
    use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
    use gpui::OwnedMenuItem;

    let (core, view) = mount(Kind::AppBar).await;
    let mut host = HeadlessDesktop::open_with_core(view, Some(core), size(px(640.0), px(360.0)));
    host.redraw();

    // Verify system menus projected automatically from AppMenuBar.
    let menus = host.system_menus();
    let names: Vec<_> = menus.iter().map(|menu| menu.name.to_string()).collect();
    assert_eq!(names, vec!["File", "Edit"]);
    let [OwnedMenuItem::Action {
        disabled: false, ..
    }, OwnedMenuItem::Submenu(_), OwnedMenuItem::Separator, OwnedMenuItem::Action {
        action: locked,
        disabled: true,
        ..
    }] = menus[0].items.as_slice()
    else {
        panic!("Expected Open..., Language submenu, separator, and disabled Locked in File menu");
    };

    // Initial state: Edit is open, File is closed.
    assert!(host.named_bounds("edit-entries").is_some());
    assert!(host.named_bounds("file-entries").is_none());

    // Escape closes Edit without running any action.
    assert!(host.focus_named("edit-trigger"));
    host.press_key("escape");
    host.redraw();
    assert!(host.named_bounds("edit-entries").is_none());
    assert_eq!(host.action_count(), 0);

    // Focus Outside, click File, move right to Edit, then Escape restores focus to Outside.
    assert!(host.focus_named("outside-focus"));
    host.redraw();
    let file_pt = host.named_bounds("file-trigger").unwrap().center();
    host.pointer_press(file_pt);
    host.pointer_release(file_pt);
    host.redraw();
    assert!(host.named_bounds("file-entries").is_some());
    assert!(host.named_bounds("edit-entries").is_none());
    assert_eq!(host.action_count(), 0);

    // Clicking a submenu trigger inside File opens the submenu popup.
    let lang_pt = host.named_bounds("language-trigger").unwrap().center();
    host.pointer_press(lang_pt);
    host.pointer_release(lang_pt);
    host.redraw();
    assert!(
        host.named_bounds("lang-fr").is_some(),
        "Expected submenu item lang-fr to be visible"
    );

    host.press_key("right");
    host.redraw();
    assert!(host.named_bounds("edit-entries").is_some());
    assert!(host.named_bounds("file-entries").is_none());
    assert_eq!(host.action_count(), 0);

    host.press_key("escape");
    host.redraw();
    assert!(host.named_bounds("edit-entries").is_none());
    assert_eq!(host.focused_name().as_deref(), Some("outside-focus"));
    assert_eq!(host.action_count(), 0);

    // Disabled system menu action does nothing.
    host.dispatch_action(locked.boxed_clone());
    host.redraw();
    assert_eq!(host.action_count(), 0);

    // Primary shortcut dispatches Open... once.
    let shortcut = if cfg!(target_os = "macos") {
        "cmd-o"
    } else {
        "ctrl-o"
    };
    host.press_key(shortcut);
    host.redraw();
    assert_eq!(host.action_count(), 1);
}
