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
            Tap("tree-open-documents"),
            Tap("tree-select-brief"),
            Tap("tree-reset"),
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
    ("Alert", &[Tap("alert-warning-dismiss"), Tap("alert-reset")]),
    (
        "AlertDialog",
        &[
            Tap("alert-dialog-open"),
            Tap("alert-dialog-confirm"),
            Tap("alert-dialog-cancel"),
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
            Tap("attachment-file-retry"),
            Tap("attachment-file-remove"),
            Tap("attachment-complete-retry"),
            Tap("attachment-reset"),
        ],
    ),
    ("Bubble", &[Tap("bubble-react"), Tap("bubble-reset")]),
    (
        "Clipboard",
        &[Tap("clipboard-copy"), Tap("clipboard-reset")],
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
