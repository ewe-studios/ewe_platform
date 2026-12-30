//! Define shared `Notification` live acceptance actions, checks, and panel driver trait.

use std::future::Future;

/// Identify one gallery section card in the `Notification` Explorer panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SectionCard {
    Default,
    Types,
    TitleAndDescription,
    Unique,
    Keyed,
    Action,
    Lifecycle,
    PlacementPerNotification,
    SystemNotification,
    CustomContent,
    ManualClose,
}

impl SectionCard {
    pub(super) const ALL: [Self; 11] = [
        Self::Default,
        Self::Types,
        Self::TitleAndDescription,
        Self::Unique,
        Self::Keyed,
        Self::Action,
        Self::Lifecycle,
        Self::PlacementPerNotification,
        Self::SystemNotification,
        Self::CustomContent,
        Self::ManualClose,
    ];

    /// Return the section index (1..=11).
    pub(super) const fn index(self) -> usize {
        match self {
            Self::Default => 1,
            Self::Types => 2,
            Self::TitleAndDescription => 3,
            Self::Unique => 4,
            Self::Keyed => 5,
            Self::Action => 6,
            Self::Lifecycle => 7,
            Self::PlacementPerNotification => 8,
            Self::SystemNotification => 9,
            Self::CustomContent => 10,
            Self::ManualClose => 11,
        }
    }

    /// Return the heading element identifier and expected text.
    pub(super) const fn heading(self) -> (&'static str, &'static str) {
        match self {
            Self::Default => ("notif-heading-1", "Default"),
            Self::Types => ("notif-heading-2", "Types"),
            Self::TitleAndDescription => ("notif-heading-3", "Title and description"),
            Self::Unique => ("notif-heading-4", "Unique"),
            Self::Keyed => ("notif-heading-5", "Keyed"),
            Self::Action => ("notif-heading-6", "Action"),
            Self::Lifecycle => ("notif-heading-7", "Lifecycle"),
            Self::PlacementPerNotification => ("notif-heading-8", "Placement per notification"),
            Self::SystemNotification => ("notif-heading-9", "System notification"),
            Self::CustomContent => ("notif-heading-10", "Custom content"),
            Self::ManualClose => ("notif-heading-11", "Manual close"),
        }
    }

    /// Return the caption element identifier and expected text.
    pub(super) const fn caption(self) -> (&'static str, &'static str) {
        match self {
            Self::Default => ("notif-caption-1", "Show a short message."),
            Self::Types => (
                "notif-caption-2",
                "Use semantic treatments for common outcomes.",
            ),
            Self::TitleAndDescription => (
                "notif-caption-3",
                "Pair a concise title with supporting detail.",
            ),
            Self::Unique => ("notif-caption-4", "Replace duplicate notifications by type."),
            Self::Keyed => (
                "notif-caption-5",
                "Keep separate unique notifications with keys.",
            ),
            Self::Action => (
                "notif-caption-6",
                "Add an inline action to the notification.",
            ),
            Self::Lifecycle => (
                "notif-caption-7",
                "Handle body clicks and close events independently.",
            ),
            Self::PlacementPerNotification => (
                "notif-caption-8",
                "Override the global placement for a single notification.",
            ),
            Self::SystemNotification => (
                "notif-caption-9",
                "Deliver to the OS notification center; click the system notification to refocus the app. macOS shows them only when running from a bundled .app; Windows requires cx.set_app_identity().",
            ),
            Self::CustomContent => (
                "notif-caption-10",
                "Render application-owned notification content.",
            ),
            Self::ManualClose => (
                "notif-caption-11",
                "Keep a notification visible until it is dismissed.",
            ),
        }
    }

