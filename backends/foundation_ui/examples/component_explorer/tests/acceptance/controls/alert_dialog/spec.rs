//! Define the actions and outcomes for every `AlertDialog` example.

use super::{
    dsl::{near, AlertDialogExample, AlertDialogSteps, Example, Steps},
    protocol::{AlertDialogPanel, Gallery, Rect},
};
const DRAFT: Example = Example {
    id: "alert-dialog-draft",
    heading: "Default",
    description: "Compose the header, message, and footer actions.",
    trigger: "Discard Draft",
    title: Some("Discard unsaved changes?"),
    body: "Your edits since the last save will be permanently lost.",
    cancel: Some("Cancel"),
    action: "Discard",
};
const FILE: Example = Example {
    id: "alert-dialog-file",
    heading: "Imperative API",
    description: "Open an alert directly from the window.",
    trigger: "Delete File",
    title: Some("Delete File"),
    body: "Are you sure you want to delete this file? This action cannot be undone.",
    cancel: Some("Cancel"),
    action: "Delete",
};
const PERMISSION: Example = Example {
    id: "alert-dialog-permission",
    heading: "Icon",
    description: "Add a visual cue above the title.",
    trigger: "Request Permission",
    title: Some("Network Permission Required"),
    body: concat!(
        "We need your permission to access the network to ",
        "provide better services. Please allow network access in your system settings."
    ),
    cancel: Some("Deny"),
    action: "Allow",
};
const ACCOUNT: Example = Example {
    id: "alert-dialog-account",
    heading: "Destructive",
    description: "Use a destructive action for irreversible choices.",
    trigger: "Delete Account",
    title: Some("Delete Account"),
    body: concat!(
        "This will permanently delete your account and all associated data. ",
        "This action cannot be undone."
    ),
    cancel: Some("Cancel"),
    action: "Delete",
};
const UNTITLED: Example = Example {
    id: "alert-dialog-untitled",
    heading: "Without title",
    description: "Render content without a heading.",
    trigger: "Continue without Title",
    title: None,
    body: "Continue with this action?",
    cancel: Some("Cancel"),
    action: "OK",
};
const SESSION: Example = Example {
    id: "alert-dialog-session",
    heading: "Custom footer",
    description: "Replace the default action row.",
    trigger: "Show Session Expiry",
    title: Some("Session Expired"),
    body: "Your session has expired due to inactivity. Please log in again to continue.",
    cancel: None,
    action: "Sign in",
};
const UPDATE: Example = Example {
    id: "alert-dialog-update",
    heading: "Custom content",
    description: "Style header and footer regions independently.",
    trigger: "Install Update",
    title: Some("Update Available"),
    body: "A new version (v2.0.0) is available. This update includes new features and bug fixes.",
    cancel: Some("Later"),
    action: "Update",
};
const NOTICE: Example = Example {
    id: "alert-dialog-notice",
    heading: "Keyboard",
    description: "Disable keyboard dismissal when required.",
    trigger: "Review Notice",
    title: Some("Important Notice"),
    body: "Please read this important notice carefully before proceeding.",
    cancel: None,
    action: "Got It",
};
const CONFIRMATION: Example = Example {
    id: "alert-dialog-confirmation",
    heading: "Confirm mode",
    description: "Provide standard OK and Cancel actions.",
    trigger: "Open Confirmation",
    title: Some("Are you sure?"),
    body: "Continue with this action?",
    cancel: Some("Cancel"),
    action: "OK",
};
const SYNC: Example = Example {
    id: "alert-dialog-sync",
    heading: "Prevent close",
    description: "Callbacks can keep the dialog open.",
    trigger: "Close During Sync",
    title: Some("Sync in progress"),
    body: "Your changes are still syncing. The dialog remains open until syncing finishes.",
    cancel: Some("Wait"),
    action: "Close",
};
const SECTIONS: [Example; 10] = [
    DRAFT,
    FILE,
    PERMISSION,
    ACCOUNT,
    UNTITLED,
    SESSION,
    UPDATE,
    NOTICE,
    CONFIRMATION,
    SYNC,
];

