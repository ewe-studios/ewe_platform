//! Read Explorer results from the desktop frame and keyboard paths.

use std::future::{ready, Future};
use std::sync::Arc;

use foundation_ui_native::{
    desktop::{px, size, DesktopNode, DesktopView, HeadlessDesktop},
    NativeCore,
};
use foundation_ui_wire::{OwnedFrame, WireLimits};

use crate::owned_workflows::protocol::{
    Action, OwnedWorkflows, PanelName, ShareLocation, SharePart, Target, WorkflowName,
};

pub(crate) struct FrameCatalog {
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

impl FrameCatalog {
    pub(crate) async fn setup(server: bool) -> Self {
        Self::setup_with_context(server, foundation_core::env::host()).await
    }

    pub(crate) async fn setup_with_context(server: bool, ctx: foundation_context::Ctx) -> Self {
        let (view, core) = crate::catalog_with_context(server, ctx).await;
        Self {
            core,
            view,
            limits: WireLimits::default(),
        }
    }

    pub(crate) fn view(&self) -> &DesktopView {
        &self.view
    }

    pub(crate) fn into_view(self) -> (DesktopView, Arc<NativeCore>) {
        (self.view, self.core)
    }

    pub(crate) fn node(&self, name: &str) -> Option<&DesktopNode> {
        find(self.view.root(), name)
    }

    pub(crate) async fn tap(&mut self, name: &str) {
        let (action, event) = self
            .node(name)
            .and_then(DesktopNode::tap_action)
            .unwrap_or_else(|| panic!("Find the action for {name}"));
        let bytes = self
            .core
            .trigger(action.into(), event)
            .await
            .expect("Trigger the registered action")
            .expect("Read the action frame");
        let frame = OwnedFrame::new(bytes, &self.limits).expect("Decode the action frame");
        self.view
            .apply_frame(&frame, &self.limits)
            .expect("Apply the action frame");
    }
}

#[derive(Clone, Copy)]
pub(crate) enum DesktopInput {
    Frames,
    Keyboard,
}

pub(crate) enum SimulatedOwnedOutcomes {
    Frames(Box<FrameCatalog>),
    Keyboard(HeadlessDesktop),
}

impl SimulatedOwnedOutcomes {
    pub(crate) async fn setup(server: bool, input: DesktopInput) -> Self {
        match input {
            DesktopInput::Frames => Self::Frames(Box::new(FrameCatalog::setup(server).await)),
            DesktopInput::Keyboard => Self::Keyboard(crate::explorer(server).await),
        }
    }
}

impl OwnedWorkflows for SimulatedOwnedOutcomes {
    async fn act(&mut self, action: Action) {
        match (self, action) {
            (Self::Frames(catalog), Action::Activate(target)) => {
                catalog.tap(target_name(target)).await;
            }
            (Self::Keyboard(host), Action::Activate(target)) => {
                assert!(host.enter_named(target_name(target)), "Activate {target:?}");
            }
            (Self::Keyboard(host), Action::PressEscape) => host.press_key("escape"),
            (Self::Keyboard(host), Action::UseCompactWindow) => {
                host.resize(size(px(640.), px(720.)));
            }
            (Self::Frames(_), Action::PressEscape | Action::UseCompactWindow) => {
                panic!("The frame path does not have a keyboard or a window");
            }
        }
    }

    fn is_shown(&mut self, target: Target) -> impl Future<Output = bool> {
        let name = target_name(target);
        ready(match self {
            Self::Frames(catalog) => catalog.node(name).is_some(),
            Self::Keyboard(host) => host.named_bounds(name).is_some(),
        })
    }

    fn text(&mut self, target: Target) -> impl Future<Output = Option<String>> {
        let name = target_name(target);
        ready(match self {
            Self::Frames(catalog) => catalog
                .node(name)
                .and_then(|node| node.text())
                .map(str::to_owned),
            Self::Keyboard(host) => host.named_text(name),
        })
    }

    fn label(&mut self, target: Target) -> impl Future<Output = Option<String>> {
        ready(match self {
            Self::Frames(catalog) => catalog
                .node(target_name(target))
                .and_then(|node| node.label())
                .map(str::to_owned),
            Self::Keyboard(_) => panic!("The keyboard path does not read labels"),
        })
    }

    fn enabled(&mut self, target: Target) -> impl Future<Output = Option<bool>> {
        ready(match self {
            Self::Frames(catalog) => catalog
                .node(target_name(target))
                .map(DesktopNode::is_enabled),
            Self::Keyboard(_) => panic!("The keyboard path does not read enabled state"),
        })
    }

