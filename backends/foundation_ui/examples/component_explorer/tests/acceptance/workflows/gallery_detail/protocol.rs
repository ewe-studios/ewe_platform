#[derive(Clone, Copy, Debug)]
pub(crate) enum Component {
    Button,
    Calendar,
    Input,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Search {
    Catalog,
    DetailRail,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Target {
    CatalogHeading,
    CatalogIntroduction,
    CatalogCard(Component),
    CatalogLink(Component),
    StoriesTab,
    LanguageStoryGroup,
    DetailHeading,
    DetailRow(Component),
    SearchField(Search),
    Back,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum ScrollArea {
    DetailRail,
    Example,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum WindowSize {
    CompactShort,
    CompactTall,
    Wide,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Action {
    Enter(Target),
    Focus(Target),
    SubmitSearch(Search, &'static str),
    ScrollDown(ScrollArea),
    Resize(WindowSize),
}

#[derive(Debug)]
pub(crate) struct InputRejected;

pub(crate) enum AfterTyping {
    Stay,
    Tab,
    Clear,
}

pub(crate) trait GalleryDetailPanel {
    async fn rapid_search(&mut self, query: &str, finish: AfterTyping)
        -> Result<(), InputRejected>;
    async fn has_card(&mut self, name: &str) -> bool;
    async fn act(&mut self, action: Action) -> Result<(), InputRejected>;
    async fn is_shown(&mut self, target: Target) -> bool;
    async fn has_focus(&mut self, target: Target) -> bool;
    async fn rail_selection(&mut self, component: Component) -> Option<bool>;
    async fn detail_heading(&mut self) -> Option<String>;
    async fn query(&mut self, search: Search) -> Option<String>;
}