#[allow(dead_code)]
impl<D: Gallery> Steps<D> {
    pub(super) fn open_alertdialog(&mut self) {
        self.launcher_layout();
    }
    pub(super) fn choose_discard_draft(&mut self) {
        let e = &DRAFT;
        self.open(e);
    }
    pub(super) fn choose_cancel(&mut self) {
        let e = &DRAFT;
        self.open(e);
        self.0.click("alert-dialog-cancel");
        self.closed(e, Some("Continuing to edit"));
    }
    pub(super) fn choose_discard(&mut self) {
        let e = &DRAFT;
        self.open(e);
        self.0.click("alert-dialog-confirm");
        self.closed(e, Some("Draft discarded"));
    }
    pub(super) fn confirm_delete(&mut self) {
        let e = &FILE;
        self.open(e);
        self.0.click("alert-dialog-confirm");
        self.closed(e, Some("File deleted"));
    }
    pub(super) fn choose_request_permission(&mut self) {
        let e = &PERMISSION;
        self.open(e);
    }
    pub(super) fn choose_allow(&mut self) {
        let e = &PERMISSION;
        self.open(e);
        self.0.click("alert-dialog-confirm");
        self.closed(e, Some("Thank you for allowing network access"));
    }
    pub(super) fn choose_deny(&mut self) {
        let e = &PERMISSION;
        self.open(e);
        self.0.click("alert-dialog-cancel");
        self.closed(e, None);
    }
    pub(super) fn confirm_account_deletion(&mut self) {
        let e = &ACCOUNT;
        self.open(e);
        self.0.click("alert-dialog-confirm");
        self.closed(e, Some("Your account has been deleted"));
    }
    pub(super) fn choose_continue_without_title(&mut self) {
        let e = &UNTITLED;
        self.open(e);
    }
    pub(super) fn choose_sign_in(&mut self) {
        let e = &SESSION;
        self.open(e);
        self.0.click("alert-dialog-confirm");
        self.closed(e, Some("Redirecting to login..."));
    }
    pub(super) fn choose_later(&mut self) {
        let e = &UPDATE;
        self.open(e);
        self.0.click("alert-dialog-cancel");
        self.closed(e, Some("Update postponed"));
    }
    pub(super) fn choose_update(&mut self) {
        let e = &UPDATE;
        self.open(e);
        self.0.click("alert-dialog-confirm");
        self.closed(e, Some("Starting update..."));
    }
    pub(super) fn press_escape(&mut self) {
        let e = &NOTICE;
        self.open(e);
        self.0.key("escape");
        self.remains(e, None);
    }
    pub(super) fn choose_got_it(&mut self) {
        let e = &NOTICE;
        self.open(e);
        self.0.click("alert-dialog-confirm");
        self.closed(e, None);
    }
    pub(super) fn open_confirmation(&mut self) {
        let e = &CONFIRMATION;
        self.open(e);
    }
    pub(super) fn choose_close(&mut self) {
        let e = &SYNC;
        self.open(e);
        self.0.click("alert-dialog-confirm");
        self.closed(e, Some("Sync cancelled"));
    }
    pub(super) fn choose_wait(&mut self) {
        let e = &SYNC;
        self.open(e);
        self.0.click("alert-dialog-cancel");
        self.remains(e, Some("Waiting..."));
    }
    pub(super) fn choose_delete_file(&mut self) {
        let e = &FILE;
        self.open(e);
    }
    pub(super) fn cancel_file_deletion(&mut self) {
        let e = &FILE;
        self.open(e);
        self.0.click("alert-dialog-cancel");
        self.closed(e, None);
    }
    pub(super) fn choose_delete_account(&mut self) {
        let e = &ACCOUNT;
        self.open(e);
    }
    pub(super) fn cancel_account_deletion(&mut self) {
        let e = &ACCOUNT;
        self.open(e);
        self.0.click("alert-dialog-cancel");
        self.closed(e, None);
    }
    pub(super) fn choose_cancel_without_a_title(&mut self) {
        let e = &UNTITLED;
        self.open(e);
        self.0.click("alert-dialog-cancel");
        self.closed(e, None);
    }
    pub(super) fn choose_ok_without_a_title(&mut self) {
        let e = &UNTITLED;
        self.open(e);
        self.0.click("alert-dialog-confirm");
        self.closed(e, None);
    }
    pub(super) fn choose_show_session_expiry(&mut self) {
        let e = &SESSION;
        self.open(e);
    }
    pub(super) fn choose_install_update(&mut self) {
        let e = &UPDATE;
        self.open(e);
    }
    pub(super) fn choose_review_notice(&mut self) {
        let e = &NOTICE;
        self.open(e);
    }
    pub(super) fn choose_ok_in_confirm_mode(&mut self) {
        let e = &CONFIRMATION;
        self.open(e);
        self.0.click("alert-dialog-confirm");
        self.closed(e, None);
        self.open(&DRAFT);
    }
    pub(super) fn choose_cancel_in_confirm_mode(&mut self) {
        let e = &CONFIRMATION;
        self.open(e);
        self.0.click("alert-dialog-cancel");
        self.closed(e, None);
    }
    pub(super) fn choose_close_during_sync(&mut self) {
        let e = &SYNC;
        self.open(e);
    }
    fn move_focus(&mut self, start: &str, key: &str, end: &str) {
        self.open(&CONFIRMATION);
        self.0.focus_control(start);
        assert_eq!(self.0.focus(), start);
        self.0.key(key);
        assert_eq!(self.0.focus(), end);
        self.remains(&CONFIRMATION, None);
    }
    pub(super) fn tab_from_cancel(&mut self) {
        self.move_focus("alert-dialog-cancel", "tab", "alert-dialog-confirm");
    }
    pub(super) fn tab_from_confirm(&mut self) {
        self.move_focus("alert-dialog-confirm", "tab", "alert-dialog-cancel");
    }
    pub(super) fn shift_tab_from_cancel(&mut self) {
        self.move_focus("alert-dialog-cancel", "shift-tab", "alert-dialog-confirm");
    }
    pub(super) fn shift_tab_from_confirm(&mut self) {
        self.move_focus("alert-dialog-confirm", "shift-tab", "alert-dialog-cancel");
    }
    pub(super) fn read_the_network_instructions(&mut self) {
        let e = &PERMISSION;
        self.open(e);
    }
    pub(super) fn press_escape_while_syncing(&mut self) {
        let e = &SYNC;
        self.open(e);
        self.0.key("escape");
        self.closed(e, Some("Sync cancelled"));
    }
    pub(super) fn click_the_close_cross_while_syncing(&mut self) {
        let e = &SYNC;
        self.open(e);
        self.0.click("alert-dialog-cross");
        self.closed(e, Some("Sync cancelled"));
    }
    pub(super) fn click_outside_the_confirmation(&mut self) {
        let e = &CONFIRMATION;
        self.open(e);
        self.click_background(&SYNC);
        self.remains(e, None);
    }
    pub(super) fn compare_the_visible_headings_and_descriptions(&mut self) {
        for e in SECTIONS {
            self.read(&format!("{}-title", e.id), e.heading);
            self.read(&format!("{}-description", e.id), e.description);
        }
    }

