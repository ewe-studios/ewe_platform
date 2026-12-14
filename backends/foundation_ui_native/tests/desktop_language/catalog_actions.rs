//! Check the named Diff, paired scroll, and temporary palette actions.

use std::sync::Mutex;

use foundation_core::valtron::valtron_test;
use foundation_ui::components::{
    fields::{ColorPicker, RgbColor},
    messages::{Diff, DiffLine, EditorDiff},
};
use foundation_ui_native::{
    desktop::{point, px, size, DesktopView, HeadlessDesktop},
    NativeCore, NativePlatform,
};
use foundation_ui_runtime::{
    action,
    action::{ActionRegistry, ActionResult, Context, Interaction},
    html,
    view::{full_view_with_mount, template_types::Html, MountedView, ViewIds},
};
use gpui::{ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};

use super::content::{mount, FEEDBACK};

struct DiffDocument {
    diff: Diff,
    mount: Option<MountedView>,
}

fn render_diff(diff: &Diff) -> Html {
    let control = diff.render_navigation(
        "Previous change",
        "Next change",
        "host:desktop_diff_navigate",
    );
    html! { <Stack id="diff-fixture">{control}</Stack> }
}

#[action(host)]
async fn desktop_diff_index(ctx: &Context, _event: Interaction<()>) -> ActionResult {
    let state = ctx.get::<Mutex<DiffDocument>>().expect("Diff fixture");
    let mut state = state.lock().unwrap();
    let view = render_diff(&state.diff);
    state.mount = full_view_with_mount(ctx, ctx.receiver(), &view, None::<&()>)?;
    Ok(())
}

#[action(host)]
async fn desktop_diff_navigate(ctx: &Context, event: Interaction<()>) -> ActionResult {
    let state = ctx.get::<Mutex<DiffDocument>>().expect("Diff fixture");
    let mut state = state.lock().unwrap();
    let target = match event.input_value.as_str() {
        "next" => {
            assert!(state.diff.next_change().is_some());
            "changes-next"
        }
        "previous" => {
            assert!(state.diff.previous_change().is_some());
            "changes-previous"
        }
        value => panic!("Unexpected diff action {value}"),
    };
    let view = render_diff(&state.diff);
    let mount = state.mount.as_mut().expect("Mounted diff");
    assert!(mount.owns_event(target, &event));
    mount.replace_named(ctx, ctx.receiver(), "diff-fixture", &view, None::<&()>)
}

// WHY: Named diff commands must locate an edited line and skip unchanged context.
// WHAT: Move forward twice, go back, and copy the selected changed line.
#[valtron_test]
async fn catalog_actions_diff_keys_reach_and_copy_changed_lines() {
    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    ctx.store(Mutex::new(DiffDocument {
        diff: Diff::new(
            "changes",
            [
                DiffLine::context("Header"),
                DiffLine::added("New title"),
                DiffLine::context("Unchanged paragraph"),
                DiffLine::removed("Old footer"),
            ],
        ),
        mount: None,
    }));
    let mut actions = ActionRegistry::new();
    actions.register(desktop_diff_index).unwrap();
    actions.register(desktop_diff_navigate).unwrap();
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
    let view = DesktopView::from_action(&core, "host:desktop_diff_index".into())
        .await
        .unwrap();
    let state = core.host_context().get::<Mutex<DiffDocument>>().unwrap();
    let no_changes = Diff::new("changes", [DiffLine::context("Unchanged")]);
    let (_, unchanged_view, _) = mount(render_diff(&no_changes)).await;
    let mut desktop = HeadlessDesktop::open_with_core(view, Some(core), size(px(420.), px(300.)));

    assert!(desktop.focus_named("changes-next"));
    desktop.press_key("enter");
    assert_eq!(state.lock().unwrap().diff.current_change(), Some(1));
    desktop.press_key("enter");
    assert_eq!(state.lock().unwrap().diff.current_change(), Some(3));
    assert!(desktop.focus_named("changes-previous"));
    desktop.press_key("enter");
    assert_eq!(state.lock().unwrap().diff.current_change(), Some(1));
    assert_eq!(
        desktop.named_text("changes-line-1").as_deref(),
        Some("New title")
    );

    assert!(desktop.focus_named("changes-line-1"));
    let (select_all, copy) = if cfg!(target_os = "macos") {
        ("cmd-a", "cmd-c")
    } else {
        ("ctrl-a", "ctrl-c")
    };
    desktop.press_key(select_all);
    desktop.press_key(copy);
    assert_eq!(desktop.clipboard_text().as_deref(), Some("New title"));

    let mut unchanged = HeadlessDesktop::open(unchanged_view, size(px(420.), px(300.)));
    assert!(unchanged.named_bounds("changes-next").is_some());
    assert!(unchanged.named_bounds("changes-previous").is_some());
    assert!(!unchanged.focus_named("changes-next"));
    assert!(!unchanged.focus_named("changes-previous"));
}

