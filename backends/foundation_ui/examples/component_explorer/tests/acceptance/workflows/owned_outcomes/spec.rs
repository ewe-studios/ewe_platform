//! Define one trigger for each named Explorer outcome.

use super::{
    dsl::{OwnedWorkflowSteps, Step},
    protocol::OwnedWorkflows,
};

pub(super) async fn act_and_observe<D: OwnedWorkflows>(driver: &mut D, steps: &[Step], name: &str) {
    let index = steps
        .iter()
        .position(|step| step.name == Some(name))
        .expect("Find the named Explorer scenario");
    let (prior, remaining) = steps.split_at(index);
    let step = &remaining[0];
    let mut dsl = OwnedWorkflowSteps::new(driver);
    dsl.given(prior).await;
    dsl.when(step.action).await;
    dsl.then(step.observations).await;
}

// An underscore marks a prerequisite without a separate outcome.
macro_rules! owned_workflow_examples {
    ($register:ident) => {
        use $crate::owned_workflows::{
            dsl::Observation::*,
            protocol::{
                Action::*, PanelName, ShareLocation::*, SharePart,
                Target::*, WorkflowName,
            },
        };

        $register! {
            DATATABLE(Frames) {
                _ => Activate(Panel(PanelName::DataTable)), [],
                _ => Activate(DataTableNotesRow), [],
                _ => Activate(DataTableSortTitle), [],
                loading_more_files_keeps_notes_selected_and_reveals_guide =>
                    Activate(DataTableLoadMore), [
                        Text(DataTableSelection, "Selected: Notes"),
                        Shown(DataTableGuideRow, true),
                    ],
                resetting_the_file_table_clears_its_selection =>
                    Activate(DataTableReset), [Text(DataTableSelection, "No selected row")],
            }
            EMPTY(Frames) {
                opening_empty_shows_the_no_saved_files_label =>
                    Activate(Panel(PanelName::Empty)), [Label(NoSavedFiles, "No saved files")],
                adding_a_file_displays_the_project_brief =>
                    Activate(EmptyAddFile), [Text(SavedFile, "Project brief.pdf")],
                resetting_the_file_example_restores_the_empty_message =>
                    Activate(EmptyReset), [Shown(NoSavedFiles, true)],
            }
            LIST(Frames) {
                _ => Activate(Panel(PanelName::List)), [],
                jumping_to_item_fifty_shows_and_selects_it =>
                    Activate(ListGoToItemFifty), [
                        Shown(ListItem50, true),
                        Text(ListCurrent, "Selected: Item 50"),
                    ],
                resetting_the_list_clears_its_selection =>
                    Activate(ListReset), [Text(ListCurrent, "No selected row")],
            }
            PAGINATION(Frames) {
                _ => Activate(Panel(PanelName::Pagination)), [],
                next_shows_page_two_and_keeps_locked_next_disabled =>
                    Activate(PaginationNext), [
                        Text(PaginationCurrent, "Page 2 of 50"),
                        Enabled(PaginationLockedNext, false),
                    ],
                resetting_pagination_returns_to_page_one =>
                    Activate(PaginationReset), [Text(PaginationCurrent, "Page 1 of 50")],
            }
            SCROLLBAR(Frames) {
                _ => Activate(Panel(PanelName::Scrollbar)), [],
                changing_scrollbar_sides_reports_top_and_left =>
                    Activate(ScrollbarChangeSide), [Text(ScrollbarSide, "Top and left")],
                reset_restores_scrollbars_to_bottom_and_right =>
                    Activate(ScrollbarReset), [Text(ScrollbarSide, "Bottom and right")],
            }
            TABLE(Frames) {
                _ => Activate(Panel(PanelName::Table)), [],
                changing_table_style_preserves_the_status_heading =>
                    Activate(TableChangeStyle), [
                        Text(TableHeaderShared, "Status"),
                        Text(TableStyle, "Bordered"),
                    ],
                resetting_the_invoice_table_restores_plain_style =>
                    Activate(TableReset), [Text(TableStyle, "Plain")],
            }
            TREE(Frames) {
                _ => Activate(Panel(PanelName::Tree)), [],
                _ => Activate(TreeOpenDocuments), [],
                selecting_the_brief_reports_the_selected_file =>
                    Activate(TreeBrief), [Text(TreeCurrent, "Selected: Project brief.pdf")],
                resetting_the_tree_hides_the_brief => Activate(TreeReset), [Shown(TreeBrief, false)],
            }
            VIRTUALLIST(Frames) {
                _ => Activate(Panel(PanelName::VirtualList)), [],
                restoring_the_virtual_list_shows_row_fifty =>
                    Activate(VirtualListRestore), [Shown(VirtualListRow50, true)],
                next_from_the_restored_virtual_list_selects_row_fifty_one =>
                    Activate(VirtualListNext), [Text(VirtualListCurrent, "Selected: Row 51")],
                resetting_the_virtual_list_clears_its_selection =>
                    Activate(VirtualListReset), [Text(VirtualListCurrent, "No selected row")],
            }
            ALERT(Frames) {
                _ => Activate(Panel(PanelName::Alert)), [],
                dismissing_the_warning_removes_it =>
                    Activate(AlertWarningDismiss), [Shown(AlertWarning, false)],
                resetting_the_alert_restores_the_warning => Activate(AlertReset), [Shown(AlertWarning, true)],
            }
            ALERTDIALOG(Frames) {
                _ => Activate(Panel(PanelName::AlertDialog)), [],
                _ => Activate(AlertDialogDraft), [],
                cancelling_the_alert_dialog_closes_it =>
                    Activate(AlertDialogCancel), [Shown(AlertDialogModal, false), Text(AlertDialogResult, "Continuing to edit")],
                _ => Activate(AlertDialogSync), [],
                confirmation_keeps_the_alert_dialog_open =>
                    Activate(AlertDialogConfirm), [Shown(AlertDialogModal, true), Text(AlertDialogResult, "Cannot close: Process still running")],
            }
            DIALOG(Frames) {
                _ => Activate(Panel(PanelName::Dialog)), [],
                opening_detail_share_shows_file_size_recipient_and_device_notice =>
                    Activate(Share(Detail, SharePart::Open)), [
                        Text(Share(Detail, SharePart::FileSize), "2.4 MB"),
                        Text(Share(Detail, SharePart::Recipient), "Maya Chen"),
                        Text(Share(Detail, SharePart::DeviceNotice), "This demo keeps the file on this device."),
                        Label(Share(Detail, SharePart::Close), "Close dialog"),
                    ],
                _ => Activate(Share(Detail, SharePart::Close)), [],
                _ => Activate(Share(Detail, SharePart::Open)), [],
                _ => Activate(Share(Detail, SharePart::Access)), [],
                _ => Activate(Share(Detail, SharePart::CanEdit)), [],
                _ => Activate(Share(Detail, SharePart::Cancel)), [],
                reopening_detail_share_after_cancel_discards_the_access_edit =>
                    Activate(Share(Detail, SharePart::Open)), [Text(Share(Detail, SharePart::Access), "Can view")],
                _ => Activate(Share(Detail, SharePart::Access)), [],
                _ => Activate(Share(Detail, SharePart::CanEdit)), [],
                confirming_detail_share_shows_confirmation =>
                    Activate(Share(Detail, SharePart::Confirm)), [Shown(Share(Detail, SharePart::Confirmation), true)],
                resetting_detail_share_removes_confirmation =>
                    Activate(Share(Detail, SharePart::Reset)), [Shown(Share(Detail, SharePart::Confirmation), false)],
            }
            HOVERCARD(Frames) {
                _ => Activate(Panel(PanelName::HoverCard)), [],
                opening_the_hover_card_shows_detail_fourteen =>
                    Activate(HoverCardToggle), [Shown(HoverCardDetail14, true)],
                resetting_the_hover_card_hides_its_details =>
                    Activate(HoverCardReset), [Shown(HoverCardDetails, false)],
            }
            NOTIFICATION(Frames) {
                _ => Activate(Panel(PanelName::Notification)), [],
                _ => Activate(NotificationFirst), [],
                _ => Activate(NotificationFirst), [],
                reporting_the_second_task_shows_its_notice =>
                    Activate(NotificationSecond), [Shown(NotificationTaskTwo, true)],
                resetting_notifications_removes_the_first_task_notice =>
                    Activate(NotificationReset), [Shown(NotificationTaskOne, false)],
            }
            POPOVER(Frames) {
                _ => Activate(Panel(PanelName::Popover)), [],
                opening_the_popover_shows_the_form => Activate(PopoverOpen), [Shown(PopoverForm, true)],
                closing_the_popover_hides_the_form => Activate(PopoverClose), [Shown(PopoverForm, false)],
            }
            PROGRESS(Frames) {
                _ => Activate(Panel(PanelName::Progress)), [],
                starting_upload_shows_sixty_percent_in_both_displays =>
                    Activate(ProgressStart), [
                        Text(ProgressLinear, "60%"),
                        Text(ProgressRadial, "60%"),
                    ],
                cancelling_upload_reports_cancellation =>
                    Activate(ProgressCancel), [Text(ProgressLinear, "Cancelled")],
                resetting_upload_restores_the_sample_label =>
                    Activate(ProgressReset), [Text(ProgressRadial, "Sample upload")],
            }
            SHEET(Frames) {
                _ => Activate(Panel(PanelName::Sheet)), [],
                _ => Activate(SheetOpenEnd), [],
                closing_the_end_sheet_hides_its_panel => Activate(SheetClose), [Shown(SheetEndPanel, false)],
            }
            SKELETON(Frames) {
                _ => Activate(Panel(PanelName::Skeleton)), [],
                loading_the_profile_shows_morgan_lee =>
                    Activate(SkeletonLoad), [Text(SkeletonLoadedName, "Morgan Lee")],
                resetting_the_profile_removes_the_loaded_name =>
                    Activate(SkeletonReset), [Shown(SkeletonLoadedName, false)],
            }
            SPINNER(Frames) {
                _ => Activate(Panel(PanelName::Spinner)), [],
                _ => Activate(SpinnerStart), [],
                finishing_the_task_removes_the_spinner_status =>
                    Activate(SpinnerFinish), [Shown(SpinnerStatus, false)],
            }
            TOOLTIP(Frames) {
                opening_tooltip_shows_the_shortcut_control =>
                    Activate(Panel(PanelName::Tooltip)), [Shown(TooltipShortcut, true)],
                removing_the_tooltip_control_hides_it =>
                    Activate(TooltipRemove), [Shown(TooltipShortcut, false)],
                resetting_the_tooltip_restores_the_shortcut_control =>
                    Activate(TooltipReset), [Shown(TooltipShortcut, true)],
            }
            ATTACHMENT(Frames) {
                _ => Activate(Panel(PanelName::Attachment)), [],
                retrying_the_photo_keeps_the_statement_retry_available =>
                    Activate(AttachmentPhotoRetry), [
                        Text(AttachmentNotification, "Retrying photo.png…"),
                        Shown(AttachmentStatementRetry, true),
                    ],
                retrying_the_statement_identifies_that_file =>
                    Activate(AttachmentStatementRetry), [
                        Text(AttachmentNotification, "Retrying Q3 statement.pdf…"),
                        Shown(AttachmentPhotoRetry, true),
                    ],
            }
            BUBBLE(Frames) {
                _ => Activate(Panel(PanelName::Bubble)), [],
                expanding_the_review_shows_the_menu_advice =>
                    Activate(BubbleDisclosure), [Text(BubbleDisclosure, "Show less"), Text(BubbleAdvice, "Update the menu focus token separately from its pointer hover state.")],
                collapsing_the_review_keeps_the_opening_line =>
                    Activate(BubbleDisclosure), [Text(BubbleDisclosure, "Show more"), Shown(BubbleAdvice, false), Text(BubbleReview, "The accessibility review found two focus states that need more contrast.")],
            }
            CLIPBOARD(Frames) {
                _ => Activate(Panel(PanelName::Clipboard)), [],
                copying_the_brief_reports_the_copied_file_name =>
                    Activate(ClipboardCopy), [Text(ClipboardConfirmation, "Copied: Project brief.pdf")],
                resetting_clipboard_feedback_reports_ready_to_copy =>
                    Activate(ClipboardReset), [Text(ClipboardConfirmation, "Ready to copy")],
            }
            DIFF(Frames) {
                _ => Activate(Panel(PanelName::Diff)), [],
                _ => Activate(DiffNext), [],
                choosing_an_unchanged_file_disables_next_change =>
                    Activate(DiffUnchangedFile), [Enabled(DiffNext, false)],
                resetting_diff_restores_the_next_change_control => Activate(DiffReset), [Shown(DiffNext, true)],
            }
            EDITORDIFF(Frames) {
                _ => Activate(Panel(PanelName::EditorDiff)), [],
                showing_line_numbers_preserves_the_later_before_revision =>
                    Activate(EditorDiffGutters), [
                        Text(EditorDiffGuttersStatus, "Line numbers shown"),
                        Shown(EditorDiffRevisionBefore12, true),
                    ],
                resetting_editor_diff_hides_line_numbers =>
                    Activate(EditorDiffReset), [Text(EditorDiffGuttersStatus, "Line numbers hidden")],
            }
            MESSAGE(Frames) {
                _ => Activate(Panel(PanelName::Message)), [],
                retrying_the_message_attachment_reports_available =>
                    Activate(MessageRetryFile), [Text(MessageTransfer, "Attachment available")],
                resetting_the_message_reports_the_attachment_failure =>
                    Activate(MessageReset), [Text(MessageTransfer, "Attachment failed")],
            }
            MESSAGESCROLLER(Frames) {
                _ => Activate(Panel(PanelName::MessageScroller)), [],
                _ => Activate(MessageScrollerStart), [],
                continuing_the_response_shows_the_completed_reply =>
                    Activate(MessageScrollerContinue), [Text(MessageScrollerReply, "The sample response is ready.")],
                resetting_the_response_restores_the_conversation =>
                    Activate(MessageScrollerReset), [Shown(MessageScrollerConversation, true)],
            }
            COLLECTION_LONG(Frames) {
                _ => Activate(StoriesTab), [],
                _ => Activate(Workflow(WorkflowName::CollectionLong)), [],
                _ => Activate(CollectionRow50), [],
                _ => Activate(CollectionFirst), [],
                revealing_row_fifty_preserves_its_selection =>
                    Activate(CollectionReveal), [Text(CollectionSelection, "Selected: Row 50")],
            }
            COLLECTION_EMPTY(Frames) {
                _ => Activate(StoriesTab), [],
                opening_the_empty_collection_reports_no_rows =>
                    Activate(Workflow(WorkflowName::CollectionEmpty)), [Text(CollectionEmptyMessage, "No rows")],
            }
            COLLECTION_INSERT(Frames) {
                _ => Activate(StoriesTab), [],
                _ => Activate(Workflow(WorkflowName::CollectionInsert)), [],
                _ => Activate(CollectionRow50), [],
                inserting_a_row_preserves_row_fifty_selection =>
                    Activate(CollectionInsertRow), [Text(CollectionSelection, "Selected: Row 50")],
            }
            INTERRUPT_DRAFT(Frames) {
                _ => Activate(StoriesTab), [],
                _ => Activate(Workflow(WorkflowName::InterruptDraft)), [],
                _ => Activate(InterruptOpen), [],
                dismissing_the_interruption_keeps_the_draft_and_reports_no_task_result =>
                    Activate(InterruptDismiss), [
                        Shown(InterruptDialog, false),
                        Text(InterruptAnnouncements, "Task reports: 0"),
                        Shown(InterruptDraftInput, true),
                    ],
            }
            INTERRUPT_CANCEL_TASK(Frames) {
                _ => Activate(StoriesTab), [],
                _ => Activate(Workflow(WorkflowName::InterruptCancelTask)), [],
                _ => Activate(InterruptOpen), [],
                cancelling_the_interrupted_task_reports_one_cancellation =>
                    Activate(Workflow(WorkflowName::InterruptCancelTask)), [
                        Text(InterruptStatus, "Task cancelled"),
                        Text(InterruptAnnouncements, "Task reports: 1"),
                    ],
            }
            INTERRUPT_ANNOUNCEMENT(Frames) {
                _ => Activate(StoriesTab), [],
                _ => Activate(Workflow(WorkflowName::InterruptAnnouncement)), [],
                _ => Activate(InterruptOpen), [],
                finishing_the_task_reports_once_and_leaves_the_interruption_open =>
                    Activate(InterruptFinish), [
                        Text(InterruptStatus, "Task completed"),
                        Shown(InterruptDialog, true),
                        Text(InterruptAnnouncements, "Task reports: 1"),
                    ],
            }
            MESSAGE_RETRY(Frames) {
                _ => Activate(StoriesTab), [],
                _ => Activate(Workflow(WorkflowName::MessageRetry)), [],
                retrying_the_workflow_attachment_completes_one_file =>
                    Activate(MessageRetryAttachment), [
                        Text(MessageAttachmentStatus, "One file attached"),
                        Text(MessageSuccesses, "Attachments completed: 1"),
                    ],
            }
            MESSAGE_REMOVE(Frames) {
                _ => Activate(StoriesTab), [],
                _ => Activate(Workflow(WorkflowName::MessageRemove)), [],
                removing_the_workflow_attachment_reports_no_attachment =>
                    Activate(MessageRemoveAttachment), [Text(MessageAttachmentStatus, "No attachment")],
            }
            MESSAGE_HELD_RETRY(Frames) {
                _ => Activate(StoriesTab), [],
                _ => Activate(Workflow(WorkflowName::MessageHeldRetry)), [],
                _ => Activate(MessageRetryAttachment), [],
                _ => Activate(MessageRemoveAttachment), [],
                completing_the_held_retry_does_not_restore_the_removed_file =>
                    Activate(MessageCompleteHeld), [
                        Shown(MessageFileName, false),
                        Text(MessageSuccesses, "Attachments completed: 0"),
                    ],
            }
            STORY_CATEGORY(Frames) {
                opening_stories_describes_the_product_updates_example =>
                    Activate(StoriesTab), [Text(ProductUpdatesDescription, "Choose whether to receive product updates.")],
                _ => Activate(CategoryMenu), [],
                choosing_collections_shows_the_long_collection_and_hides_product_updates =>
                    Activate(CollectionsCategory), [
                        Shown(LongCollectionCard, true),
                        Shown(ProductUpdatesCard, false),
                    ],
                _ => Activate(Workflow(WorkflowName::CollectionLong)), [],
                back_from_the_long_collection_restores_the_category_filter =>
                    Activate(BackToStories), [
                        Shown(LongCollectionCard, true),
                        Shown(ProductUpdatesCard, false),
                    ],
                _ => Activate(CategoryMenu), [],
                choosing_all_categories_restores_the_product_updates_card =>
                    Activate(AllCategories), [Shown(ProductUpdatesCard, true)],
            }
            GALLERY_SHARE(Frames) {
                opening_gallery_share_shows_the_file_size =>
                    Activate(Share(Gallery, SharePart::Open)), [Text(Share(Gallery, SharePart::FileSize), "2.4 MB")],
                cancelling_gallery_share_closes_the_dialog =>
                    Activate(Share(Gallery, SharePart::Cancel)), [Shown(Share(Gallery, SharePart::Dialog), false)],
            }
            DETAIL_SHARE_KEYBOARD(Keyboard) {
                _ => Activate(Panel(PanelName::Dialog)), [],
                _ => Activate(Share(Detail, SharePart::Open)), [],
                _ => UseCompactWindow, [],
                closing_detail_share_hides_it_and_returns_focus =>
                    Activate(Share(Detail, SharePart::Close)), [
                        Shown(Share(Detail, SharePart::Dialog), false),
                        Focused(Share(Detail, SharePart::Open)),
                    ],
                _ => Activate(Share(Detail, SharePart::Open)), [],
                _ => Activate(Share(Detail, SharePart::Access)), [],
                _ => Activate(Share(Detail, SharePart::CanEdit)), [],
                escape_closes_detail_share_and_returns_focus =>
                    PressEscape, [
                        Shown(Share(Detail, SharePart::Dialog), false),
                        Focused(Share(Detail, SharePart::Open)),
                    ],
                reopening_after_escape_discards_the_access_edit =>
                    Activate(Share(Detail, SharePart::Open)), [Text(Share(Detail, SharePart::Access), "Can view")],
            }
            DETAIL_SHARE_KEYBOARD_CANCEL(Keyboard) {
                _ => Activate(Panel(PanelName::Dialog)), [],
                _ => Activate(Share(Detail, SharePart::Open)), [],
                cancelling_detail_share_closes_it_and_returns_focus =>
                    Activate(Share(Detail, SharePart::Cancel)), [
                        Shown(Share(Detail, SharePart::Dialog), false),
                        Focused(Share(Detail, SharePart::Open)),
                    ],
            }
        }
    };
}

pub(super) use owned_workflow_examples;