    pub(super) fn read_the_page_description(&mut self) {
        self.read(
            "panel-description",
            "Require a response before the user can continue.",
        );
    }

    pub(super) fn scroll_from_default_to_prevent_close(&mut self) {
        self.0.resize(1141., 1399.);
        let first = self.read(DRAFT.id, DRAFT.trigger);
        near(first.y, 252.);
        near(first.middle(), 698.);
        near(self.rect("alert-dialog-notice-frame").y, 1390.);
        assert!(self.0.bounds(SYNC.id).is_none_or(|r| r.y >= 1370.));
        self.0
            .scroll(first.middle(), first.y + first.height / 2., -660.);
        let last = self.read(SYNC.id, SYNC.trigger);
        let frame = self.rect("alert-dialog-sync-frame");
        assert!(frame.y >= 135. && frame.bottom() <= 1370.);
        near(frame.height, 66.);
        near(last.middle(), frame.middle());
        near(last.y - frame.y, 17.);
        near(last.height, 32.);
        self.0.click(SYNC.id);
        self.read("alert-dialog-title", "Sync in progress");
        self.read("alert-dialog-cancel", "Wait");
        self.0.click("alert-dialog-cancel");
        self.read("alert-dialog-result", "Waiting...");
        self.read("alert-dialog-title", "Sync in progress");
    }

