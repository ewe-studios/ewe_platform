//! Verify editor selection, history, and paired revision navigation using native keys.

use std::sync::Mutex;

use foundation_core::valtron::valtron_test;
use foundation_ui::components::messages::{Editor, EditorDiff};
use foundation_ui_native::{
    desktop::{px, size, DesktopView, HeadlessDesktop},
    NativeCore, NativePlatform,
};
use foundation_ui_runtime::{
    action,
    action::{ActionRegistry, ActionResult, Context, Interaction},
    html,
    view::{full_view_with_mount, template_types::Html, MountedView, ViewIds},
};

const ORIGINAL: &str = "Résumé🙂";
const SAVE: &str = "host:desktop_save_editor";

struct EditorDocument {
    content: String,
    mount: Option<MountedView>,
    saves: Vec<String>,
}

fn render_editor(content: &str) -> Html {
    let editor = Editor::new("document", "Document", content, SAVE).render();
    html! {
        <Stack id="editor-fixture">
            {editor}
            <SubmitButton id="save-editor">Save</SubmitButton>
        </Stack>
    }
}

#[action(host)]
async fn desktop_editor_index(ctx: &Context, _event: Interaction<()>) -> ActionResult {
    let state = ctx.get::<Mutex<EditorDocument>>().expect("Editor fixture");
    let mut state = state.lock().unwrap();
    let editor = render_editor(&state.content);
    state.mount = full_view_with_mount(ctx, ctx.receiver(), &editor, None::<&()>)?;
    Ok(())
}

#[action(host)]
async fn desktop_save_editor(ctx: &Context, event: Interaction<()>) -> ActionResult {
    let state = ctx.get::<Mutex<EditorDocument>>().expect("Editor fixture");
    let mut state = state.lock().unwrap();
    let mount = state.mount.as_mut().expect("Mounted editor");
    assert!(mount.owns_event("document", &event));
    assert_eq!(event.event_name, "submit");
    let editor = render_editor(&event.input_value);
    mount.replace_named(ctx, ctx.receiver(), "editor-fixture", &editor, None::<&()>)?;
    state.content.clone_from(&event.input_value);
    state.saves.push(event.input_value);
    Ok(())
}

// WHY: Named updates must retain the editor's selection history for the accepted value.
// WHAT: Replace a whole Unicode draft, save it, then undo and redo across the named replies.
#[valtron_test]
async fn editor_input_replaces_a_selection_and_keeps_undo_after_named_updates() {
    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    ctx.store(Mutex::new(EditorDocument {
        content: ORIGINAL.to_owned(),
        mount: None,
        saves: Vec::new(),
    }));
    let mut actions = ActionRegistry::new();
    actions.register(desktop_editor_index).unwrap();
    actions.register(desktop_save_editor).unwrap();
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
    let view = DesktopView::from_action(&core, "host:desktop_editor_index".into())
        .await
        .unwrap();
    let state = core.host_context().get::<Mutex<EditorDocument>>().unwrap();
    let mut desktop = HeadlessDesktop::open_with_core(view, Some(core), size(px(420.), px(260.)));
    let (select_all, undo, redo) = if cfg!(target_os = "macos") {
        ("cmd-a", "cmd-z", "cmd-shift-z")
    } else {
        ("ctrl-a", "ctrl-z", "ctrl-shift-z")
    };
    let save = |desktop: &mut HeadlessDesktop| {
        assert!(desktop.focus_named("save-editor"));
        desktop.press_key("enter");
    };

    assert!(desktop.focus_named("document"));
    desktop.press_key(select_all);
    desktop.press_key("x");
    save(&mut desktop);
    assert_eq!(state.lock().unwrap().saves, ["x"]);

    assert!(desktop.focus_named("document"));
    desktop.press_key(undo);
    save(&mut desktop);
    assert_eq!(state.lock().unwrap().saves, ["x", ORIGINAL]);

    assert!(desktop.focus_named("document"));
    desktop.press_key(redo);
    save(&mut desktop);
    assert_eq!(state.lock().unwrap().saves, ["x", ORIGINAL, "x"]);

    assert!(desktop.focus_named("document"));
    desktop.press_key(undo);
    desktop.press_key("end");
    desktop.press_key("left");
    desktop.press_key("-");
    save(&mut desktop);
    assert_eq!(
        state.lock().unwrap().saves,
        ["x", ORIGINAL, "x", "Résumé-🙂"]
    );
}

