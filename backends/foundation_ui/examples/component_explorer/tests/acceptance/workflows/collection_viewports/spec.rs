use super::{
    dsl::{Collection, Observation::*},
    protocol::{
        CollectionPanel,
        Control::*,
        FileScroll::*,
        Input::{self, *},
        Report::*,
        Row::*,
        Search::*,
    },
};

const EMPTY_RESULTS: &[Input] = &[Activate(Empty), SubmitSearch(Projects, "missing")];
const SELECTED_BRIEF: &[Input] = &[
    Activate(Back),
    Activate(Tree),
    Activate(ToggleDocuments),
    Activate(SelectProjectBrief),
    FocusProjectBrief,
];

pub(super) struct CollectionSpec<'a, D> {
    collection: Collection<'a, D>,
}

impl<'a, D: CollectionPanel> CollectionSpec<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self {
            collection: Collection::new(panel),
        }
    }

    pub(super) async fn sorting_file_titles_keeps_notes_selected_and_one_batch_loaded(&mut self) {
        self.collection.given_notes_are_selected().await;
        self.collection.when(Activate(SortTitles)).await;
        self.collection
            .then(&[NotesSelected, Text(FileBatches, "One batch loaded")])
            .await;
    }

    pub(super) async fn four_file_wheel_increments_show_two_batches(&mut self) {
        self.collection.given_files_are_sorted().await;
        self.collection.given(&[ScrollFiles(TowardEnd); 3]).await;
        self.collection.when(ScrollFiles(TowardEnd)).await;
        self.collection
            .then(&[Text(FileBatches, "Two batches loaded")])
            .await;
    }

    pub(super) async fn wheeling_further_keeps_two_file_batches(&mut self) {
        self.collection
            .given_the_second_file_batch_is_loaded()
            .await;
        self.collection.when(ScrollFiles(BeyondEnd)).await;
        self.collection
            .then(&[Text(FileBatches, "Two batches loaded")])
            .await;
    }

    pub(super) async fn returning_to_row_fifty_reveals_it(&mut self) {
        self.collection
            .given_virtual_list_after_the_file_viewport()
            .await;
        self.collection.when(Activate(RestoreRowFifty)).await;
        self.collection
            .then(&[RowShown(VirtualFiftieth, true)])
            .await;
    }

    pub(super) async fn top_reveals_the_first_row_and_keeps_row_fifty_selected(&mut self) {
        self.collection
            .given_virtual_list_after_the_file_viewport()
            .await;
        self.collection.given(&[Activate(RestoreRowFifty)]).await;
        self.collection.when(Activate(Top)).await;
        self.collection
            .then(&[
                RowShown(VirtualFirst, true),
                Text(VirtualSelection, "Selected: Row 50"),
            ])
            .await;
    }

    pub(super) async fn returning_from_the_top_reveals_row_fifty_again(&mut self) {
        self.collection
            .given_the_top_after_a_virtual_row_restore()
            .await;
        self.collection.when(Activate(RestoreRowFifty)).await;
        self.collection
            .then(&[RowShown(VirtualFiftieth, true)])
            .await;
    }

    pub(super) async fn an_unmatched_project_search_reports_no_projects(&mut self) {
        self.collection.given(&[Activate(Empty)]).await;
        self.collection
            .when(SubmitSearch(Projects, "missing"))
            .await;
        self.collection
            .then(&[Text(ProjectSearch, "No projects found")])
            .await;
    }

    pub(super) async fn clear_search_empties_the_project_query(&mut self) {
        self.collection.given(EMPTY_RESULTS).await;
        self.collection.when(Activate(ClearSearch)).await;
        self.collection.then(&[ProjectQuery("")]).await;
    }

    pub(super) async fn go_to_item_fifty_shows_the_list_item(&mut self) {
        self.given_list_after_clearing_the_project_query().await;
        self.collection.when(Activate(GoToItemFifty)).await;
        self.collection.then(&[RowShown(ListFiftieth, true)]).await;
    }

    pub(super) async fn an_unmatched_list_search_clears_selection_and_hides_item_fifty(&mut self) {
        self.given_list_after_clearing_the_project_query().await;
        self.collection.given(&[Activate(GoToItemFifty)]).await;
        self.collection
            .when(SubmitSearch(ListItems, "missing"))
            .await;
        self.collection
            .then(&[
                Text(ListSelection, "No selected row"),
                RowShown(ListFiftieth, false),
            ])
            .await;
    }

    pub(super) async fn the_shortcut_opens_the_selected_project_brief_menu(&mut self) {
        self.given_the_project_brief_is_selected_and_focused().await;
        self.collection.when(OpenFileMenuShortcut).await;
        self.collection
            .then(&[Text(FileMenuTitle, "Actions for Project brief.pdf")])
            .await;
    }

    pub(super) async fn collapsing_documents_after_closing_the_menu_hides_the_project_brief(
        &mut self,
    ) {
        self.given_the_project_brief_is_selected_and_focused().await;
        self.collection
            .given(&[OpenFileMenuShortcut, Activate(CloseFileMenu)])
            .await;
        self.collection.when(Activate(ToggleDocuments)).await;
        self.collection.then(&[RowShown(ProjectBrief, false)]).await;
    }

    async fn given_list_after_clearing_the_project_query(&mut self) {
        self.collection.given(EMPTY_RESULTS).await;
        self.collection
            .given(&[Activate(ClearSearch), Activate(Back), Activate(List)])
            .await;
    }

    async fn given_the_project_brief_is_selected_and_focused(&mut self) {
        self.given_list_after_clearing_the_project_query().await;
        self.collection
            .given(&[Activate(GoToItemFifty), SubmitSearch(ListItems, "missing")])
            .await;
        self.collection.given(SELECTED_BRIEF).await;
    }
}
