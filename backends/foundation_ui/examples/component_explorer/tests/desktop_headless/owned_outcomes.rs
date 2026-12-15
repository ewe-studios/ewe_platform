//! Exercise the named collection, interruption, and message outcomes in both modes.

use std::sync::Arc;

use foundation_core::valtron::valtron_test;
use foundation_ui_native::{
    desktop::{DesktopNode, DesktopView},
    NativeCore, NativePlatform,
};
use foundation_ui_runtime::action::ActionRegistry;
use foundation_ui_wire::{OwnedFrame, WireLimits};

struct Catalog {
    core: Arc<NativeCore>,
    view: DesktopView,
    limits: WireLimits,
}

fn find<'a>(node: &'a DesktopNode, name: &str) -> Option<&'a DesktopNode> {
    if node.name() == Some(name) {
        return Some(node);
    }
    node.children().iter().find_map(|child| find(child, name))
}

impl Catalog {
    async fn open(server: bool) -> Self {
        let ctx = foundation_core::env::host();
        let core = if server {
            component_explorer::server::app(ctx.clone()).unwrap();
            NativeCore::builder(
                NativePlatform::Desktop,
                foundation_core::env::host(),
                ActionRegistry::new(),
            )
            .build_with_local_service(ctx, component_explorer::registry::<true>().unwrap())
            .unwrap()
        } else {
            component_explorer::install(&ctx);
            NativeCore::builder(
                NativePlatform::Desktop,
                ctx,
                component_explorer::registry::<false>().unwrap(),
            )
            .build()
        };
        let origin = if server { "server" } else { "host" };
        let view = DesktopView::from_action(&core, format!("{origin}:component_catalog"))
            .await
            .unwrap();
        Self {
            core,
            view,
            limits: WireLimits::default(),
        }
    }

    fn node(&self, name: &str) -> &DesktopNode {
        find(self.view.root(), name).unwrap_or_else(|| panic!("Find {name}"))
    }

    async fn tap(&mut self, name: &str) {
        let (action, event) = self
            .node(name)
            .tap_action()
            .unwrap_or_else(|| panic!("Activate {name}"));
        let bytes = self
            .core
            .trigger(action.into(), event)
            .await
            .unwrap()
            .unwrap();
        let frame = OwnedFrame::new(bytes, &self.limits).unwrap();
        self.view.apply_frame(&frame, &self.limits).unwrap();
    }

    fn expect(&self, step: Step) {
        match step {
            Step::Present(name) => {
                self.node(name);
            }
            Step::Absent(name) => assert!(find(self.view.root(), name).is_none(), "Remove {name}"),
            Step::Text(name, expected) => {
                assert_eq!(self.node(name).text(), Some(expected), "{name}");
            }
            Step::Label(name, expected) => {
                assert_eq!(self.node(name).label(), Some(expected), "{name}");
            }
            Step::Class(name, expected) => assert!(
                self.node(name)
                    .classes()
                    .split_ascii_whitespace()
                    .any(|class| class == expected),
                "{name} includes {expected}"
            ),
            Step::Disabled(name) => assert!(!self.node(name).is_enabled(), "Disable {name}"),
            Step::Tap(_) => unreachable!("Dispatch tap before checking"),
        }
    }

    async fn exercise(&mut self, steps: &[Step]) {
        for &step in steps {
            if let Step::Tap(name) = step {
                self.tap(name).await;
            } else {
                self.expect(step);
            }
        }
    }
}

