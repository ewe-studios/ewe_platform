//! Define Toggle actions and observations without host details.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Choice {
    GalleryPreview,
    GalleryFavorite,
    Preview,
    Favorite,
    Day,
    Week,
    Month,
    Compact,
    Comfortable,
    Spacious,
    Bold,
    Italic,
    Code,
    GhostBell,
    GhostInbox,
    GhostCheck,
    OutlineBell,
    OutlineInbox,
    OutlineCheck,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Size {
    ExtraSmall,
    Small,
    Medium,
    Large,
}

#[derive(Clone, Copy)]
pub(super) enum Summary {
    Period,
    Formatting,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Route {
    Components,
    Detail,
    Back,
}

pub(super) struct PressedButton {
    pub label: String,
    pub pressed: bool,
}

pub(super) trait TogglePanel {
    async fn enter(&mut self, route: Route) -> bool;
    async fn filter_components(&mut self, query: &str);
    async fn use_narrow_window(&mut self);
    async fn click_choice(&mut self, choice: Choice);
    async fn focus_choice(&mut self, choice: Choice) -> bool;
    async fn press_space(&mut self);
    async fn click_size(&mut self, size: Size);
    async fn reset(&mut self) -> bool;
    async fn checked(&mut self, choice: Choice) -> Option<bool>;
    async fn selected(&mut self, size: Size) -> Option<bool>;
    async fn summary(&mut self, summary: Summary) -> Option<String>;
    async fn pressed_buttons(&mut self) -> Vec<PressedButton>;
}
