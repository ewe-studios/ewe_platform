//! Send the collection actions through the simulated desktop host.

use foundation_ui_native::desktop::{px, HeadlessDesktop};
use gpui::{point, Modifiers, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};
use std::future::{ready, Future};

use crate::{
    collection_workflow::protocol::{
        CollectionPanel, Control, FileScroll, Input, InputRejected, Report, Row, Search,
    },
    simulated_datatable::wheel,
};

pub(crate) struct SimulatedCollection {
    host: HeadlessDesktop,
}

impl SimulatedCollection {
    pub(crate) async fn setup(server: bool) -> Self {
        Self {
            host: crate::explorer(server).await,
        }
    }

    pub(crate) fn host(&mut self) -> &mut HeadlessDesktop {
        &mut self.host
    }
}

fn control_name(control: Control) -> &'static str {
    match control {
        Control::DataTable => "DataTable",
        Control::SelectNotes => "data-table-select-notes",
        Control::SortTitles => "data-table-sort-title",
        Control::Back => "panel-back",
        Control::VirtualList => "VirtualList",
        Control::RestoreRowFifty => "virtual-list-restore",
        Control::Top => "virtual-list-top",
        Control::Scrollbar => "Scrollbar",
        Control::WideRows => "scrollbar-wide",
        Control::MoveScrollbars => "scrollbar-change-side",
        Control::Empty => "Empty",
        Control::ClearSearch => "empty-clear-search",
        Control::List => "List",
        Control::GoToItemFifty => "list-go-to",
        Control::Tree => "Tree",
        Control::ToggleDocuments => "tree-select-src",
        Control::SelectProjectBrief => "tree-select-tree-rs",
        Control::CloseFileMenu => "tree-close-menu",
    }
}

fn virtual_row_is_fully_shown(host: &HeadlessDesktop, row: &str) -> bool {
    let Some(viewport) = host.named_bounds("virtual-list-rows") else {
        return false;
    };
    host.named_bounds(row)
        .is_some_and(|row| row.top() >= viewport.top() && row.bottom() <= viewport.bottom())
}

pub(crate) fn wheel_wide_rows(host: &mut HeadlessDesktop) {
    let bounds = host
        .named_bounds("scrollbar-rows")
        .expect("Measure the scrollbar viewport");
    host.scroll_event(ScrollEvent {
        position: bounds.center(),
        delta: ScrollDelta::Pixels(point(px(-180.), px(0.))),
        modifiers: Modifiers::default(),
        touch_phase: TouchPhase::Moved,
        source: ScrollSource::Pointer,
    });
    host.redraw();
}

impl CollectionPanel for SimulatedCollection {
    fn act(&mut self, input: Input) -> impl Future<Output = Result<(), InputRejected>> {
        match input {
            Input::Activate(Control::ToggleDocuments) => {
                crate::simulated_tree::click(
                    &mut self.host,
                    control_name(Control::ToggleDocuments),
                );
            }
            Input::Activate(Control::CloseFileMenu) => {
                self.host.press_key("escape");
                self.host.redraw();
            }
            Input::Activate(control) => {
                if !self.host.enter_named(control_name(control)) {
                    return ready(Err(InputRejected));
                }
                self.host.redraw();
            }
            Input::ScrollFiles(distance) => {
                let delta = match distance {
                    FileScroll::TowardEnd => -160.,
                    FileScroll::BeyondEnd => -240.,
                };
                wheel(&mut self.host, "data-table-viewport", delta);
            }
            Input::SubmitSearch(search, query) => {
                let name = match search {
                    Search::Projects => "empty-search",
                    Search::ListItems => "list-search",
                };
                crate::type_into(&mut self.host, name, query);
            }
            Input::FocusProjectBrief => {
                if !self
                    .host
                    .focus_named(control_name(Control::SelectProjectBrief))
                {
                    return ready(Err(InputRejected));
                }
            }
            Input::OpenFileMenuShortcut => self.host.press_key("shift-f10"),
        }
        ready(Ok(()))
    }

    fn row_is_shown(&mut self, row: Row) -> impl Future<Output = bool> {
        ready(match row {
            Row::VirtualFirst => virtual_row_is_fully_shown(&self.host, "virtual-list-row-1"),
            Row::VirtualFiftieth => virtual_row_is_fully_shown(&self.host, "virtual-list-row-50"),
            Row::ListFiftieth => self.host.named_bounds("list-item-50").is_some(),
            Row::ProjectBrief => self
                .host
                .named_bounds(control_name(Control::SelectProjectBrief))
                .is_some(),
        })
    }

    fn notes_selection(&mut self) -> impl Future<Output = Option<bool>> {
        ready(self.host.selected_flag(control_name(Control::SelectNotes)))
    }

    fn report(&mut self, report: Report) -> impl Future<Output = Option<String>> {
        let name = match report {
            Report::FileBatches => "data-table-loading",
            Report::VirtualSelection => "virtual-list-current",
            Report::ProjectSearch => "empty-search-status",
            Report::ListSelection => "list-current",
            Report::FileMenuTitle => "tree-open",
        };
        ready(self.host.named_text(name))
    }

    fn project_query(&mut self) -> impl Future<Output = Option<String>> {
        ready(self.host.named_value("empty-search"))
    }
}