fn render_diff_scroll(diff: &EditorDiff, gutter: bool) -> Html {
    let base = diff.render_scroll(gutter);
    html! { <Stack height="140">{base}</Stack> }
}

// WHY: A user comparing revisions must see the same document line on both sides.
// WHAT: Scroll on the original side and compare the read-only row geometry in both layouts.
#[valtron_test]
async fn catalog_actions_editor_diff_scroll_keeps_the_paired_lines_aligned() {
    let before = (0..25).map(|line| format!("Original {line}"));
    let after = (0..25).map(|line| format!("Modified {line}"));
    let diff = EditorDiff::new("revision", before, after);

    for gutter in [false, true] {
        let (_, view, _) = mount(render_diff_scroll(&diff, gutter)).await;
        let mut desktop = HeadlessDesktop::open(view, size(px(420.), px(160.)));
        let old = desktop
            .named_bounds("revision-before-5")
            .expect("Original line");
        let modified = desktop
            .named_bounds("revision-after-5")
            .expect("Modified line");
        assert_eq!(old.top(), modified.top());

        desktop.scroll_event(ScrollEvent {
            position: point(old.center().x, px(50.)),
            delta: ScrollDelta::Pixels(point(px(0.), px(-64.))),
            modifiers: gpui::Modifiers::default(),
            touch_phase: TouchPhase::Moved,
            source: ScrollSource::Pointer,
        });
        desktop.redraw();

        let original = desktop.named_bounds("revision-before-5").unwrap();
        let modified = desktop.named_bounds("revision-after-5").unwrap();
        assert!(original.top() < old.top());
        assert_eq!(original.top(), modified.top());
        assert_eq!(
            desktop.named_text("revision-before-5").as_deref(),
            Some("Original 5")
        );
        assert_eq!(
            desktop.named_text("revision-after-5").as_deref(),
            Some("Modified 5")
        );
    }
}

// WHY: A swatch preview must leave the accepted hexadecimal value intact.
// WHAT: Enter and leave a swatch through native pointer movement without sending an action.
#[valtron_test]
async fn catalog_actions_color_hover_is_local_and_keeps_the_committed_value() {
    let picker = ColorPicker::new(
        "palette",
        "Palette",
        RgbColor::parse("#102030").unwrap(),
        FEEDBACK,
    );
    let swatches = [("blue", "Blue swatch", RgbColor::parse("#0088ee").unwrap())];
    let palette = picker.render_hover_palette(swatches, "Preview color");
    let (core, view, _) = mount(html! {
        <Stack>{palette}<Text id="fixture-feedback">No action</Text></Stack>
    })
    .await;
    let mut desktop = HeadlessDesktop::open_with_core(view, Some(core), size(px(420.), px(300.)));
    let outside = point(px(410.), px(290.));
    desktop.pointer_hover(outside);
    assert_eq!(
        desktop.named_text("palette-preview").as_deref(),
        Some("#102030")
    );
    let swatch = desktop.named_bounds("palette-blue").expect("Named swatch");
    desktop.pointer_hover(swatch.center());
    desktop.redraw();
    assert_eq!(
        desktop.named_text("palette-preview").as_deref(),
        Some("#0088ee")
    );
    assert_eq!(
        desktop.named_value("palette-value").as_deref(),
        Some("#102030")
    );
    assert_eq!(
        desktop.named_text("fixture-feedback").as_deref(),
        Some("No action")
    );
    desktop.pointer_hover(outside);
    desktop.redraw();
    assert_eq!(
        desktop.named_text("palette-preview").as_deref(),
        Some("#102030")
    );
}
