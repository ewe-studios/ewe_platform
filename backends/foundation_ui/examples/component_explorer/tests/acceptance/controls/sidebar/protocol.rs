//! Define Sidebar inputs and visible observations.

#[derive(Clone, Copy, Debug)]
pub(crate) enum Target {
    DetailEntry,
    ComponentSearch,
    GallerySidebarCurrent,
    GallerySidebarNotes,
    PanelBack,
    Billing,
    Cancel,
    Changelog,
    ChildA,
    ChildB,
    ClickOpen,
    Company,
    ContextItem,
    Create,
    Created0,
    Created1,
    Current,
    Design,
    Dismiss,
    Documentation,
    Dynamic,
    ExpandModels,
    Explorer,
    Fixed,
    General,
    Genesis,
    GetStarted,
    Google,
    Header,
    History,
    Home,
    Icon,
    Introduction,
    Limits,
    Meta,
    Mode,
    Models,
    NewProject,
    Notes,
    Notifications,
    Parent,
    Playground,
    PlaygroundSettings,
    ProjectName,
    Quantum,
    Reset,
    Right,
    Root,
    Sales,
    Settings,
    Starred,
    SummaryBrief,
    SummaryCompleted,
    SummaryJoined,
    SummaryMembers,
    SummaryProjects,
    SummaryReview,
    Team,
    Toggle,
    Travel,
    Tutorial,
    Twitter,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Key {
    Space,
    ContextMenu,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Action {
    Read,
    Enter(Target),
    Click(Target),
    Focus(Target),
    Invoke(Target),
    Type(Target, &'static str),
    Press(Key),
}

pub(crate) trait SidebarPanel {
    async fn act(&mut self, action: Action) -> Option<bool>;
    async fn text(&mut self, target: Target) -> Option<String>;
    async fn visible(&mut self, target: Target) -> bool;
    async fn selected(&mut self, target: Target) -> Option<bool>;
    async fn checked(&mut self, target: Target) -> Option<bool>;
    async fn has_focus(&mut self, target: Target) -> bool;
}
