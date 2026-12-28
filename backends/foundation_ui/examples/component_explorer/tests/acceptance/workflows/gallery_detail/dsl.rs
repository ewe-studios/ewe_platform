use super::protocol::{
    Action::{self, *},
    AfterTyping,
    Component::{self, Calendar, Input},
    GalleryDetailPanel, InputRejected, ScrollArea,
    Search::{self, Catalog, DetailRail},
    Target::{self, *},
    WindowSize::{CompactShort, CompactTall},
};

pub(super) const CALENDAR_QUERY: &str = "calendar";
pub(super) const BUTTON_QUERY: &str = "button";

#[derive(Debug)]
pub(super) enum Observation {
    Shown(Target, bool),
    Focused(Target),
    RailSelection(Component),
    Heading(&'static str),
    Query(Search, &'static str),
}

pub(crate) struct GalleryDetail<'a, D>(&'a mut D);

impl<'a, D: GalleryDetailPanel> GalleryDetail<'a, D> {
    pub(crate) fn new(panel: &'a mut D) -> Self {
        Self(panel)
    }

    pub(super) async fn given(&mut self, setup: &[Action]) {
        for &action in setup {
            self.apply(action).await;
        }
    }

    pub(super) async fn given_catalog_masthead_is_shown(&mut self) {
        self.then(&[
            Observation::Shown(CatalogHeading, true),
            Observation::Shown(CatalogIntroduction, true),
        ])
        .await;
    }

    pub(crate) async fn given_calendar_is_open_from_filtered_catalog(&mut self) {
        self.given(&[
            SubmitSearch(Catalog, CALENDAR_QUERY),
            Enter(CatalogLink(Calendar)),
        ])
        .await;
    }

    pub(crate) async fn given_compact_calendar_is_open(&mut self) {
        self.given(&[Resize(CompactShort), Enter(CatalogLink(Calendar))])
            .await;
    }

    pub(super) async fn given_calendar_rail_is_scrolled(&mut self) {
        self.given_calendar_is_open_from_filtered_catalog().await;
        self.given(&[ScrollDown(ScrollArea::DetailRail)]).await;
    }

    pub(super) async fn given_calendar_rail_is_filtered_to_button(&mut self) {
        self.given_calendar_rail_is_scrolled().await;
        self.given(&[SubmitSearch(DetailRail, BUTTON_QUERY)]).await;
    }

    pub(crate) async fn given_input_is_open_from_catalog(&mut self) {
        self.given(&[Enter(CatalogLink(Input))]).await;
    }

    pub(super) async fn given_input_rail_search_has_focus(&mut self) {
        self.given_input_is_open_from_catalog().await;
        self.given(&[Focus(SearchField(DetailRail))]).await;
    }

    pub(super) async fn given_input_detail_is_narrow(&mut self) {
        self.given_input_rail_search_has_focus().await;
        self.given(&[Resize(CompactTall)]).await;
    }

    pub(super) async fn given_narrow_input_search_rejects_focus(&mut self) {
        self.given_input_detail_is_narrow().await;
        let result = self.0.act(Focus(SearchField(DetailRail))).await;
        Self::then_input_is_rejected(&result);
    }

    pub(super) async fn given_narrow_input_row_also_rejects_focus(&mut self) {
        self.given_narrow_input_search_rejects_focus().await;
        let result = self.0.act(Focus(DetailRow(Input))).await;
        Self::then_input_is_rejected(&result);
    }

    pub(super) async fn when_i_type_chart_without_waiting(&mut self) {
        self.0
            .rapid_search("chart", AfterTyping::Stay)
            .await
            .expect("Enter the complete search");
    }

    pub(super) async fn when_i_type_chart_and_tab_away(&mut self) {
        self.0
            .rapid_search("chart", AfterTyping::Tab)
            .await
            .expect("Move on during search");
    }
    pub(super) async fn when_i_type_chart_and_clear_the_search(&mut self) {
        self.0
            .rapid_search("chart", AfterTyping::Clear)
            .await
            .expect("Clear the search");
    }
    pub(super) async fn then_search_does_not_take_focus_back(&mut self) {
        assert!(!self.0.has_focus(SearchField(Catalog)).await);
    }
    pub(super) async fn then_the_catalog_returns(&mut self) {
        self.then(&[Observation::Query(Catalog, "")]).await;
        assert!(self.0.has_card("Chart").await);
        assert!(self.0.has_card("Checkbox").await);
        assert!(self.0.has_card("Switch").await);
        assert!(self.0.has_card("Input").await);
    }
    pub(super) async fn then_i_see_chart_without_the_partial_matches(&mut self) {
        self.then(&[Observation::Query(Catalog, "chart")]).await;
        assert!(self.0.has_card("Chart").await);
        assert!(!self.0.has_card("Checkbox").await);
        assert!(!self.0.has_card("Switch").await);
    }

    pub(super) async fn when(&mut self, action: Action) {
        self.apply(action).await;
    }

    pub(super) async fn when_attempting(&mut self, action: Action) -> Result<(), InputRejected> {
        self.0.act(action).await
    }

    pub(super) fn then_input_is_accepted(result: Result<(), InputRejected>) {
        result.expect("Accept Enter on the Back control");
    }

    pub(super) fn then_input_is_rejected(result: &Result<(), InputRejected>) {
        assert!(result.is_err(), "Reject focus on the hidden control");
    }

    pub(super) async fn then(&mut self, expectations: &[Observation]) {
        for expected in expectations {
            use Observation::*;
            match *expected {
                Shown(target, visible) => {
                    assert_eq!(self.0.is_shown(target).await, visible, "{expected:?}");
                }
                Focused(target) => {
                    assert!(self.0.has_focus(target).await, "{expected:?}");
                }
                RailSelection(component) => {
                    assert_eq!(
                        self.0.rail_selection(component).await,
                        Some(true),
                        "{expected:?}"
                    );
                }
                Heading(text) => {
                    assert_eq!(
                        self.0.detail_heading().await.as_deref(),
                        Some(text),
                        "{expected:?}"
                    );
                }
                Query(search, text) => {
                    assert_eq!(
                        self.0.query(search).await.as_deref(),
                        Some(text),
                        "{expected:?}"
                    );
                }
            }
        }
    }

    async fn apply(&mut self, action: Action) {
        self.0
            .act(action)
            .await
            .unwrap_or_else(|error| panic!("Apply {action:?}: {error:?}"));
    }
}
