use super::{
    dsl::{GalleryDetail, Observation::*, BUTTON_QUERY, CALENDAR_QUERY},
    protocol::{
        Action::*, Component::*, GalleryDetailPanel, ScrollArea, Search::*, Target::*,
        WindowSize::*,
    },
};

pub(super) struct GalleryDetailSpec<'a, D> {
    gallery: GalleryDetail<'a, D>,
}

impl<'a, D: GalleryDetailPanel> GalleryDetailSpec<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self {
            gallery: GalleryDetail::new(panel),
        }
    }

    pub(super) async fn rapid_search_shows_chart_and_hides_partial_matches(&mut self) {
        self.gallery.given_catalog_masthead_is_shown().await;
        self.gallery.when_i_type_chart_without_waiting().await;
        self.gallery
            .then_i_see_chart_without_the_partial_matches()
            .await;
    }

    pub(super) async fn rapid_search_finishes_after_tab(&mut self) {
        self.gallery.given_catalog_masthead_is_shown().await;
        self.gallery.when_i_type_chart_and_tab_away().await;
        self.gallery
            .then_i_see_chart_without_the_partial_matches()
            .await;
        self.gallery.then_search_does_not_take_focus_back().await;
    }
    pub(super) async fn rapid_search_clears_the_filter(&mut self) {
        self.gallery.given_catalog_masthead_is_shown().await;
        self.gallery.when_i_type_chart_and_clear_the_search().await;
        self.gallery.then_the_catalog_returns().await;
    }
    pub(super) async fn searching_the_catalog_for_calendar_hides_button(&mut self) {
        self.gallery.given_catalog_masthead_is_shown().await;
        self.gallery
            .when(SubmitSearch(Catalog, CALENDAR_QUERY))
            .await;
        self.gallery
            .then(&[Shown(CatalogCard(Button), false)])
            .await;
    }

    pub(super) async fn opening_filtered_calendar_shows_detail_and_focuses_back(&mut self) {
        self.gallery
            .given(&[SubmitSearch(Catalog, CALENDAR_QUERY)])
            .await;
        self.gallery.when(Enter(CatalogLink(Calendar))).await;
        self.gallery
            .then(&[
                Focused(Back),
                Shown(CatalogHeading, false),
                Shown(CatalogIntroduction, false),
                Shown(StoriesTab, true),
                Shown(SearchField(DetailRail), true),
                RailSelection(Calendar),
            ])
            .await;
    }

    pub(super) async fn searching_the_detail_rail_for_button_hides_calendar(&mut self) {
        self.gallery.given_calendar_rail_is_scrolled().await;
        self.gallery
            .when(SubmitSearch(DetailRail, BUTTON_QUERY))
            .await;
        self.gallery
            .then(&[Shown(DetailRow(Calendar), false)])
            .await;
    }

    pub(super) async fn choosing_button_keeps_the_rail_query_and_focuses_the_selection(&mut self) {
        self.gallery
            .given_calendar_rail_is_filtered_to_button()
            .await;
        self.gallery.when(Enter(DetailRow(Button))).await;
        self.gallery
            .then(&[
                Heading("Button"),
                RailSelection(Button),
                Query(DetailRail, BUTTON_QUERY),
                Focused(DetailRow(Button)),
            ])
            .await;
    }

    pub(super) async fn back_from_button_restores_the_filtered_catalog_and_calendar_focus(
        &mut self,
    ) {
        self.gallery
            .given_calendar_rail_is_filtered_to_button()
            .await;
        self.gallery.given(&[Enter(DetailRow(Button))]).await;
        self.gallery.when(Enter(Back)).await;
        self.gallery
            .then(&[
                Shown(CatalogHeading, true),
                Shown(CatalogIntroduction, true),
                Query(Catalog, CALENDAR_QUERY),
                Shown(CatalogCard(Button), false),
                Shown(CatalogCard(Calendar), true),
                Focused(CatalogLink(Calendar)),
            ])
            .await;
    }

    pub(super) async fn back_accepts_enter_after_scrolling_the_compact_example(&mut self) {
        self.gallery.given_compact_calendar_is_open().await;
        self.gallery.given(&[ScrollDown(ScrollArea::Example)]).await;
        let result = self.gallery.when_attempting(Enter(Back)).await;
        GalleryDetail::<D>::then_input_is_accepted(result);
    }

    pub(super) async fn narrowing_input_hides_the_rail_search(&mut self) {
        self.gallery.given_input_rail_search_has_focus().await;
        self.gallery.when(Resize(CompactTall)).await;
        self.gallery
            .then(&[Shown(SearchField(DetailRail), false)])
            .await;
    }

    pub(super) async fn the_narrow_input_rail_search_rejects_focus(&mut self) {
        self.gallery.given_input_detail_is_narrow().await;
        let result = self
            .gallery
            .when_attempting(Focus(SearchField(DetailRail)))
            .await;
        GalleryDetail::<D>::then_input_is_rejected(&result);
    }

    pub(super) async fn the_narrow_input_row_rejects_focus_and_leaves_back_focused(&mut self) {
        self.gallery.given_narrow_input_search_rejects_focus().await;
        let result = self.gallery.when_attempting(Focus(DetailRow(Input))).await;
        GalleryDetail::<D>::then_input_is_rejected(&result);
        self.gallery
            .then(&[Focused(Back), Shown(DetailHeading, true)])
            .await;
    }

    pub(super) async fn widening_restores_the_rail_and_keeps_input_selected(&mut self) {
        self.gallery
            .given_narrow_input_row_also_rejects_focus()
            .await;
        self.gallery.when(Resize(Wide)).await;
        self.gallery
            .then(&[
                Shown(SearchField(DetailRail), true),
                RailSelection(Input),
                Heading("Input"),
            ])
            .await;
    }

    pub(super) async fn back_from_widened_input_returns_focus_to_its_catalog_link(&mut self) {
        self.gallery
            .given_narrow_input_row_also_rejects_focus()
            .await;
        self.gallery.given(&[Resize(Wide)]).await;
        self.gallery.when(Enter(Back)).await;
        self.gallery.then(&[Focused(CatalogLink(Input))]).await;
    }

    pub(super) async fn stories_after_returning_from_input_shows_the_language_group(&mut self) {
        self.gallery
            .given_narrow_input_row_also_rejects_focus()
            .await;
        self.gallery.given(&[Resize(Wide), Enter(Back)]).await;
        self.gallery.when(Enter(StoriesTab)).await;
        self.gallery
            .then(&[
                Shown(CatalogHeading, true),
                Shown(CatalogIntroduction, true),
                Shown(LanguageStoryGroup, true),
                Shown(SearchField(DetailRail), false),
            ])
            .await;
    }
}