    pub(super) fn inspect_discard_footer_and_overlay(&mut self) {
        let viewport = Rect {
            x: 0.,
            y: 0.,
            width: 1141.,
            height: 2000.,
        };
        assert!(!self.0.fill(viewport, 0x0000_000d));
        self.0.click(DRAFT.id);
        self.read("alert-dialog-title", "Discard unsaved changes?");
        let footer = self.rect("alert-dialog-footer");
        assert!(self.0.fill(viewport, 0x0000_000d), "Dim the full window");
        assert!(self.0.fill(footer, 0xf5f5_f5ff), "Muted footer");
        assert!(
            self.0.top_border(footer, 0x00e5_e5e5, 1.),
            "One pixel above the footer"
        );
        self.0.click("alert-dialog-cancel");
        self.closed(&DRAFT, Some("Continuing to edit"));
        assert!(!self.0.fill(viewport, 0x0000_000d));
    }

    pub(super) fn inspect_update_footer(&mut self) {
        self.0.click(UPDATE.id);
        self.read("alert-dialog-title", "Update Available");
        let footer = self.rect("alert-dialog-footer");
        let modal = self.rect("alert-dialog-modal");
        near(footer.x - modal.x, 17.);
        near(modal.bottom() - footer.bottom(), 17.);
        let y = footer.y + footer.height / 2.;
        assert!(
            self.0.background_at(modal.x + 9., y, 0xffff_ffff),
            "White margin"
        );
        assert!(
            self.0.background_at(footer.middle(), y, 0xf5f5_f5ff),
            "Muted button gap"
        );
        assert!(
            !self.0.top_border(footer, 0x00e5_e5e5, 1.),
            "No discard separator"
        );
    }

    fn launcher_layout(&mut self) {
        self.read("panel-title", "AlertDialog");
        let intro = self.rect("panel-description");
        let mut previous = None;
        for (e, measured_width) in SECTIONS.into_iter().zip([
            Some(108.),
            Some(90.),
            Some(150.),
            Some(121.),
            Some(164.),
            Some(156.),
            Some(112.),
            None,
            None,
            None,
        ]) {
            let title = self.rect(&format!("{}-title", e.id));
            let description = self.rect(&format!("{}-description", e.id));
            let frame = self.rect(&format!("{}-frame", e.id));
            let button = self.read(e.id, e.trigger);
            assert!(
                intro.bottom() <= title.y
                    && title.bottom() <= description.y
                    && description.bottom() <= frame.y
            );
            near(title.x, frame.x);
            near(description.x, frame.x);
            near(frame.x, 271.);
            near(frame.width, 854.);
            if let Some(width) = measured_width {
                near(button.width, width);
            }
            near(frame.height, 66.);
            near(button.height, 32.);
            near(button.middle(), frame.middle());
            near(button.y - frame.y, 17.);
            assert!(button.width < frame.width);
            if let Some(y) = previous {
                near(frame.y - y, 165.);
            } else {
                near(frame.y, 235.);
            }
            previous = Some(frame.y);
            if e.trigger == "Delete Account" {
                assert_eq!(self.0.color(e.id), "#EF4444");
            }
        }
        assert!(self.0.bounds("alert-dialog-modal").is_none());
    }
}

/// Run one named step from an `AlertDialogExample` after its prior steps.
#[allow(dead_code)]
pub(super) struct AlertDialogSpec<'a, D> {
    driver: &'a mut D,
}

#[allow(dead_code)]
impl<'a, D: AlertDialogPanel> AlertDialogSpec<'a, D> {
    pub(super) fn new(driver: &'a mut D) -> Self {
        Self { driver }
    }

