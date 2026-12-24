//! Render the Kit symbols at the size of the current button.
use foundation_ui::components::Button;
use foundation_ui_runtime::view::template_types::Html;

#[derive(Clone, Copy)]
pub(super) enum Glyph {
    Check,
    Close,
    Maximize,
    Caret,
    Search,
    Info,
    Back,
    Heart,
    Bell,
    Eye,
    Loader,
    LoaderCircle,
}

impl Glyph {
    pub(super) fn render(self, id: impl Into<String>, size: u16, classes: &str) -> Html {
        let name = match self {
            Self::Check => "check",
            Self::Close => "close",
            Self::Maximize => "maximize",
            Self::Caret => "chevron-down",
            Self::Search => "button-search",
            Self::Info => "info",
            Self::Back => "arrow-left",
            Self::Heart => "heart",
            Self::Bell => "bell",
            Self::Eye => "eye",
            Self::Loader => "loader",
            Self::LoaderCircle => "loader-circle",
        };
        let motion = if matches!(self, Self::Loader | Self::LoaderCircle) {
            " spinner-ring spinner-eased"
        } else {
            ""
        };
        Button::icon_asset(
            id.into(),
            format!("/explorer-media/{name}.svg"),
            size,
            format!("icon-tint decorative-icon {classes}{motion}"),
        )
    }
}
