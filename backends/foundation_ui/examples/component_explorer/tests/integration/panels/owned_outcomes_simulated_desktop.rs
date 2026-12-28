//! Replay complete Explorer frame sequences and check Share layout.

use foundation_core::valtron::valtron_test;

use crate::simulated_owned_outcomes::FrameCatalog;

#[derive(Clone, Copy)]
enum Step {
    Tap(&'static str),
    Absent(&'static str),
    Class(&'static str, &'static str),
}

use Step::{Absent, Class, Tap};

async fn replay(catalog: &mut FrameCatalog, steps: &[Step]) {
    for &step in steps {
        match step {
            Tap(name) => catalog.tap(name).await,
            Absent(name) => assert!(catalog.node(name).is_none(), "Remove {name} from the frame"),
            Class(name, expected) => {
                let node = catalog.node(name).unwrap_or_else(|| panic!("Find {name}"));
                assert!(
                    node.classes()
                        .split_ascii_whitespace()
                        .any(|class| class == expected),
                    "{name} includes {expected}"
                );
            }
        }
    }
}

const PANELS: &[(&str, &[Step])] = &[
    (
        "DataTable",
        &[
            Tap("data-table-select-notes"),
            Tap("data-table-sort-title"),
            Tap("data-table-load-more"),
            Tap("data-table-reset"),
        ],
    ),
    ("Empty", &[Tap("empty-add-file"), Tap("empty-reset")]),
    ("List", &[Tap("list-go-to"), Tap("list-reset")]),
    (
        "Pagination",
        &[Tap("pagination-next"), Tap("pagination-reset")],
    ),
    (
        "Scrollbar",
        &[Tap("scrollbar-change-side"), Tap("scrollbar-reset")],
    ),
    ("Table", &[Tap("table-change-style"), Tap("table-reset")]),
    (
        "Tree",
        &[
            Tap("tree-select-src"),
            Tap("tree-select-tree-rs"),
            Tap("tree-select-src"),
        ],
    ),
    (
        "VirtualList",
        &[
            Tap("virtual-list-restore"),
            Tap("virtual-list-next"),
            Tap("virtual-list-reset"),
        ],
    ),
    (
        "Alert",
        &[Tap("alert-reporting-dismiss"), Tap("sample-reset-alert")],
    ),
    (
        "AlertDialog",
        &[
            Tap("alert-dialog-draft"),
            Tap("alert-dialog-cancel"),
            Absent("alert-dialog-modal"),
            Tap("alert-dialog-reset"),
        ],
    ),
    (
        "Dialog",
        &[
            Tap("dialog-share-open"),
            Class("dialog-share-note", "explorer-share-note"),
            Tap("dialog-share-close"),
            Absent("dialog-share-body"),
            Tap("dialog-share-open"),
            Tap("dialog-share-access"),
            Tap("dialog-share-edit"),
            Tap("dialog-share-cancel"),
            Tap("dialog-share-open"),
            Tap("dialog-share-access"),
            Tap("dialog-share-edit"),
            Tap("dialog-share-confirm"),
            Tap("dialog-share-reset"),
        ],
    ),
    (
        "HoverCard",
        &[Tap("hover-card-toggle"), Tap("hover-card-reset")],
    ),
    (
        "Notification",
        &[
            Tap("notification-first"),
            Tap("notification-first"),
            Tap("notification-second"),
            Class("notification-task-one", "live-region-polite"),
            Tap("notification-reset"),
        ],
    ),
    (
        "Popover",
        &[
            Tap("popover-open"),
            Tap("popover-close"),
            Tap("popover-reset"),
        ],
    ),
    (
        "Progress",
        &[
            Tap("progress-start"),
            Tap("progress-cancel"),
            Tap("progress-reset"),
        ],
    ),
    (
        "Sheet",
        &[
            Tap("sheet-open-end"),
            Class("sheet-end-panel", "sheet-end"),
            Tap("sheet-close"),
            Tap("sheet-reset"),
        ],
    ),
    (
        "Shimmer",
        &[
            Tap("shimmer-replay"),
            Class("shimmer-text", "shimmer-running"),
            Tap("shimmer-motion"),
            Class("shimmer-text", "shimmer-static"),
            Tap("shimmer-reset"),
            Class("shimmer-text", "shimmer-static"),
        ],
    ),
    (
        "Skeleton",
        &[
            Tap("skeleton-load"),
            Tap("skeleton-reset"),
            Class("skeleton-slot", "skeleton"),
        ],
    ),
    (
        "Spinner",
        &[
            Tap("spinner-start"),
            Class("spinner-status", "spinner"),
            Tap("spinner-finish"),
            Tap("spinner-reset"),
        ],
    ),
    ("Tooltip", &[Tap("tooltip-remove"), Tap("tooltip-reset")]),
    (
        "Attachment",
        &[
            Tap("attachment-composer-image-failed-retry"),
            Tap("attachment-composer-file-failed-retry-link"),
            Tap("attachment-preview-card-open"),
            Absent("attachment-file"),
        ],
    ),
    (
        "Bubble",
        &[Tap("bubble-toggle-details"), Tap("bubble-toggle-details")],
    ),
    (
        "Clipboard",
        &[Tap("clipboard-default-copy"), Tap("clipboard-copy")],
    ),
    (
        "Diff",
        &[
            Tap("diff-next"),
            Class("diff-line-1", "diff-current"),
            Tap("diff-unchanged"),
            Tap("diff-reset"),
        ],
    ),
    (
        "EditorDiff",
        &[
            Tap("editor-diff-options"),
            Tap("editor-diff-gutters-left"),
            Tap("editor-diff-options"),
            Tap("editor-diff-gutters-center"),
        ],
    ),
    (
        "Editor",
        &[
            Tap("editor-options"),
            Tap("editor-font-size-20"),
            Class("editor-content", "editor-font-20"),
            Tap("editor-options"),
            Tap("editor-font-size-13"),
            Class("editor-content", "editor-font-13"),
            Class("editor-content", "document-editor"),
        ],
    ),
    (
        "Message",
        &[Tap("message-retry-file"), Tap("message-reset")],
    ),
    (
        "MessageScroller",
        &[
            Tap("message-scroller-start"),
            Tap("message-scroller-continue"),
            Tap("message-scroller-reset"),
        ],
    ),
];

const WORKFLOWS: &[(&str, &[Step])] = &[
    (
        "collection-long",
        &[
            Tap("collection-row-50"),
            Tap("collection-first"),
            Tap("collection-reveal"),
        ],
    ),
    ("collection-empty", &[]),
    (
        "collection-insert",
        &[Tap("collection-row-50"), Tap("collection-insert-row")],
    ),
    (
        "interrupt-draft",
        &[Tap("interrupt-open"), Tap("interrupt-dismiss")],
    ),
    (
        "interrupt-cancel-task",
        &[Tap("interrupt-open"), Tap("interrupt-cancel-task")],
    ),
    (
        "interrupt-announcement",
        &[Tap("interrupt-open"), Tap("interrupt-finish")],
    ),
    ("message-retry", &[Tap("message-retry-attachment")]),
    ("message-remove", &[Tap("message-remove-attachment")]),
    (
        "message-held-retry",
        &[
            Tap("message-retry-attachment"),
            Tap("message-remove-attachment"),
            Tap("message-complete-held"),
        ],
    ),
];

#[valtron_test]
async fn replay_the_frame_sequence_for_all_twenty_eight_panels() {
    assert_eq!(PANELS.len(), 28);
    for server in [false, true] {
        let mut catalog = FrameCatalog::setup(server).await;
        for (panel, steps) in PANELS {
            catalog.tap(panel).await;
            replay(&mut catalog, steps).await;
            catalog.tap("panel-back").await;
        }
    }
}

#[valtron_test]
async fn replay_the_frame_sequence_for_all_nine_workflows() {
    assert_eq!(WORKFLOWS.len(), 9);
    for server in [false, true] {
        let mut catalog = FrameCatalog::setup(server).await;
        catalog.tap("catalog-stories").await;
        for (workflow, steps) in WORKFLOWS {
            catalog.tap(workflow).await;
            replay(&mut catalog, steps).await;
            catalog.tap("show-catalog").await;
        }
    }
}

#[valtron_test]
async fn replay_the_story_category_frames_after_returning_from_a_story() {
    for server in [false, true] {
        let mut catalog = FrameCatalog::setup(server).await;
        catalog.tap("catalog-stories").await;
        replay(
            &mut catalog,
            &[
                Tap("story-category"),
                Tap("story-category-collections"),
                Tap("collection-long"),
                Tap("show-catalog"),
                Tap("story-category"),
                Tap("story-category-all"),
            ],
        )
        .await;
    }
}

#[valtron_test]
async fn replay_the_gallery_share_open_and_cancel_frames() {
    for server in [false, true] {
        let mut catalog = FrameCatalog::setup(server).await;
        replay(
            &mut catalog,
            &[
                Tap("gallery-dialog-share-open"),
                Tap("gallery-dialog-share-cancel"),
            ],
        )
        .await;
    }
}

#[valtron_test]
async fn detail_share_has_the_expected_geometry_at_both_window_sizes() {
    for server in [false, true] {
        let mut explorer = crate::explorer(server).await;
        assert!(explorer.enter_named("Dialog"));
        assert!(explorer.enter_named("dialog-share-open"));
        let body = explorer
            .named_bounds("dialog-share-body")
            .expect("Lay out Share body");
        let note = explorer
            .named_bounds("dialog-share-note")
            .expect("Lay out Share note");
        let file = explorer
            .named_bounds("dialog-share-file")
            .expect("Lay out Share file");
        let close = explorer
            .named_bounds("dialog-share-close")
            .expect("Lay out Close");
        let cancel = explorer
            .named_bounds("dialog-share-cancel")
            .expect("Lay out Cancel");
        let share = explorer
            .named_bounds("dialog-share-confirm")
            .expect("Lay out Share");
        let minimum_target = crate::px(44.);
        assert!(
            note.size.width >= crate::px(360.),
            "Give the note the form width"
        );
        assert!(
            file.origin.y < note.origin.y,
            "Place the file above the note"
        );
        assert!(close.size.height >= minimum_target);
        assert!(cancel.size.height >= minimum_target);
        assert!(share.size.height >= minimum_target);
        assert!(share.center().x > body.center().x);
        assert!(share.center().x > cancel.center().x);
        explorer.resize(crate::size(crate::px(640.), crate::px(720.)));
        let narrow = explorer
            .named_bounds("dialog-share-note")
            .expect("Lay out the narrow note");
        assert!(narrow.size.width >= crate::px(300.));
        assert!(narrow.origin.x >= crate::px(0.));
        assert!(narrow.origin.x + narrow.size.width <= crate::px(640.));
    }
}

#[valtron_test]
async fn review_alert_tag_kbd_and_tooltip_examples() {
    for server in [false, true] {
        let mut catalog = FrameCatalog::setup(server).await;
        catalog.tap("Alert").await;
        for id in ["reporting", "update", "import", "expiry", "disconnected"] {
            assert!(
                catalog.node(&format!("alert-{id}-message")).is_some(),
                "Find {id}"
            );
        }
        catalog.tap("alert-size").await;
        for size in ["xsmall", "small", "medium", "large"] {
            assert!(
                catalog.node(&format!("alert-size-{size}")).is_some(),
                "Find {size}"
            );
        }
        catalog.tap("alert-size-large").await;
        assert!(catalog.node("alert-size-medium").is_none());
        assert_eq!(
            catalog.node("alert-size").unwrap().label(),
            Some("Size: Large")
        );
        catalog.tap("alert-reporting-dismiss").await;
        assert!(catalog.node("alert-reporting-message").is_none());
        assert!(catalog.node("alert-import-message").is_some());
        catalog.tap("panel-back").await;
        catalog.tap("Kbd").await;
        assert!(catalog.node("kbd-plus").is_some());
        assert!(catalog.node("kbd-minus").is_some());
        catalog.tap("panel-back").await;
        catalog.tap("Tag").await;
        catalog.tap("tag-size").await;
        catalog.tap("tag-size-small").await;
        replay(
            &mut catalog,
            &[
                Class("tag-filled-danger", "example-tag-small"),
                Class("tag-color-rose", "example-color-rose"),
            ],
        )
        .await;
        catalog.tap("panel-back").await;
        catalog.tap("Tooltip").await;
        replay(
            &mut catalog,
            &[
                Class("tooltip-search-hint", "popup-right-center"),
                Class("tooltip-slow-hint", "tooltip-delay-1000"),
                Tap("tooltip-remove"),
                Absent("tooltip-shortcut"),
                Tap("tooltip-restore"),
            ],
        )
        .await;
        assert!(catalog.node("tooltip-shortcut").is_some());
    }
}

#[valtron_test]
async fn verify_the_native_alert_menu_and_tooltip_delay() {
    use std::time::Duration;
    for server in [false, true] {
        let mut desktop = crate::explorer(server).await;
        assert!(desktop.enter_named("Alert"));
        assert!(desktop.enter_named("alert-size"));
        assert_eq!(desktop.checked_flag("alert-size-medium"), Some(true));
        assert!(desktop.enter_named("alert-size-small"));
        assert!(desktop.named_bounds("alert-size-medium").is_none());
        assert!(desktop.enter_named("alert-size"));
        assert_eq!(desktop.checked_flag("alert-size-small"), Some(true));
        assert!(desktop.enter_named("panel-back"));
        assert!(desktop.enter_named("Tooltip"));
        let slow = desktop
            .named_bounds("tooltip-slow")
            .expect("Find the slow trigger");
        desktop.pointer_hover(slow.center());
        desktop.advance_animation(Duration::from_millis(900));
        assert!(desktop.named_bounds("tooltip-slow-hint").is_none());
        desktop.advance_animation(Duration::from_millis(110));
        assert!(desktop.named_bounds("tooltip-slow-hint").is_some());
        let other = desktop
            .named_bounds("tooltip-default")
            .expect("Find the next trigger");
        desktop.pointer_hover(other.center());
        assert!(desktop.named_bounds("tooltip-default-hint").is_some());
        assert!(desktop.named_bounds("tooltip-slow-hint").is_none());
        desktop.resize(crate::size(crate::px(1141.), crate::px(1399.)));
        for (name, hint) in [
            ("checkbox", "check"),
            ("radio", "radio"),
            ("switch", "switch"),
        ] {
            let control = format!("tooltip-{name}");
            let anchor = desktop
                .named_bounds(&control)
                .expect("Find the selection control");
            desktop.pointer_hover(anchor.center());
            desktop.advance_animation(Duration::from_millis(500));
            assert!(
                desktop
                    .named_bounds(&format!("tooltip-{hint}-hint"))
                    .is_some(),
                "Show the hint for {name}"
            );
            assert_eq!(desktop.checked_flag(&control), Some(true));
        }
    }
}