    pub(super) async fn act_and_observe(&mut self, example: &AlertDialogExample, name: &str) {
        let index = example
            .steps
            .iter()
            .position(|step| step.name == Some(name))
            .expect("Find the named AlertDialog example step");
        let (prior, remaining) = example.steps.split_at(index);
        let step = &remaining[0];
        let mut dsl = AlertDialogSteps::new(self.driver);
        dsl.given(prior).await;
        dsl.when(step).await;
        dsl.then(step.then).await;
    }
}

// Name each checked action beside its observations. An underscore marks setup.
#[allow(unused_macros)]
macro_rules! alert_dialog_examples {
    ($register:ident) => {
        use super::{
            dsl::Observation::{Closed, Layout as CheckLayout, Text, Visible},
            protocol::{
                Action::{Click, ClickBackdrop, Key},
                Key::Escape,
                Layout::{
                    CrossInHeader, FullWidthConfirm, HeaderIconLeading, HeaderIconTopCentered,
                    HorizontalActions, VerticalActions,
                },
                Target::{
                    Account, AccountDescription, AccountHeading, Cancel, Confirm, Confirmation,
                    ConfirmationDescription, ConfirmationHeading, Cross, Draft, DraftDescription,
                    DraftHeading, File, FileDescription, FileHeading, Icon, Message, Modal, Notice,
                    NoticeDescription, NoticeHeading, Notification, PanelDescription, PanelTitle,
                    Permission, PermissionDescription, PermissionHeading, Reset, Result, Session,
                    SessionDescription, SessionHeading, Sync, SyncDescription, SyncHeading, Title,
                    Untitled, UntitledDescription, UntitledHeading, Update, UpdateDescription,
                    UpdateHeading,
                },
            },
        };

        $register! {
            SECTIONS {
                all_section_headings_descriptions_and_triggers_render => Click(Reset),
                    [
                        Text(PanelTitle, "AlertDialog"),
                        Text(PanelDescription, "Require a response before the user can continue."),
                        Text(DraftHeading, "Default"),
                        Text(DraftDescription, "Compose the header, message, and footer actions."),
                        Text(Draft, "Discard Draft"),
                        Text(FileHeading, "Imperative API"),
                        Text(FileDescription, "Open an alert directly from the window."),
                        Text(File, "Delete File"),
                        Text(PermissionHeading, "Icon"),
                        Text(PermissionDescription, "Add a visual cue above the title."),
                        Text(Permission, "Request Permission"),
                        Text(AccountHeading, "Destructive"),
                        Text(AccountDescription, "Use a destructive action for irreversible choices."),
                        Text(Account, "Delete Account"),
                        Text(UntitledHeading, "Without title"),
                        Text(UntitledDescription, "Render content without a heading."),
                        Text(Untitled, "Continue without Title"),
                        Text(SessionHeading, "Custom footer"),
                        Text(SessionDescription, "Replace the default action row."),
                        Text(Session, "Show Session Expiry"),
                        Text(UpdateHeading, "Custom content"),
                        Text(UpdateDescription, "Style header and footer regions independently."),
                        Text(Update, "Install Update"),
                        Text(NoticeHeading, "Keyboard"),
                        Text(NoticeDescription, "Disable keyboard dismissal when required."),
                        Text(Notice, "Review Notice"),
                        Text(ConfirmationHeading, "Confirm mode"),
                        Text(ConfirmationDescription, "Provide standard OK and Cancel actions."),
                        Text(Confirmation, "Open Confirmation"),
                        Text(SyncHeading, "Prevent close"),
                        Text(SyncDescription, "Callbacks can keep the dialog open."),
                        Text(Sync, "Close During Sync"),
                        Text(Reset, "Reset sample"),
                    ],
            }
            DRAFT {
                default_draft_opens_with_copy_and_horizontal_actions => Click(Draft),
                    [
                        Visible(Modal, true),
                        Text(Title, "Discard unsaved changes?"),
                        Text(Message, "Your edits since the last save will be permanently lost."),
                        Text(Cancel, "Cancel"),
                        Text(Confirm, "Discard"),
                        CheckLayout(HorizontalActions),
                    ],
                default_draft_cancel_shows_feedback => Click(Cancel),
                    [Closed(Draft, Some("Continuing to edit"))],
                reset_clears_draft_cancel_feedback => Click(Reset),
                    [Visible(Notification, false), Visible(Result, false)],
                _ => Click(Draft), [Visible(Modal, true)],
                default_draft_discard_shows_feedback => Click(Confirm),
                    [Closed(Draft, Some("Draft discarded"))],
                reset_clears_draft_discard_feedback => Click(Reset),
                    [Visible(Notification, false), Visible(Result, false)],
                _ => Click(Draft), [Visible(Modal, true)],
                default_draft_escape_cancels => Key(Escape),
                    [Closed(Draft, Some("Continuing to edit"))],
                _ => Click(Reset), [Visible(Result, false)],
            }
            IMPERATIVE_FILE {
                imperative_file_opens_with_leading_icon => Click(File),
                    [
                        Visible(Modal, true),
                        Visible(Icon, true),
                        Text(Title, "Delete File"),
                        Text(Message, "Are you sure you want to delete this file? This action cannot be undone."),
                        Text(Cancel, "Cancel"),
                        Text(Confirm, "Delete"),
                        CheckLayout(HeaderIconLeading),
                    ],
                imperative_file_cancel_closes_without_result => Click(Cancel),
                    [Closed(File, None)],
                _ => Click(File), [Visible(Modal, true)],
                imperative_file_delete_shows_feedback => Click(Confirm),
                    [Closed(File, Some("File deleted"))],
                _ => Click(Reset), [Visible(Result, false)],
            }
            ICON_PERMISSION {
                permission_opens_with_top_icon_and_vertical_actions => Click(Permission),
                    [
                        Visible(Modal, true),
                        Visible(Icon, true),
                        Text(Title, "Network Permission Required"),
                        Text(Message, "We need your permission to access the network to provide better services. Please allow network access in your system settings."),
                        Text(Cancel, "Deny"),
                        Text(Confirm, "Allow"),
                        CheckLayout(HeaderIconTopCentered),
                        CheckLayout(VerticalActions),
                    ],
                permission_deny_closes_without_result => Click(Cancel),
                    [Closed(Permission, None)],
                _ => Click(Permission), [Visible(Modal, true)],
                permission_allow_shows_feedback => Click(Confirm),
                    [Closed(Permission, Some("Thank you for allowing network access"))],
                _ => Click(Reset), [Visible(Result, false)],
            }
            DESTRUCTIVE_ACCOUNT {
                destructive_account_opens => Click(Account),
                    [
                        Visible(Modal, true),
                        Text(Title, "Delete Account"),
                        Text(Message, "This will permanently delete your account and all associated data. This action cannot be undone."),
                        Text(Cancel, "Cancel"),
                        Text(Confirm, "Delete"),
                    ],
                destructive_account_cancel_closes_without_result => Click(Cancel),
                    [Closed(Account, None)],
                _ => Click(Account), [Visible(Modal, true)],
                destructive_account_delete_shows_feedback => Click(Confirm),
                    [Closed(Account, Some("Your account has been deleted"))],
                _ => Click(Reset), [Visible(Result, false)],
            }
            WITHOUT_TITLE {
                untitled_opens_without_title => Click(Untitled),
                    [
                        Visible(Modal, true),
                        Visible(Title, false),
                        Text(Message, "Continue with this action?"),
                        Text(Cancel, "Cancel"),
                        Text(Confirm, "OK"),
                    ],
                untitled_cancel_closes_without_result => Click(Cancel),
                    [Closed(Untitled, None)],
                _ => Click(Untitled), [Visible(Modal, true)],
                untitled_confirm_closes_without_result => Click(Confirm),
                    [Closed(Untitled, None)],
            }
            CUSTOM_FOOTER_SESSION {
                custom_footer_renders_single_full_width_action => Click(Session),
                    [
                        Visible(Modal, true),
                        Visible(Cancel, false),
                        Text(Title, "Session Expired"),
                        Text(Message, "Your session has expired due to inactivity. Please log in again to continue."),
                        Text(Confirm, "Sign in"),
                        CheckLayout(FullWidthConfirm),
                    ],
                custom_footer_sign_in_shows_feedback => Click(Confirm),
                    [Closed(Session, Some("Redirecting to login..."))],
                _ => Click(Reset), [Visible(Result, false)],
            }
            CUSTOM_CONTENT_UPDATE {
                custom_content_update_opens => Click(Update),
                    [
                        Visible(Modal, true),
                        Text(Title, "Update Available"),
                        Text(Message, "A new version (v2.0.0) is available. This update includes new features and bug fixes."),
                        Text(Cancel, "Later"),
                        Text(Confirm, "Update"),
                        CheckLayout(HorizontalActions),
                    ],
                custom_content_later_shows_feedback => Click(Cancel),
                    [Closed(Update, Some("Update postponed"))],
                _ => Click(Reset), [Visible(Result, false)],
                _ => Click(Update), [Visible(Modal, true)],
                custom_content_update_shows_feedback => Click(Confirm),
                    [Closed(Update, Some("Starting update..."))],
                _ => Click(Reset), [Visible(Result, false)],
            }
            KEYBOARD_NOTICE {
                keyboard_notice_opens_without_cancel => Click(Notice),
                    [
                        Visible(Modal, true),
                        Visible(Cancel, false),
                        Text(Title, "Important Notice"),
                        Text(Message, "Please read this important notice carefully before proceeding."),
                        Text(Confirm, "Got It"),
                    ],
                keyboard_notice_ignores_escape => Key(Escape),
                    [Visible(Modal, true), Visible(Result, false)],
                keyboard_notice_got_it_closes => Click(Confirm),
                    [Closed(Notice, None)],
            }
            CONFIRM_MODE {
                confirm_mode_opens_with_ok_and_cancel => Click(Confirmation),
                    [
                        Visible(Modal, true),
                        Text(Title, "Are you sure?"),
                        Text(Message, "Continue with this action?"),
                        Text(Cancel, "Cancel"),
                        Text(Confirm, "OK"),
                    ],
                confirm_mode_ignores_backdrop_click => ClickBackdrop,
                    [Visible(Modal, true), Visible(Result, false)],
                confirm_mode_cancel_closes => Click(Cancel),
                    [Closed(Confirmation, None)],
                _ => Click(Confirmation), [Visible(Modal, true)],
                confirm_mode_ok_closes => Click(Confirm),
                    [Closed(Confirmation, None)],
            }
            PREVENT_CLOSE_SYNC {
                prevent_close_sync_opens_with_header_cross => Click(Sync),
                    [
                        Visible(Modal, true),
                        Visible(Cross, true),
                        Text(Title, "Sync in progress"),
                        Text(Message, "Your changes are still syncing. The dialog remains open until syncing finishes."),
                        Text(Cancel, "Wait"),
                        Text(Confirm, "Close"),
                        CheckLayout(CrossInHeader),
                    ],
                prevent_close_wait_keeps_dialog_open => Click(Cancel),
                    [Visible(Modal, true), Text(Result, "Waiting...")],
                prevent_close_close_dismisses_sync => Click(Confirm),
                    [Closed(Sync, Some("Sync cancelled"))],
                reset_clears_sync_feedback => Click(Reset),
                    [Visible(Notification, false), Visible(Result, false)],
                _ => Click(Sync), [Visible(Modal, true)],
                prevent_close_cross_dismisses_sync => Click(Cross),
                    [Closed(Sync, Some("Sync cancelled"))],
                _ => Click(Reset), [Visible(Result, false)],
                _ => Click(Sync), [Visible(Modal, true)],
                prevent_close_escape_dismisses_sync => Key(Escape),
                    [Closed(Sync, Some("Sync cancelled"))],
                _ => Click(Reset), [Visible(Result, false)],
            }
        }
    };
}

#[allow(unused_imports)]
pub(super) use alert_dialog_examples;
