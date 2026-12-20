use super::protocol::{
    CollectionPanel,
    Control::*,
    FileScroll::*,
    Input::{self, Activate, ScrollFiles},
    Report, Row,
};

#[derive(Debug)]
pub(super) enum Observation {
    RowShown(Row, bool),
    NotesSelected,
    Text(Report, &'static str),
    ProjectQuery(&'static str),
}

pub(crate) struct Collection<'a, D>(&'a mut D);

impl<'a, D: CollectionPanel> Collection<'a, D> {
    pub(crate) fn new(panel: &'a mut D) -> Self {
        Self(panel)
    }

    pub(super) async fn given(&mut self, setup: &[Input]) {
        for &input in setup {
            self.apply(input).await;
        }
    }

    pub(super) async fn given_notes_are_selected(&mut self) {
        self.given(&[Activate(DataTable), Activate(SelectNotes)])
            .await;
    }

    pub(super) async fn given_files_are_sorted(&mut self) {
        self.given_notes_are_selected().await;
        self.given(&[Activate(SortTitles)]).await;
    }

    pub(super) async fn given_the_second_file_batch_is_loaded(&mut self) {
        self.given_files_are_sorted().await;
        self.given(&[ScrollFiles(TowardEnd); 4]).await;
    }

    pub(super) async fn given_virtual_list_after_the_file_viewport(&mut self) {
        self.given_the_second_file_batch_is_loaded().await;
        self.given(&[
            ScrollFiles(BeyondEnd),
            Activate(Back),
            Activate(VirtualList),
        ])
        .await;
    }

    pub(super) async fn given_the_top_after_a_virtual_row_restore(&mut self) {
        self.given_virtual_list_after_the_file_viewport().await;
        self.given(&[Activate(RestoreRowFifty), Activate(Top)])
            .await;
    }

    pub(crate) async fn given_wide_scrollbar_after_the_virtual_row_return(&mut self) {
        self.given_the_top_after_a_virtual_row_restore().await;
        self.given(&[
            Activate(RestoreRowFifty),
            Activate(Back),
            Activate(Scrollbar),
            Activate(WideRows),
        ])
        .await;
    }

    pub(super) async fn when(&mut self, input: Input) {
        self.apply(input).await;
    }

    pub(super) async fn then(&mut self, expectations: &[Observation]) {
        for expected in expectations {
            use Observation::*;
            match *expected {
                RowShown(row, visible) => {
                    assert_eq!(self.0.row_is_shown(row).await, visible, "{expected:?}");
                }
                NotesSelected => {
                    assert_eq!(self.0.notes_selection().await, Some(true), "{expected:?}");
                }
                Text(report, text) => {
                    assert_eq!(
                        self.0.report(report).await.as_deref(),
                        Some(text),
                        "{expected:?}"
                    );
                }
                ProjectQuery(query) => {
                    assert_eq!(
                        self.0.project_query().await.as_deref(),
                        Some(query),
                        "{expected:?}"
                    );
                }
            }
        }
    }

    async fn apply(&mut self, input: Input) {
        self.0
            .act(input)
            .await
            .unwrap_or_else(|error| panic!("Apply {input:?}: {error:?}"));
    }
}
