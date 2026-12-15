//! Check modal traversal with a host fixture.

use foundation_core::valtron::valtron_test;
use foundation_ui::components::{messages::SELECTABLE_DOCUMENT_CLASS, Dialog};
use foundation_ui_native::{
    desktop::{px, DesktopView, HeadlessDesktop},
    NativeCore, NativePlatform,
};
use foundation_ui_runtime::{
    action,
    action::{ActionRegistry, ActionResult, Context, Interaction},
    view::{full_view, ViewIds},
};

#[action(host)]
async fn dialog_focus_fixture(ctx: &Context, _event: Interaction<()>) -> ActionResult {
    let content = foundation_ui_runtime::html! {
        <Stack class={SELECTABLE_DOCUMENT_CLASS}>
            <Stack hidden="true"><Text id="hidden-message">Hidden</Text></Stack>
            <Text id="unavailable-message" enabled="false">Unavailable</Text>
            <Text id="first-message">First</Text>
            <Text id="last-message">Last</Text>
        </Stack>
    };
    let modal = Dialog::new("messages", "Messages").render(content);
    let root = foundation_ui_runtime::html! { <Stack>{modal}</Stack> };
    full_view(ctx, ctx.receiver(), &root, None::<&()>)
}

#[valtron_test]
async fn modal_traversal_skips_hidden_and_disabled_messages() {
    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    let mut actions = ActionRegistry::new();
    actions.register(dialog_focus_fixture).unwrap();
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
    let view = DesktopView::from_action(&core, "host:dialog_focus_fixture".to_owned())
        .await
        .unwrap();
    let mut app = HeadlessDesktop::open_with_core(view, Some(core), gpui::size(px(640.), px(480.)));
    assert_eq!(app.focused_name().as_deref(), Some("first-message"));
    for (key, expected) in [
        ("shift-tab", "last-message"),
        ("tab", "first-message"),
        ("tab", "last-message"),
    ] {
        app.press_key(key);
        assert_eq!(app.focused_name().as_deref(), Some(expected));
    }
}

fn enter(app: &mut HeadlessDesktop, target: &str) {
    assert!(app.enter_named(target), "Activate {target}");
    app.redraw();
    assert_eq!(app.surface_error(), None);
}

fn click(app: &mut HeadlessDesktop, target: &str) {
    let center = app
        .named_bounds(target)
        .unwrap_or_else(|| panic!("Measure {target}"))
        .center();
    app.pointer_press(center);
    app.pointer_release(center);
    app.redraw();
    assert_eq!(app.surface_error(), None);
}

fn read_label(app: &HeadlessDesktop, label: &str) {
    let tree = app
        .current_accessibility_tree()
        .expect("Read the desktop accessibility tree");
    assert!(tree.contains(label), "Read {label}");
}

#[valtron_test]
async fn dialog_examples_expose_expected_accessibility_labels() {
    for server in [false, true] {
        let mut app = crate::explorer(server).await;
        enter(&mut app, "Dialog");
        click(&mut app, "dialog-open");
        read_label(&app, "Date of Birth");
        enter(&mut app, "dialog-other-open");
        read_label(&app, "Other Dialog");
        app.press_key("escape");
        click(&mut app, "dialog-close");
        enter(&mut app, "dialog-open");
        read_label(&app, "Example dialog");
        enter(&mut app, "dialog-confirm");
        for (target, label, close) in [
            ("dialog-untitled", "Dialog without Title", "escape"),
            ("dialog-custom", "Restart Now", "dialog-close"),
            ("dialog-scroll", "Dialog with scrollbar", "escape"),
            ("dialog-table", "Dialog with Table", "escape"),
            ("dialog-text", "Select this message.", "dialog-confirm"),
        ] {
            enter(&mut app, target);
            read_label(&app, label);
            match close {
                "escape" => app.press_key(close),
                "dialog-close" => {
                    app.press_key("escape");
                    click(&mut app, close);
                    enter(&mut app, target);
                    read_label(&app, label);
                    enter(&mut app, "dialog-confirm");
                }
                _ => enter(&mut app, close),
            }
        }
    }
}

#[valtron_test]
async fn wheel_keeps_the_footer_and_home_end_restore_row_bounds() {
    for server in [false, true] {
        let mut app = crate::explorer(server).await;
        enter(&mut app, "Dialog");
        for screen in [1320., 640.] {
            app.resize(gpui::size(px(screen), px(720.)));
            enter(&mut app, "dialog-scroll");
            read_label(&app, "Dialog with scrollbar");
            let viewport = app
                .named_bounds("dialog-rows")
                .expect("Measure the viewport");
            let first = app.named_bounds("dialog-row-1").expect("Measure row 1");
            assert!(app
                .named_bounds("dialog-row-14")
                .is_none_or(|row| row.bottom() > viewport.bottom()));
            let footer = app.named_bounds("dialog-confirm").expect("Measure Confirm");

            crate::simulated_dialog::wheel_rows(&mut app, viewport);
            let last = app.named_bounds("dialog-row-14").expect("Measure row 14");
            assert!(last.top() >= viewport.top() && last.bottom() <= viewport.bottom());
            assert_eq!(app.named_bounds("dialog-confirm"), Some(footer));
            app.press_key("home");
            assert_eq!(app.named_bounds("dialog-row-1"), Some(first));
            app.press_key("end");
            assert_eq!(app.named_bounds("dialog-row-14"), Some(last));
            app.press_key("tab");
            assert_eq!(app.named_bounds("dialog-row-14"), Some(last));
            click(&mut app, "dialog-confirm");
        }
    }
}

#[valtron_test]
async fn styled_dialogs_paint_centered_surfaces_and_expected_insets() {
    for server in [false, true] {
        let mut app = crate::explorer(server).await;
        enter(&mut app, "Dialog");
        for screen in [1320., 640.] {
            app.resize(gpui::size(px(screen), px(720.)));
            for (target, width, inset, label) in [
                ("dialog-padding", 480., 40., "Custom Dialog Title"),
                ("dialog-style", 480., 24., "Custom Dialog Title"),
                ("dialog-width", 400., 16., "Done"),
            ] {
                enter(&mut app, target);
                read_label(&app, label);
                let body = app
                    .named_bounds("dialog-content")
                    .expect("Measure the dialog body");
                let left = (screen - width) / 2.;
                let expected =
                    gpui::Bounds::new(gpui::point(px(left), px(0.)), gpui::size(px(width), px(0.)))
                        .scale(app.scale_factor());
                assert!(
                    app.painted_quads().iter().any(|quad| {
                        quad.bounds.size.width == expected.size.width
                            && quad.bounds.left() == expected.left()
                    }),
                    "Paint the centered {target} surface"
                );
                assert!(
                    (body.left() - px(left + inset)).abs() <= px(1.),
                    "{target} inset at {screen}: {body:?}"
                );
                if target == "dialog-width" {
                    click(&mut app, "dialog-confirm");
                } else {
                    enter(&mut app, "dialog-close");
                }
            }
        }
    }
}
