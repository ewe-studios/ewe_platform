#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Story {
    FocusedCommand,
    MissingCommand,
    UpdatedList,
    ConcurrentList,
    PhotoOrder,
    PrivateName,
    MissingCounter,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Language {
    English,
    French,
    Japanese,
    Arabic,
}

impl Language {
    pub(super) const fn tag(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::French => "fr",
            Self::Japanese => "ja",
            Self::Arabic => "ar",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    Pointer,
    PreserveKeyboardFocus,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Action {
    TabFromCatalogControl,
    RefreshFiles(Input),
    SelectLanguage(Language, Input),
    OpenFileMenu,
    ReturnToCatalog(Input),
    ShowStories,
    OpenStory(Story),
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Text {
    LanguageNavigation,
    CatalogControl,
    FilesHeading,
    FileCommand,
    MenuCount,
    PhotoCounter,
    SelectedPhoto,
    RefreshList,
    LanguageOptions,
    StoryHeading,
    LanguageOption(Language),
    PrivateFileName,
    NextFile,
    CatalogTitle,
    CommandGroup,
    CatalogGroup,
    StoryTitle(Story),
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Surface {
    Story,
    Catalog,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Focus {
    FileCommand,
    Unnamed,
    Other(String),
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Direction {
    LeftToRight,
    RightToLeft,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Side {
    Left,
    Right,
}

pub(super) struct Layout {
    pub(super) language: Option<String>,
    pub(super) root_direction: Option<Direction>,
    pub(super) child_direction: Option<Direction>,
    pub(super) command_side: Option<Side>,
}

pub(super) trait LanguageDriver {
    fn act(&self, action: Action);
    async fn text(&self, target: Text, wait_for: &str) -> String;
    fn command_accessible_name(&self) -> Option<String>;
    fn command_exists(&self) -> bool;
    fn focused_control(&self) -> Focus;
    fn layout(&self, surface: Surface) -> Layout;
    fn capture_story(&self, story: Story);
}
