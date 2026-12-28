mod button;
mod chart_drawing;
mod collections;
mod dialog;
mod image;
mod input;
mod messages;
mod overlays;
mod switch;
mod tabs;

use foundation_ui_native::{EventInput, NativeCore, NativePlatform};
use foundation_ui_wire::reference::RefStore;

use super::tap;

async fn open(key: &str) -> (std::sync::Arc<NativeCore>, RefStore) {
    let ctx = foundation_core::env::host();
    component_explorer::install(&ctx);
    let core = NativeCore::builder(
        NativePlatform::Desktop,
        ctx,
        component_explorer::registry::<false>().unwrap(),
    )
    .build();
    let frame = core
        .trigger(
            "host:component_catalog".into(),
            EventInput::receiving_view(),
        )
        .await
        .unwrap()
        .unwrap();
    let mut view = RefStore::new();
    assert!(view.receive(&frame));
    tap(&core, &mut view, key).await;
    (core, view)
}

pub(super) const OWNED_DETAILS: [(&str, &str); 28] = [
    ("DataTable", "data-table-rows"),
    ("Empty", "empty-message"),
    ("List", "list-rows"),
    ("Pagination", "pagination"),
    ("Scrollbar", "scrollbar-rows"),
    ("Table", "table-sample-grid"),
    ("Tree", "tree-rows"),
    ("VirtualList", "virtual-list-rows"),
    ("Alert", "alert-reporting"),
    ("AlertDialog", "alert-dialog-draft"),
    ("Dialog", "dialog-share-open"),
    ("HoverCard", "hover-card-gallery"),
    ("Notification", "notification-gallery"),
    ("Popover", "popover-open"),
    ("Progress", "progress-radial"),
    ("Sheet", "sheet-open-right"),
    ("Shimmer", "shimmer-play-once-label"),
    ("Skeleton", "skeleton-avatar"),
    ("Spinner", "spinner-size"),
    ("Tooltip", "tooltip-checkbox"),
    ("Attachment", "attachment-composer-row"),
    ("Bubble", "bubble-message"),
    ("Clipboard", "clipboard-input"),
    ("Diff", "diff-next"),
    ("EditorDiff", "editor-diff-revision"),
    ("Editor", "editor-content"),
    ("Message", "message-gallery"),
    ("MessageScroller", "message-scroller-gallery"),
];

// WHY: A registered card must show its public sample through the normal Local entry point.
// WHAT: Enter and return from each of the 28 named panels.
#[foundation_core::valtron::valtron_test]
async fn local_collection_interrupt_and_message_panels_open_all_twenty_eight_details() {
    let (core, mut view) = open(OWNED_DETAILS[0].0).await;
    for (position, (key, sample)) in OWNED_DETAILS.into_iter().enumerate() {
        if position > 0 {
            tap(&core, &mut view, key).await;
        }
        super::named(&view, sample);
        tap(&core, &mut view, "panel-back").await;
        super::named(&view, &format!("gallery-card-{key}"));
    }
}
