//! Deliver named inputs and read Sidebar state on the simulated desktop.

use foundation_ui_native::desktop::HeadlessDesktop;
use std::future::{ready, Future};

use super::super::super::{
    protocol::{Action, Key, SidebarPanel, Target},
    spec::Start,
};
use crate::simulated_sidebar::{click, enter, open_catalog, open_detail, resize};

pub(crate) struct DesktopSidebar {
    host: HeadlessDesktop,
}

impl DesktopSidebar {
    pub(crate) async fn setup(server: bool, start: Start) -> Self {
        let host = match start {
            Start::Catalog => {
                let mut host = open_catalog(server).await;
                host.redraw();
                host
            }
            Start::Detail => open_detail(server).await,
            Start::Sized(width, height) => {
                let mut host = open_detail(server).await;
                resize(&mut host, width, height);
                host
            }
        };
        Self { host }
    }

    pub(crate) fn host(&self) -> &HeadlessDesktop {
        &self.host
    }
}

impl SidebarPanel for DesktopSidebar {
    fn act(&mut self, action: Action) -> impl Future<Output = Option<bool>> {
        match action {
            Action::Read => {}
            Action::Enter(target) => {
                return ready(Some(enter(&mut self.host, target_name(target))))
            }
            Action::Click(target) => click(&mut self.host, target_name(target)),
            Action::Focus(target) => {
                return ready(Some(self.host.focus_named(target_name(target))))
            }
            Action::Invoke(target) => {
                return ready(Some(self.host.invoke_named(target_name(target))))
            }
            Action::Type(target, text) => {
                crate::type_into(&mut self.host, target_name(target), text);
            }
            Action::Press(key) => {
                let key = match key {
                    Key::Space => "space",
                    Key::ContextMenu => "shift-f10",
                };
                self.host.press_key(key);
                self.host.redraw();
            }
        }
        ready(None)
    }

    fn text(&mut self, target: Target) -> impl Future<Output = Option<String>> {
        ready(self.host.named_text(target_name(target)))
    }

    fn visible(&mut self, target: Target) -> impl Future<Output = bool> {
        ready(self.host.named_bounds(target_name(target)).is_some())
    }

    fn selected(&mut self, target: Target) -> impl Future<Output = Option<bool>> {
        ready(self.host.selected_flag(target_name(target)))
    }

    fn checked(&mut self, target: Target) -> impl Future<Output = Option<bool>> {
        ready(self.host.checked_flag(target_name(target)))
    }

    fn has_focus(&mut self, target: Target) -> impl Future<Output = bool> {
        ready(self.host.focused_name().as_deref() == Some(target_name(target)))
    }
}

fn target_name(target: Target) -> &'static str {
    match target {
        Target::DetailEntry => "Sidebar",
        Target::ComponentSearch => "component-search",
        Target::GallerySidebarCurrent => "gallery-sidebar-current",
        Target::GallerySidebarNotes => "gallery-sidebar-notes",
        Target::PanelBack => "panel-back",
        Target::Billing => "sidebar-billing",
        Target::Cancel => "sidebar-cancel",
        Target::Changelog => "sidebar-changelog",
        Target::ChildA => "sidebar-child-a",
        Target::ChildB => "sidebar-child-b",
        Target::ClickOpen => "sidebar-click-open",
        Target::Company => "sidebar-company",
        Target::ContextItem => "sidebar-context-item",
        Target::Create => "sidebar-create",
        Target::Created0 => "sidebar-created-0",
        Target::Created1 => "sidebar-created-1",
        Target::Current => "sidebar-current",
        Target::Design => "sidebar-design",
        Target::Dismiss => "sidebar-dismiss",
        Target::Documentation => "sidebar-documentation",
        Target::Dynamic => "sidebar-dynamic",
        Target::ExpandModels => "sidebar-expand-models",
        Target::Explorer => "sidebar-explorer",
        Target::Fixed => "sidebar-fixed",
        Target::General => "sidebar-general",
        Target::Genesis => "sidebar-genesis",
        Target::GetStarted => "sidebar-get-started",
        Target::Google => "sidebar-google",
        Target::Header => "sidebar-header",
        Target::History => "sidebar-history",
        Target::Home => "sidebar-home",
        Target::Icon => "sidebar-icon",
        Target::Introduction => "sidebar-introduction",
        Target::Limits => "sidebar-limits",
        Target::Meta => "sidebar-meta",
        Target::Mode => "sidebar-mode",
        Target::Models => "sidebar-models",
        Target::NewProject => "sidebar-new-project",
        Target::Notes => "sidebar-notes",
        Target::Notifications => "sidebar-notifications",
        Target::Parent => "sidebar-parent",
        Target::Playground => "sidebar-playground",
        Target::PlaygroundSettings => "sidebar-playground-settings",
        Target::ProjectName => "sidebar-project-name",
        Target::Quantum => "sidebar-quantum",
        Target::Reset => "sidebar-reset",
        Target::Right => "sidebar-right",
        Target::Root => "sidebar-root",
        Target::Sales => "sidebar-sales",
        Target::Settings => "sidebar-settings",
        Target::Starred => "sidebar-starred",
        Target::SummaryBrief => "sidebar-summary-brief",
        Target::SummaryCompleted => "sidebar-summary-completed",
        Target::SummaryJoined => "sidebar-summary-joined",
        Target::SummaryMembers => "sidebar-summary-members",
        Target::SummaryProjects => "sidebar-summary-projects",
        Target::SummaryReview => "sidebar-summary-review",
        Target::Team => "sidebar-team",
        Target::Toggle => "sidebar-toggle",
        Target::Travel => "sidebar-travel",
        Target::Tutorial => "sidebar-tutorial",
        Target::Twitter => "sidebar-twitter",
    }
}
