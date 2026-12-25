//! Unit tests for Kit attachment tile, file chip, and preview card rendering.

use foundation_ui::components::{
    messages::{Attachment, AttachmentIcons, AttachmentSize, AttachmentState},
    visuals::Icon,
    Button,
};
use foundation_ui_traits::Html;

fn attr<'a>(node: &'a Html, key: &str) -> Option<&'a str> {
    node.attributes
        .iter()
        .find(|(name, _)| name.name() == Some(key))
        .map(|(_, value)| value.as_ref())
}

fn find_by_id<'a>(node: &'a Html, id: &str) -> Option<&'a Html> {
    if attr(node, "id") == Some(id) {
        return Some(node);
    }
    node.children.iter().find_map(|child| find_by_id(child, id))
}

fn text_content(node: &Html) -> Option<&str> {
    node.children
        .iter()
        .find_map(|child| child.text.as_deref())
}

#[test]
fn attachment_tile_renders_uploading_ring_and_remove_wrapper() {
    let remove = Button::new("att-img-remove", "Remove", "host:remove");
    let view = Attachment::tile("att-img", "/media/photo.png")
        .with_state(AttachmentState::Uploading(Some(62)))
        .with_remove_action(remove)
        .with_icons(AttachmentIcons::from_root("/assets"))
        .render_card();

    assert_eq!(attr(&view, "class"), Some("hover-group att-wrapper"));
    let tile = find_by_id(&view, "att-img").expect("Tile card exists");
    assert_eq!(attr(tile, "class"), Some("att-tile"));
    let media = find_by_id(tile, "att-img-media").expect("Tile image exists");
    assert_eq!(attr(media, "source"), Some("/media/photo.png"));
    assert_eq!(attr(media, "width"), Some("56"));
    let ring = find_by_id(tile, "att-img-ring").expect("Progress ring exists");
    assert_eq!(attr(ring, "value"), Some("62"));
    assert_eq!(attr(ring, "class"), Some("progress-ring att-ring att-white"));
    let remove_btn = find_by_id(&view, "att-img-remove").expect("Remove button exists");
    assert!(attr(remove_btn, "class")
        .expect("Remove button has class")
        .contains("att-remove"));
    let close_icon = find_by_id(&view, "att-img-remove-icon").expect("Close icon exists");
    assert_eq!(attr(close_icon, "source"), Some("/assets/close.svg"));
}

#[test]
fn attachment_tile_renders_failed_retry_tooltip_and_custom_overlay() {
    let retry = Button::new("att-fail-retry", "Retry", "host:retry");
    let remove = Button::new("att-fail-remove", "Remove", "host:remove");
    let failed = Attachment::tile("att-fail", "/media/photo.png")
        .with_state(AttachmentState::Failed)
        .with_retry_action(retry)
        .with_remove_action(remove)
        .with_tooltip("Network error")
        .render_card();

    let retry_btn = find_by_id(&failed, "att-fail-retry").expect("Retry button exists");
    assert!(attr(retry_btn, "class")
        .expect("Retry button has class")
        .contains("att-retry-image"));
    let tooltip = find_by_id(&failed, "att-fail-tooltip").expect("Tooltip exists");
    assert_eq!(text_content(tooltip), Some("Network error"));
    let tooltip_class = attr(tooltip, "class").expect("Tooltip class");
    assert!(tooltip_class.contains("tooltip"));
    assert!(tooltip_class.contains("desktop-overlay-trigger"));

    let overlay = Icon::new("att-custom-overlay", "").render("/media/play.svg");
    let custom = Attachment::tile("att-custom", "/media/photo.png")
        .with_overlay(overlay)
        .render_card();
    assert_eq!(attr(&custom, "id"), Some("att-custom"));
    assert!(find_by_id(&custom, "att-custom-overlay").is_some());
    assert!(find_by_id(&custom, "att-custom-remove").is_none());
}

#[test]
fn attachment_file_chip_renders_sizes_states_shimmer_and_retry_link() {
    let retry = Button::new("chip-fail-retry", "Retry", "host:retry");
    let retry_link = Button::new("chip-fail-retry-link", "Retry", "host:retry");
    let failed = Attachment::file("chip-fail", "statement.pdf", "Upload failed")
        .with_state(AttachmentState::Failed)
        .with_retry_action(retry)
        .with_retry_link(retry_link)
        .render_card();

    assert!(attr(&failed, "class")
        .expect("Chip has class")
        .contains("att-file-medium att-invalid"));
    let desc = find_by_id(&failed, "chip-fail-description").expect("Description exists");
    assert!(attr(desc, "class")
        .expect("Description has class")
        .contains("att-error"));
    assert!(find_by_id(&failed, "chip-fail-retry").is_some());
    let link = find_by_id(&failed, "chip-fail-retry-link").expect("Inline retry link exists");
    assert!(attr(link, "class")
        .expect("Link has class")
        .contains("att-link"));

    let processing = Attachment::file("chip-proc", "transcript.pdf", "Processing")
        .with_size(AttachmentSize::Large)
        .with_state(AttachmentState::Processing)
        .with_shimmer_title(true)
        .with_media_class("att-accent")
        .with_card_class("att-custom")
        .render_card();

    assert!(attr(&processing, "class")
        .expect("Processing chip has class")
        .contains("att-file-large att-custom"));
    let title = find_by_id(&processing, "chip-proc-title").expect("Title exists");
    assert!(attr(title, "class")
        .expect("Title has class")
        .contains("shimmer shimmer-running att-shimmer"));
    let media = find_by_id(&processing, "chip-proc-media").expect("Media box exists");
    assert!(attr(media, "class")
        .expect("Media box has class")
        .contains("att-media-large att-accent"));

    let uploading = Attachment::file("chip-up", "report.pdf", "Uploading")
        .with_state(AttachmentState::Uploading(Some(45)))
        .render_card();
    assert!(find_by_id(&uploading, "chip-up-ring").is_some());
    assert!(find_by_id(&uploading, "chip-up-bar").is_some());
}

#[test]
fn attachment_preview_card_renders_open_and_press_actions() {
    let open = Button::new("preview-open", "Open", "host:open");
    let card = Attachment::preview(
        "preview-card",
        "/media/sdk.svg",
        "sdk-preview.svg",
        "SVG · 1280 × 720",
    )
    .with_open_action(open)
    .with_press_action("host:preview", "preview-card")
    .render_card();

    assert_eq!(attr(&card, "id"), Some("preview-card"));
    assert_eq!(attr(&card, "class"), Some("pressable att-preview"));
    assert_eq!(attr(&card, "ewe:on:tap"), Some("host:preview"));
    assert_eq!(attr(&card, "value"), Some("preview-card"));
    let media = find_by_id(&card, "preview-card-media").expect("Preview artwork exists");
    assert_eq!(attr(media, "width"), Some("102"));
    assert!(find_by_id(&card, "preview-open").is_some());
}

#[test]
fn attachment_state_machine_removes_basic_view() {
    let mut attachment = Attachment::new(
        "draft-file",
        "brief.pdf",
        "Retry",
        "Remove",
        "host:retry",
        "host:remove",
    );
    assert!(attachment.render().is_some());
    attachment.remove();
    assert!(attachment.render().is_none());
}