    /// Return the frame element identifier for this section card.
    pub(super) const fn frame_id(self) -> &'static str {
        match self {
            Self::Default => "notif-frame-1",
            Self::Types => "notif-frame-2",
            Self::TitleAndDescription => "notif-frame-3",
            Self::Unique => "notif-frame-4",
            Self::Keyed => "notif-frame-5",
            Self::Action => "notif-frame-6",
            Self::Lifecycle => "notif-frame-7",
            Self::PlacementPerNotification => "notif-frame-8",
            Self::SystemNotification => "notif-frame-9",
            Self::CustomContent => "notif-frame-10",
            Self::ManualClose => "notif-frame-11",
        }
    }
}

/// Identify one placement choice in the `Notification` toolbar menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub(super) enum PlacementOption {
    TopLeft,
    TopCenter,
    TopRight,
    LeftCenter,
    RightCenter,
    BottomLeft,
    BottomCenter,
    BottomRight,
}

impl PlacementOption {
    /// Return the menu command identifier for this placement.
    pub(super) const fn menu_id(self) -> &'static str {
        match self {
            Self::TopLeft => "notif-menu-place-top-left",
            Self::TopCenter => "notif-menu-place-top-center",
            Self::TopRight => "notif-menu-place-top-right",
            Self::LeftCenter => "notif-menu-place-left-center",
            Self::RightCenter => "notif-menu-place-right-center",
            Self::BottomLeft => "notif-menu-place-bottom-left",
            Self::BottomCenter => "notif-menu-place-bottom-center",
            Self::BottomRight => "notif-menu-place-bottom-right",
        }
    }

    /// Return the toolbar button text when this placement is active.
    pub(super) const fn toolbar_label(self) -> &'static str {
        match self {
            Self::TopLeft => "Placement: TopLeft",
            Self::TopCenter => "Placement: TopCenter",
            Self::TopRight => "Placement: TopRight",
            Self::LeftCenter => "Placement: LeftCenter",
            Self::RightCenter => "Placement: RightCenter",
            Self::BottomLeft => "Placement: BottomLeft",
            Self::BottomCenter => "Placement: BottomCenter",
            Self::BottomRight => "Placement: BottomRight",
        }
    }
}

/// Identify one visible item cap in the `Notification` toolbar Max items menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub(super) enum MaxItemsOption {
    One,
    Two,
    Three,
    Five,
    Ten,
}

impl MaxItemsOption {
    /// Return the menu command identifier for this limit.
    pub(super) const fn menu_id(self) -> &'static str {
        match self {
            Self::One => "notif-menu-max-1",
            Self::Two => "notif-menu-max-2",
            Self::Three => "notif-menu-max-3",
            Self::Five => "notif-menu-max-5",
            Self::Ten => "notif-menu-max-10",
        }
    }

    /// Return the toolbar button text when this limit is active.
    pub(super) const fn toolbar_label(self) -> &'static str {
        match self {
            Self::One => "Max items: 1",
            Self::Two => "Max items: 2",
            Self::Three => "Max items: 3",
            Self::Five => "Max items: 5",
            Self::Ten => "Max items: 10",
        }
    }
}

/// Describe one user action on the live `Notification` panel.
#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    Observe,
    OpenPlacement,
    ChoosePlacement(PlacementOption),
    OpenMaxItems,
    ChooseMaxItems(MaxItemsOption),
    Tap(&'static str),
    DismissCard(&'static str, &'static str),
    ToggleTheme,
}

/// Describe one expected observable state of the live `Notification` panel.
#[derive(Clone, Copy, Debug)]
pub(super) enum Check {
    Title(&'static str),
    Description(&'static str),
    PlacementLabel(&'static str),
    MaxItemsLabel(&'static str),
    ElementVisible(&'static str),
    ElementPresent(&'static str, bool),
    ElementHiddenFromDisplay(&'static str),
    PlacementMenu(&'static [(&'static str, bool)]),
    MaxItemsMenu(&'static [(&'static str, bool)]),
    MenusClosed,
    TextEquals(&'static str, &'static str),
    IsDark(bool),
}

/// Drive a mounted `Notification` Explorer panel on one live host.
pub(super) trait LiveNotificationPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = ()>;
    fn verify(&mut self, check: Check) -> impl Future<Output = ()>;
}