#[derive(Clone, Copy)]
enum Step {
    Tap(&'static str),
    Present(&'static str),
    Absent(&'static str),
    Text(&'static str, &'static str),
    Label(&'static str, &'static str),
    Class(&'static str, &'static str),
    Disabled(&'static str),
}

use Step::{Absent, Class, Disabled, Label, Present, Tap, Text};

const PANELS: &[(&str, &[Step])] = &[
    (
        "DataTable",
        &[
            Tap("data-table-select-notes"),
            Tap("data-table-sort-title"),
            Tap("data-table-load-more"),
            Text("data-table-selection", "Selected: Notes"),
            Present("data-table-select-guide"),
            Tap("data-table-reset"),
            Text("data-table-selection", "No selected row"),
        ],
    ),
    (
        "Empty",
        &[
            Label("empty-message", "No saved files"),
            Tap("empty-add-file"),
            Text("empty-current-file", "Project brief.pdf"),
            Tap("empty-reset"),
            Present("empty-message"),
        ],
    ),
    (
        "List",
        &[
            Tap("list-go-to"),
            Present("list-item-50"),
            Text("list-current", "Selected: Item 50"),
            Tap("list-reset"),
            Text("list-current", "No selected row"),
        ],
    ),
    (
        "Pagination",
        &[
            Tap("pagination-next"),
            Text("pagination-current", "Page 2 of 50"),
            Disabled("pagination-locked-next"),
            Tap("pagination-reset"),
            Text("pagination-current", "Page 1 of 50"),
        ],
    ),
    (
        "Scrollbar",
        &[
            Tap("scrollbar-change-side"),
            Text("scrollbar-side", "Top and left"),
            Tap("scrollbar-reset"),
            Text("scrollbar-side", "Bottom and right"),
        ],
    ),
    (
        "Table",
        &[
            Tap("table-change-style"),
            Text("table-header-shared", "Status"),
            Text("table-style", "Bordered"),
            Tap("table-reset"),
            Text("table-style", "Plain"),
        ],
    ),
    (
        "Tree",
        &[
            Tap("tree-open-documents"),
            Tap("tree-select-brief"),
            Text("tree-current", "Selected: Project brief.pdf"),
            Tap("tree-reset"),
            Absent("tree-select-brief"),
        ],
    ),
    (
        "VirtualList",
        &[
            Tap("virtual-list-restore"),
            Present("virtual-list-row-50"),
            Tap("virtual-list-next"),
            Text("virtual-list-current", "Selected: Row 51"),
            Tap("virtual-list-reset"),
            Text("virtual-list-current", "No selected row"),
        ],
    ),
    (
        "Alert",
        &[
            Tap("alert-warning-dismiss"),
            Absent("alert-warning"),
            Tap("alert-reset"),
            Present("alert-warning"),
        ],
    ),
    (
        "AlertDialog",
        &[
            Tap("alert-dialog-open"),
            Tap("alert-dialog-confirm"),
            Present("alert-dialog-modal"),
            Tap("alert-dialog-cancel"),
            Absent("alert-dialog-modal"),
            Tap("alert-dialog-reset"),
        ],
    ),
    (
        "Dialog",
        &[
            Tap("dialog-share-open"),
            Text("dialog-share-file-size", "2.4 MB"),
            Text("dialog-share-recipient", "Maya Chen"),
            Text(
                "dialog-share-notice",
                "This demo keeps the file on this device.",
            ),
            Label("dialog-share-close", "Close dialog"),
            Class("dialog-share-note", "explorer-share-note"),
            Tap("dialog-share-close"),
            Absent("dialog-share-body"),
            Tap("dialog-share-open"),
            Tap("dialog-share-access"),
            Tap("dialog-share-edit"),
            Tap("dialog-share-cancel"),
            Tap("dialog-share-open"),
            Text("dialog-share-access", "Can view"),
            Tap("dialog-share-access"),
            Tap("dialog-share-edit"),
            Tap("dialog-share-confirm"),
            Present("dialog-share-confirmed"),
            Tap("dialog-share-reset"),
            Absent("dialog-share-confirmed"),
        ],
    ),
    (
        "HoverCard",
        &[
            Tap("hover-card-toggle"),
            Present("hover-card-detail-14"),
            Tap("hover-card-reset"),
            Absent("hover-card-details"),
        ],
    ),
    (
        "Notification",
        &[
            Tap("notification-first"),
            Tap("notification-first"),
            Tap("notification-second"),
            Class("notification-task-one", "live-region-polite"),
            Present("notification-task-two"),
            Tap("notification-reset"),
            Absent("notification-task-one"),
        ],
    ),
    (
        "Popover",
        &[
            Tap("popover-open"),
            Present("popover-form"),
            Tap("popover-close"),
            Absent("popover-form"),
            Tap("popover-reset"),
        ],
    ),
    (
        "Progress",
        &[
            Tap("progress-start"),
            Text("progress-linear", "60%"),
            Text("progress-radial", "60%"),
            Tap("progress-cancel"),
            Text("progress-linear", "Cancelled"),
            Tap("progress-reset"),
            Text("progress-radial", "Sample upload"),
        ],
    ),
    (
        "Sheet",
        &[
            Tap("sheet-open-end"),
            Class("sheet-end-panel", "sheet-end"),
            Tap("sheet-close"),
            Absent("sheet-end-panel"),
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
            Text("skeleton-loaded-name", "Morgan Lee"),
            Tap("skeleton-reset"),
            Absent("skeleton-loaded-name"),
            Class("skeleton-slot", "skeleton"),
        ],
    ),
    (
        "Spinner",
        &[
            Tap("spinner-start"),
            Class("spinner-status", "spinner"),
            Tap("spinner-finish"),
            Absent("spinner-status"),
            Tap("spinner-reset"),
        ],
    ),
    (
        "Tooltip",
        &[
            Present("tooltip-shortcut"),
            Tap("tooltip-remove"),
            Absent("tooltip-shortcut"),
            Tap("tooltip-reset"),
            Present("tooltip-shortcut"),
        ],
    ),
    (
        "Attachment",
        &[
            Tap("attachment-file-retry"),
            Tap("attachment-file-remove"),
            Tap("attachment-complete-retry"),
            Absent("attachment-file"),
            Tap("attachment-reset"),
            Present("attachment-file"),
        ],
    ),
    (
        "Bubble",
        &[
            Tap("bubble-react"),
            Present("bubble-react"),
            Tap("bubble-reset"),
            Present("bubble-message"),
        ],
    ),
    (
        "Clipboard",
        &[
            Tap("clipboard-copy"),
            Text("clipboard-confirmation", "Copied: Project brief.pdf"),
            Tap("clipboard-reset"),
            Text("clipboard-confirmation", "Ready to copy"),
        ],
    ),
    (
        "Diff",
        &[
            Tap("diff-next"),
            Class("diff-line-1", "diff-current"),
            Tap("diff-unchanged"),
            Disabled("diff-next"),
            Tap("diff-reset"),
            Present("diff-next"),
        ],
    ),
    (
        "EditorDiff",
        &[
            Tap("editor-diff-gutters"),
            Text("editor-diff-gutters-status", "Line numbers shown"),
            Present("editor-diff-revision-before-12"),
            Tap("editor-diff-reset"),
            Text("editor-diff-gutters-status", "Line numbers hidden"),
        ],
    ),
    (
        "Editor",
        &[
            Tap("editor-larger"),
            Class("editor-content", "explorer-editor-large"),
            Tap("editor-reset"),
            Class("editor-content", "document-editor"),
        ],
    ),
    (
        "Message",
        &[
            Tap("message-retry-file"),
            Text("message-transfer", "Attachment available"),
            Tap("message-reset"),
            Text("message-transfer", "Attachment failed"),
        ],
    ),
    (
        "MessageScroller",
        &[
            Tap("message-scroller-start"),
            Tap("message-scroller-continue"),
            Text("message-scroller-reply", "The sample response is ready."),
            Tap("message-scroller-reset"),
            Present("message-scroller-conversation"),
        ],
    ),
];

const CASES: &[(&str, &[Step])] = &[
    (
        "collection-long",
        &[
            Tap("collection-row-50"),
            Tap("collection-first"),
            Tap("collection-reveal"),
            Text("collection-selection", "Selected: Row 50"),
        ],
    ),
    (
        "collection-empty",
        &[Text("collection-empty-message", "No rows")],
    ),
    (
        "collection-insert",
        &[
            Tap("collection-row-50"),
            Tap("collection-insert-row"),
            Text("collection-selection", "Selected: Row 50"),
        ],
    ),
    (
        "interrupt-draft",
        &[
            Tap("interrupt-open"),
            Tap("interrupt-dismiss"),
            Absent("interrupt-dialog"),
            Text("interrupt-announcements", "Task reports: 0"),
            Present("interrupt-draft-input"),
        ],
    ),
    (
        "interrupt-cancel-task",
        &[
            Tap("interrupt-open"),
            Tap("interrupt-cancel-task"),
            Text("interrupt-status", "Task cancelled"),
            Text("interrupt-announcements", "Task reports: 1"),
        ],
    ),
    (
        "interrupt-announcement",
        &[
            Tap("interrupt-open"),
            Tap("interrupt-finish"),
            Text("interrupt-status", "Task completed"),
            Present("interrupt-dialog"),
            Text("interrupt-announcements", "Task reports: 1"),
        ],
    ),
    (
        "message-retry",
        &[
            Tap("message-retry-attachment"),
            Text("message-attachment-status", "One file attached"),
            Text("message-successes", "Attachments completed: 1"),
        ],
    ),
    (
        "message-remove",
        &[
            Tap("message-remove-attachment"),
            Text("message-attachment-status", "No attachment"),
        ],
    ),
    (
        "message-held-retry",
        &[
            Tap("message-retry-attachment"),
            Tap("message-remove-attachment"),
            Tap("message-complete-held"),
            Absent("message-file-name"),
            Text("message-successes", "Attachments completed: 0"),
        ],
    ),
];

#[valtron_test]
async fn owned_panel_outcomes_and_resets_hold_locally_and_on_the_server() {
    assert_eq!(PANELS.len(), 28);
    for server in [false, true] {
        let mut catalog = Catalog::open(server).await;
        for (key, steps) in PANELS {
            catalog.tap(key).await;
            catalog.exercise(steps).await;
            catalog.tap("panel-back").await;
        }
    }
}

#[valtron_test]
async fn nine_owned_workflow_outcomes_hold_locally_and_on_the_server() {
    assert_eq!(CASES.len(), 9);
    for server in [false, true] {
        let mut catalog = Catalog::open(server).await;
        catalog.tap("catalog-stories").await;
        for (key, steps) in CASES {
            catalog.tap(key).await;
            catalog.exercise(steps).await;
            catalog.tap("show-catalog").await;
        }
    }
}

#[valtron_test]
async fn story_category_has_descriptions_and_survives_back_in_both_modes() {
    for server in [false, true] {
        let mut catalog = Catalog::open(server).await;
        catalog.tap("catalog-stories").await;
        catalog
            .exercise(&[
                Text(
                    "story-description-product-updates",
                    "Choose whether to receive product updates.",
                ),
                Tap("story-category"),
                Tap("story-category-collections"),
                Present("story-card-collection-long"),
                Absent("story-card-product-updates"),
                Tap("collection-long"),
                Tap("show-catalog"),
                Present("story-card-collection-long"),
                Absent("story-card-product-updates"),
                Tap("story-category"),
                Tap("story-category-all"),
                Present("story-card-product-updates"),
            ])
            .await;
    }
}

#[valtron_test]
async fn gallery_share_opens_the_sample_dialog_in_both_modes() {
    for server in [false, true] {
        let mut catalog = Catalog::open(server).await;
        catalog
            .exercise(&[
                Tap("gallery-dialog-share-open"),
                Text("gallery-dialog-share-file-size", "2.4 MB"),
                Tap("gallery-dialog-share-cancel"),
                Absent("gallery-dialog-share-body"),
            ])
            .await;
    }
}

#[valtron_test]
async fn share_dialog_fits_the_viewport_and_restores_the_opener() {
    for server in [false, true] {
        let mut explorer = super::explorer(server).await;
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
        let minimum_target = super::px(44.);
        assert!(
            note.size.width >= super::px(360.),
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
        explorer.resize(super::size(super::px(640.), super::px(720.)));
        let narrow = explorer
            .named_bounds("dialog-share-note")
            .expect("Lay out the narrow note");
        assert!(narrow.size.width >= super::px(300.));
        assert!(narrow.origin.x >= super::px(0.));
        assert!(narrow.origin.x + narrow.size.width <= super::px(640.));
        assert!(explorer.enter_named("dialog-share-close"));
        assert!(explorer.named_bounds("dialog-share-body").is_none());
        assert_eq!(
            explorer.focused_name().as_deref(),
            Some("dialog-share-open")
        );
        assert!(explorer.enter_named("dialog-share-open"));
        assert!(explorer.enter_named("dialog-share-access"));
        assert!(explorer.enter_named("dialog-share-edit"));
        explorer.press_key("escape");
        assert!(explorer.named_bounds("dialog-share-body").is_none());
        assert_eq!(
            explorer.focused_name().as_deref(),
            Some("dialog-share-open")
        );
        assert!(explorer.enter_named("dialog-share-open"));
        assert_eq!(
            explorer.named_text("dialog-share-access").as_deref(),
            Some("Can view")
        );
    }
}
