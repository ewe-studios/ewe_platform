//! Define the `AlertDialog` acceptance protocol shared across platforms.

use std::future::Future;

#[allow(dead_code)]
#[derive(Clone, Copy, Debug)]
pub(crate) struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[allow(dead_code)]
impl Rect {
    pub fn middle(self) -> f32 {
        self.x + self.width / 2.
    }
    pub fn bottom(self) -> f32 {
        self.y + self.height
    }
}

#[allow(dead_code)]
pub(crate) trait Gallery {
    fn resize(&mut self, width: f32, height: f32);
    fn scroll(&mut self, x: f32, y: f32, delta: f32);
    fn fill(&mut self, area: Rect, rgba: u32) -> bool;
    fn background_at(&mut self, x: f32, y: f32, rgba: u32) -> bool;
    fn top_border(&mut self, area: Rect, rgb: u32, width: f32) -> bool;
    fn bounds(&self, id: &str) -> Option<Rect>;
    fn text(&mut self, id: &str) -> Option<String>;
    fn color(&mut self, id: &str) -> String;
    fn icon(&self, id: &str) -> String;
    fn click(&mut self, id: &str);
    fn key(&mut self, key: &str);
    fn focus_control(&mut self, id: &str);
    fn focus(&mut self) -> String;
}

/// Identify every mounted node in the `AlertDialog` gallery.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Target {
    PanelTitle,
    PanelDescription,
    Draft,
    DraftHeading,
    DraftDescription,
    DraftFrame,
    File,
    FileHeading,
    FileDescription,
    FileFrame,
    Permission,
    PermissionHeading,
    PermissionDescription,
    PermissionFrame,
    Account,
    AccountHeading,
    AccountDescription,
    AccountFrame,
    Untitled,
    UntitledHeading,
    UntitledDescription,
    UntitledFrame,
    Session,
    SessionHeading,
    SessionDescription,
    SessionFrame,
    Update,
    UpdateHeading,
    UpdateDescription,
    UpdateFrame,
    Notice,
    NoticeHeading,
    NoticeDescription,
    NoticeFrame,
    Confirmation,
    ConfirmationHeading,
    ConfirmationDescription,
    ConfirmationFrame,
    Sync,
    SyncHeading,
    SyncDescription,
    SyncFrame,
    Reset,
    Modal,
    Body,
    Title,
    Message,
    Footer,
    Cancel,
    Confirm,
    Icon,
    Cross,
    CrossIcon,
    Notification,
    Result,
}

#[allow(dead_code)]
impl Target {
    /// Return the element identifier for this target.
    #[must_use]
    pub(crate) const fn id(self) -> &'static str {
        match self {
            Self::PanelTitle => "panel-title",
            Self::PanelDescription => "panel-description",
            Self::Draft => "alert-dialog-draft",
            Self::DraftHeading => "alert-dialog-draft-title",
            Self::DraftDescription => "alert-dialog-draft-description",
            Self::DraftFrame => "alert-dialog-draft-frame",
            Self::File => "alert-dialog-file",
            Self::FileHeading => "alert-dialog-file-title",
            Self::FileDescription => "alert-dialog-file-description",
            Self::FileFrame => "alert-dialog-file-frame",
            Self::Permission => "alert-dialog-permission",
            Self::PermissionHeading => "alert-dialog-permission-title",
            Self::PermissionDescription => "alert-dialog-permission-description",
            Self::PermissionFrame => "alert-dialog-permission-frame",
            Self::Account => "alert-dialog-account",
            Self::AccountHeading => "alert-dialog-account-title",
            Self::AccountDescription => "alert-dialog-account-description",
            Self::AccountFrame => "alert-dialog-account-frame",
            Self::Untitled => "alert-dialog-untitled",
            Self::UntitledHeading => "alert-dialog-untitled-title",
            Self::UntitledDescription => "alert-dialog-untitled-description",
            Self::UntitledFrame => "alert-dialog-untitled-frame",
            Self::Session => "alert-dialog-session",
            Self::SessionHeading => "alert-dialog-session-title",
            Self::SessionDescription => "alert-dialog-session-description",
            Self::SessionFrame => "alert-dialog-session-frame",
            Self::Update => "alert-dialog-update",
            Self::UpdateHeading => "alert-dialog-update-title",
            Self::UpdateDescription => "alert-dialog-update-description",
            Self::UpdateFrame => "alert-dialog-update-frame",
            Self::Notice => "alert-dialog-notice",
            Self::NoticeHeading => "alert-dialog-notice-title",
            Self::NoticeDescription => "alert-dialog-notice-description",
            Self::NoticeFrame => "alert-dialog-notice-frame",
            Self::Confirmation => "alert-dialog-confirmation",
            Self::ConfirmationHeading => "alert-dialog-confirmation-title",
            Self::ConfirmationDescription => "alert-dialog-confirmation-description",
            Self::ConfirmationFrame => "alert-dialog-confirmation-frame",
            Self::Sync => "alert-dialog-sync",
            Self::SyncHeading => "alert-dialog-sync-title",
            Self::SyncDescription => "alert-dialog-sync-description",
            Self::SyncFrame => "alert-dialog-sync-frame",
            Self::Reset => "alert-dialog-reset",
            Self::Modal => "alert-dialog-modal",
            Self::Body => "alert-dialog-body",
            Self::Title => "alert-dialog-title",
            Self::Message => "alert-dialog-message",
            Self::Footer => "alert-dialog-footer",
            Self::Cancel => "alert-dialog-cancel",
            Self::Confirm => "alert-dialog-confirm",
            Self::Icon => "alert-dialog-icon",
            Self::Cross => "alert-dialog-cross",
            Self::CrossIcon => "alert-dialog-cross-icon",
            Self::Notification => "alert-dialog-notification",
            Self::Result => "alert-dialog-result",
        }
    }
}

/// Represent a keyboard input sent to the active host.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug)]
pub(crate) enum Key {
    Escape,
    Tab,
    ShiftTab,
}

/// Represent a user action against the `AlertDialog` panel.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug)]
pub(crate) enum Action {
    Click(Target),
    ClickBackdrop,
    Key(Key),
}

/// Verify structural layout properties that hold across platforms.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug)]
pub(crate) enum Layout {
    VerticalActions,
    HorizontalActions,
    FullWidthConfirm,
    HeaderIconLeading,
    HeaderIconTopCentered,
    CrossInHeader,
}

/// Drive the `AlertDialog` gallery on a live host.
#[allow(dead_code)]
pub(crate) trait AlertDialogPanel {
    fn act(&mut self, action: Action) -> impl Future<Output = ()>;
    fn closed(&mut self) -> impl Future<Output = bool>;
    fn visible(&mut self, target: Target) -> impl Future<Output = bool>;
    fn opener_restored(&mut self, opener: Target) -> impl Future<Output = bool>;
    fn text(&mut self, target: Target) -> impl Future<Output = Option<String>>;
    fn layout(&mut self, expected: Layout) -> impl Future<Output = bool>;
}