    fn has_focus(&mut self, target: Target) -> impl Future<Output = bool> {
        ready(match self {
            Self::Keyboard(host) => host.focused_name().as_deref() == Some(target_name(target)),
            Self::Frames(_) => panic!("The frame path does not have a window focus"),
        })
    }
}

target_names! {

    Target::DataTableNotesRow => "data-table-select-notes",
    Target::DataTableSortTitle => "data-table-sort-title",
    Target::DataTableLoadMore => "data-table-load-more",
    Target::DataTableSelection => "data-table-selection",
    Target::DataTableGuideRow => "data-table-select-guide",
    Target::DataTableReset => "data-table-reset",
    Target::NoSavedFiles => "empty-message",
    Target::EmptyAddFile => "empty-add-file",
    Target::SavedFile => "empty-current-file",
    Target::EmptyReset => "empty-reset",
    Target::ListGoToItemFifty => "list-go-to",
    Target::ListItem50 => "list-item-50",
    Target::ListCurrent => "list-current",
    Target::ListReset => "list-reset",
    Target::PaginationNext => "pagination-next",
    Target::PaginationCurrent => "pagination-current",
    Target::PaginationLockedNext => "pagination-locked-next",
    Target::PaginationReset => "pagination-reset",
    Target::ScrollbarChangeSide => "scrollbar-change-side",
    Target::ScrollbarSide => "scrollbar-side",
    Target::ScrollbarReset => "scrollbar-reset",
    Target::TableChangeStyle => "table-change-style",
    Target::TableHeaderShared => "table-header-shared",
    Target::TableStyle => "table-style",
    Target::TableReset => "table-reset",
    Target::TreeOpenDocuments => "tree-open-documents",
    Target::TreeBrief => "tree-select-brief",
    Target::TreeCurrent => "tree-current",
    Target::TreeReset => "tree-reset",
    Target::VirtualListRestore => "virtual-list-restore",
    Target::VirtualListRow50 => "virtual-list-row-50",
    Target::VirtualListNext => "virtual-list-next",
    Target::VirtualListCurrent => "virtual-list-current",
    Target::VirtualListReset => "virtual-list-reset",
    Target::AlertWarningDismiss => "alert-reporting-dismiss",
    Target::AlertWarning => "alert-reporting",
    Target::AlertReset => "sample-reset-alert",
    Target::AlertDialogDraft => "alert-dialog-draft",
    Target::AlertDialogSync => "alert-dialog-sync",
    Target::AlertDialogResult => "alert-dialog-result",
    Target::AlertDialogConfirm => "alert-dialog-confirm",
    Target::AlertDialogModal => "alert-dialog-modal",
    Target::AlertDialogCancel => "alert-dialog-cancel",
    Target::HoverCardToggle => "hover-card-toggle",
    Target::HoverCardDetail14 => "hover-card-detail-14",
    Target::HoverCardReset => "hover-card-reset",
    Target::HoverCardDetails => "hover-card-details",
    Target::NotificationFirst => "notification-first",
    Target::NotificationSecond => "notification-second",
    Target::NotificationTaskTwo => "notification-task-two",
    Target::NotificationReset => "notification-reset",
    Target::NotificationTaskOne => "notification-task-one",
    Target::PopoverOpen => "popover-open",
    Target::PopoverForm => "popover-form",
    Target::PopoverClose => "popover-close",
    Target::ProgressStart => "progress-start",
    Target::ProgressLinear => "progress-linear",
    Target::ProgressRadial => "progress-radial",
    Target::ProgressCancel => "progress-cancel",
    Target::ProgressReset => "progress-reset",
    Target::SheetOpenEnd => "sheet-open-end",
    Target::SheetClose => "sheet-close",
    Target::SheetEndPanel => "sheet-end-panel",
    Target::SkeletonLoad => "skeleton-load",
    Target::SkeletonLoadedName => "skeleton-loaded-name",
    Target::SkeletonReset => "skeleton-reset",
    Target::SpinnerStart => "spinner-start",
    Target::SpinnerFinish => "spinner-finish",
    Target::SpinnerStatus => "spinner-status",
    Target::TooltipShortcut => "tooltip-shortcut",
    Target::TooltipRemove => "tooltip-remove",
    Target::TooltipReset => "tooltip-reset",
    Target::AttachmentPhotoRetry => "attachment-composer-image-failed-retry",
    Target::AttachmentStatementRetry => "attachment-composer-file-failed-retry-link",
    Target::AttachmentNotification => "attachment-notification",
    Target::BubbleDisclosure => "bubble-toggle-details",
    Target::BubbleAdvice => "bubble-menu-advice",
    Target::BubbleReview => "bubble-review",
    Target::ClipboardCopy => "clipboard-copy",
    Target::ClipboardConfirmation => "clipboard-confirmation",
    Target::ClipboardReset => "clipboard-reset",
    Target::DiffNext => "diff-next",
    Target::DiffUnchangedFile => "diff-unchanged",
    Target::DiffReset => "diff-reset",
    Target::EditorDiffGutters => "editor-diff-gutters",
    Target::EditorDiffGuttersStatus => "editor-diff-gutters-status",
    Target::EditorDiffRevisionBefore12 => "editor-diff-revision-before-12",
    Target::EditorDiffReset => "editor-diff-reset",
    Target::MessageRetryFile => "message-retry-file",
    Target::MessageTransfer => "message-transfer",
    Target::MessageReset => "message-reset",
    Target::MessageScrollerStart => "message-scroller-start",
    Target::MessageScrollerContinue => "message-scroller-continue",
    Target::MessageScrollerReply => "message-scroller-reply",
    Target::MessageScrollerReset => "message-scroller-reset",
    Target::MessageScrollerConversation => "message-scroller-conversation",
    Target::StoriesTab => "catalog-stories",
    Target::CollectionRow50 => "collection-row-50",
    Target::CollectionFirst => "collection-first",
    Target::CollectionReveal => "collection-reveal",
    Target::CollectionSelection => "collection-selection",
    Target::CollectionEmptyMessage => "collection-empty-message",
    Target::CollectionInsertRow => "collection-insert-row",
    Target::InterruptOpen => "interrupt-open",
    Target::InterruptDismiss => "interrupt-dismiss",
    Target::InterruptDialog => "interrupt-dialog",
    Target::InterruptAnnouncements => "interrupt-announcements",
    Target::InterruptDraftInput => "interrupt-draft-input",
    Target::InterruptStatus => "interrupt-status",
    Target::InterruptFinish => "interrupt-finish",
    Target::MessageRetryAttachment => "message-retry-attachment",
    Target::MessageAttachmentStatus => "message-attachment-status",
    Target::MessageSuccesses => "message-successes",
    Target::MessageRemoveAttachment => "message-remove-attachment",
    Target::MessageCompleteHeld => "message-complete-held",
    Target::MessageFileName => "message-file-name",
    Target::ProductUpdatesDescription => "story-description-product-updates",
    Target::CategoryMenu => "story-category",
    Target::CollectionsCategory => "story-category-collections",
    Target::LongCollectionCard => "story-card-collection-long",
    Target::ProductUpdatesCard => "story-card-product-updates",
    Target::BackToStories => "show-catalog",
    Target::AllCategories => "story-category-all",
    Target::Panel(panel) => match panel {
        PanelName::DataTable => "DataTable",
        PanelName::Empty => "Empty",
        PanelName::List => "List",
        PanelName::Pagination => "Pagination",
        PanelName::Scrollbar => "Scrollbar",
        PanelName::Table => "Table",
        PanelName::Tree => "Tree",
        PanelName::VirtualList => "VirtualList",
        PanelName::Alert => "Alert",
        PanelName::AlertDialog => "AlertDialog",
        PanelName::Dialog => "Dialog",
        PanelName::HoverCard => "HoverCard",
        PanelName::Notification => "Notification",
        PanelName::Popover => "Popover",
        PanelName::Progress => "Progress",
        PanelName::Sheet => "Sheet",
        PanelName::Skeleton => "Skeleton",
        PanelName::Spinner => "Spinner",
        PanelName::Tooltip => "Tooltip",
        PanelName::Attachment => "Attachment",
        PanelName::Bubble => "Bubble",
        PanelName::Clipboard => "Clipboard",
        PanelName::Diff => "Diff",
        PanelName::EditorDiff => "EditorDiff",
        PanelName::Message => "Message",
        PanelName::MessageScroller => "MessageScroller",
    },
    Target::Workflow(workflow) => match workflow {
        WorkflowName::CollectionLong => "collection-long",
        WorkflowName::CollectionEmpty => "collection-empty",
        WorkflowName::CollectionInsert => "collection-insert",
        WorkflowName::InterruptDraft => "interrupt-draft",
        WorkflowName::InterruptCancelTask => "interrupt-cancel-task",
        WorkflowName::InterruptAnnouncement => "interrupt-announcement",
        WorkflowName::MessageRetry => "message-retry",
        WorkflowName::MessageRemove => "message-remove",
        WorkflowName::MessageHeldRetry => "message-held-retry",
    },
    Target::Share(location, part) => share_name(location, part),
}

fn share_name(location: ShareLocation, part: SharePart) -> &'static str {
    use ShareLocation::*;
    use SharePart::*;

    match (location, part) {
        (Gallery, Open) => "gallery-dialog-share-open",
        (Gallery, FileSize) => "gallery-dialog-share-file-size",
        (Gallery, Dialog) => "gallery-dialog-share-body",
        (Gallery, Cancel) => "gallery-dialog-share-cancel",
        (Detail, Open) => "dialog-share-open",
        (Detail, FileSize) => "dialog-share-file-size",
        (Detail, Recipient) => "dialog-share-recipient",
        (Detail, DeviceNotice) => "dialog-share-notice",
        (Detail, Close) => "dialog-share-close",
        (Detail, Dialog) => "dialog-share-body",
        (Detail, Access) => "dialog-share-access",
        (Detail, CanEdit) => "dialog-share-edit",
        (Detail, Cancel) => "dialog-share-cancel",
        (Detail, Confirm) => "dialog-share-confirm",
        (Detail, Confirmation) => "dialog-share-confirmed",
        (Detail, Reset) => "dialog-share-reset",
        (Gallery, _) => panic!("The gallery fixture does not use the {part:?} target"),
    }
}
