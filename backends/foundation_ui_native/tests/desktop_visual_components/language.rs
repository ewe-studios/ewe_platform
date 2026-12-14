use accesskit::{Live, Node, Role};
use foundation_core::valtron::valtron_test;
use foundation_ui::components::{
    language::{
        AnnouncementPriority, Label, LayoutDirection, LiveRegion, ThemeColors, ThemePalette,
    },
    Button,
};
use foundation_ui_native::desktop::DesktopDirection;
use foundation_ui_runtime::{html, view::template_types::Html};

use super::{mount, named};

fn label_fixture() -> Html {
    let private = Label::new("private-label", "File {notes}").render_masked();
    let matched = Label::new("match-label", "AAA中文BB").render_highlighted("AAA中文BB", "中文");
    html! { <Stack id="labels">{private}{matched}</Stack> }
}

// WHY: A masked value must not expose private text to desktop accessibility.
// WHAT: Preserve the mask count and highlight only the matching characters in the public label.
#[valtron_test]
async fn label_masks_private_text_and_marks_the_public_match() {
    let (_, view) = mount(label_fixture()).await;
    let root = view.root();
    let private = named(root, "private-label").unwrap();
    assert_eq!(private.text(), Some("••••••••••••"));
    assert_eq!(private.label(), None);
    let matched = named(root, "match-label").unwrap();
    assert_eq!(matched.label(), Some("AAA中文BB"));
    let parts = matched
        .children()
        .iter()
        .map(|part| (part.text(), part.classes()))
        .collect::<Vec<_>>();
    assert_eq!(
        parts,
        [
            (Some("AAA"), ""),
            (Some("中文"), "label-match"),
            (Some("BB"), "")
        ]
    );
}

fn direction_fixture() -> Html {
    let view = html! { <Stack id="direction" axis="horizontal">
        <Button id="save" on:tap={super::OpenInbox}>Save</Button>
        <Text id="file-name">File</Text>
    </Stack> };
    LayoutDirection::RightToLeft.apply(view, "ar")
}

// WHY: A language change can reverse logical layout without changing a private name or action.
// WHAT: Decode Arabic reading direction and keep the File text and named button.
#[valtron_test]
async fn layout_direction_sets_arabic_direction_without_changing_private_text() {
    let (_, view) = mount(direction_fixture()).await;
    let root = named(view.root(), "direction").unwrap();
    assert_eq!(root.language(), Some("ar"));
    assert_eq!(root.direction(), Some(DesktopDirection::RightToLeft));
    assert_eq!(named(root, "file-name").unwrap().text(), Some("File"));
    assert!(named(root, "save").unwrap().tap_action().is_some());
}

fn live_region_fixture() -> Html {
    let mut save = LiveRegion::new("save-status", AnnouncementPriority::Polite);
    assert!(save.update("Saved"));
    assert!(!save.update("Saved"));
    let mut error = LiveRegion::new("error-status", AnnouncementPriority::Assertive);
    assert!(error.update("Save failed"));
    let save = save.render();
    let error = error.render();
    html! { <Stack id="statuses">{save}{error}</Stack> }
}

// WHY: Urgent and ordinary status changes must remain distinct on the desktop.
// WHAT: The desktop frame keeps the stable names, text and announcement priorities.
#[valtron_test]
async fn live_region_distinguishes_polite_and_urgent_statuses() {
    let (_, view) = mount(live_region_fixture()).await;
    let polite = named(view.root(), "save-status").unwrap();
    let urgent = named(view.root(), "error-status").unwrap();
    assert_eq!(
        (polite.text(), polite.classes()),
        (Some("Saved"), "live-region-polite")
    );
    assert_eq!(
        (urgent.text(), urgent.classes()),
        (Some("Save failed"), "live-region-assertive")
    );
    assert!(polite.tap_action().is_none());
    assert!(urgent.tap_action().is_none());
}

// WHY: The desktop accessibility tree needs live priority on the actual status node.
// WHAT: The native decoder exposes two priorities and excludes ordinary text from updates.
#[valtron_test]
async fn desktop_live_regions_produce_native_roles_and_announcement_priorities() {
    let (_, view) = mount(live_region_fixture()).await;
    let polite = named(view.root(), "save-status").unwrap();
    let urgent = named(view.root(), "error-status").unwrap();
    let mut status = Node::new(Role::Label);
    let mut alert = Node::new(Role::Label);
    assert!(polite.apply_live_region_accessibility(&mut status));
    assert!(urgent.apply_live_region_accessibility(&mut alert));
    assert_eq!(
        (status.role(), status.live(), status.is_live_atomic()),
        (Role::Status, Some(Live::Polite), true)
    );
    assert_eq!(
        (alert.role(), alert.live(), alert.is_live_atomic()),
        (Role::Alert, Some(Live::Assertive), true)
    );
    assert!(!view.root().apply_live_region_accessibility(&mut status));
}

fn theme_fixture() -> Html {
    let mut colors = ThemeColors::new(ThemePalette::new("light", "Light", "shell-light"));
    colors.preview(ThemePalette::new("dark", "Dark", "shell-dark"));
    assert_eq!(colors.current().name(), "light");
    let controls = colors.render(
        "current-theme",
        "preview-theme",
        html! { <Text id="theme-sample">Sample</Text> },
        &Button::new("apply-theme", "Apply", "host:visual_fixture_open_inbox"),
    );
    let mut applied = colors.clone();
    assert!(applied.apply());
    assert!(!applied.apply());
    assert_eq!(applied.current().name(), "dark");
    colors.render_current(controls)
}

// WHY: Inspecting a candidate theme must leave the active theme available until Apply.
// WHAT: The desktop view distinguishes the preview and current theme and exposes a named Apply action.
#[valtron_test]
async fn theme_colors_keeps_preview_and_current_separate_until_apply() {
    let (_, view) = mount(theme_fixture()).await;
    let root = view.root();
    assert_eq!(named(root, "current-theme").unwrap().text(), Some("Light"));
    assert_eq!(
        named(root, "preview-theme")
            .expect("Find the candidate theme")
            .text(),
        Some("Dark")
    );
    assert!(named(root, "apply-theme").unwrap().tap_action().is_some());
}