struct RevisionDocument {
    content: EditorDiff,
    mount: Option<MountedView>,
}

fn render_revisions(diff: &EditorDiff) -> Html {
    let contents =
        diff.render_navigation("Previous line", "Next line", "host:desktop_revision_step");
    html! { <Stack id="revision-fixture">{contents}</Stack> }
}

#[action(host)]
async fn desktop_revision_index(ctx: &Context, _event: Interaction<()>) -> ActionResult {
    let state = ctx
        .get::<Mutex<RevisionDocument>>()
        .expect("Revision fixture");
    let mut state = state.lock().unwrap();
    let revisions = render_revisions(&state.content);
    state.mount = full_view_with_mount(ctx, ctx.receiver(), &revisions, None::<&()>)?;
    Ok(())
}

#[action(host)]
async fn desktop_revision_step(ctx: &Context, event: Interaction<()>) -> ActionResult {
    let state = ctx
        .get::<Mutex<RevisionDocument>>()
        .expect("Revision fixture");
    let mut state = state.lock().unwrap();
    let target = match event.input_value.as_str() {
        EditorDiff::NEXT => "revision-next",
        EditorDiff::PREVIOUS => "revision-previous",
        value => panic!("Unexpected revision action {value}"),
    };
    assert!(state.content.navigate(&event.input_value));
    let revisions = render_revisions(&state.content);
    let mount = state.mount.as_mut().expect("Mounted revision view");
    assert!(mount.owns_event(target, &event));
    mount.replace_named(
        ctx,
        ctx.receiver(),
        "revision-fixture",
        &revisions,
        None::<&()>,
    )
}

// WHY: Both read-only panes must follow the same named revision movement.
// WHAT: Advance and go back through the native keyboard, then check both line values.
#[valtron_test]
async fn editor_input_revision_keys_keep_both_panes_on_the_same_line() {
    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    ctx.store(Mutex::new(RevisionDocument {
        content: EditorDiff::new(
            "revision",
            ["Old one", "Old two"],
            ["New one", "New two", "New three"],
        ),
        mount: None,
    }));
    let mut actions = ActionRegistry::new();
    actions.register(desktop_revision_index).unwrap();
    actions.register(desktop_revision_step).unwrap();
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
    let view = DesktopView::from_action(&core, "host:desktop_revision_index".into())
        .await
        .unwrap();
    let mut desktop = HeadlessDesktop::open_with_core(view, Some(core), size(px(420.), px(220.)));
    assert!(!desktop.focus_named("revision-previous"));
    assert!(desktop.focus_named("revision-next"));
    desktop.press_key("enter");
    assert_eq!(
        desktop.named_text("revision-before").as_deref(),
        Some("Old two")
    );
    assert_eq!(
        desktop.named_text("revision-after").as_deref(),
        Some("New two")
    );
    assert_eq!(desktop.focused_name().as_deref(), Some("revision-next"));

    desktop.press_key("enter");
    assert_eq!(
        desktop.named_text("revision-after").as_deref(),
        Some("New three")
    );
    assert!(!desktop.focus_named("revision-next"));
    assert!(desktop.focus_named("revision-previous"));
    desktop.press_key("enter");
    assert_eq!(
        desktop.named_text("revision-before").as_deref(),
        Some("Old two")
    );
    assert_eq!(
        desktop.named_text("revision-after").as_deref(),
        Some("New two")
    );
}
