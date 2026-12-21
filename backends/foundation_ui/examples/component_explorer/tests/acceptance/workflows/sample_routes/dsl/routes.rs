//! Share route assertions with the individual sample checks.
use super::{Action, Media, Observation, SampleSteps, Target};
use crate::sample_workflows::{
    desktop::{observe_sample_step, replay_sample_after_opening},
    protocol::{Visual, VisualRoutes},
};
impl<D: VisualRoutes> SampleSteps<'_, D> {
    async fn follow(&mut self, action: Action) {
        let accepted = self.when(action).await;
        Self::assert_action(action, accepted);
    }
    pub(in crate::sample_workflows) async fn given_i_browse_components(&mut self) {
        self.follow(Action::Enter(Target::CatalogComponents)).await;
    }
    pub(in crate::sample_workflows) async fn when_i_select_visuals(&mut self) {
        self.follow(Action::Enter(Target::GalleryCategory)).await;
        self.follow(Action::Enter(Target::CategoryVisuals)).await;
    }
    pub(in crate::sample_workflows) async fn when_i_use_the_example(&mut self, visual: Visual) {
        let (sequence, panel) = match visual {
            Visual::Avatar => ("AVATAR", Target::Avatar),
            Visual::Badge => ("BADGE", Target::Badge),
            Visual::Carousel => ("CAROUSEL", Target::Carousel),
            Visual::Chart => ("CHART", Target::Chart),
            Visual::DescriptionList => ("DESCRIPTION_LIST", Target::DescriptionList),
            Visual::Icon => ("ICON", Target::Icon),
            Visual::Image => ("IMAGE", Target::Image),
            Visual::Marker => ("MARKER", Target::Marker),
            Visual::Tag => ("TAG", Target::Tag),
        };
        assert!(self.0.has_card(visual), "Missing {visual:?} card");
        self.follow(Action::Enter(panel)).await;
        assert!(
            self.0.displays_example(visual),
            "Missing {visual:?} example"
        );
        replay_sample_after_opening(self.0, sequence, panel).await;
    }
    pub(in crate::sample_workflows) async fn then_focus_returns_to(&mut self, panel: Target) {
        self.observe(&[Observation::Focused(panel)]).await;
    }
    pub(in crate::sample_workflows) async fn when_i_find_chart(&mut self) {
        self.follow(Action::ScrollTo(
            Target::ComponentResultsScroll,
            Target::ChartUpdate,
        ))
        .await;
    }
    pub(in crate::sample_workflows) async fn then_tuesday_has_seven_visits(&mut self) {
        observe_sample_step(self.0, "CHART", "chart_starts_with_seven_visits_on_tuesday").await;
    }
    pub(in crate::sample_workflows) async fn when_i_update_visits(&mut self) {
        self.follow(Action::Enter(Target::ChartUpdate)).await;
    }
    pub(in crate::sample_workflows) async fn then_tuesday_has_nine_visits(&mut self) {
        observe_sample_step(
            self.0,
            "CHART",
            "updating_chart_shows_nine_visits_in_its_value_and_summaries",
        )
        .await;
    }
    pub(in crate::sample_workflows) async fn when_i_open(&mut self, component: Target) {
        self.follow(Action::Enter(component)).await;
    }
    pub(in crate::sample_workflows) async fn then_the_chart_is_read_only(&mut self) {
        observe_sample_step(
            self.0,
            "CHART",
            "opening_chart_shows_its_read_only_examples",
        )
        .await;
    }
    pub(in crate::sample_workflows) async fn when_i_return_to_components(&mut self) {
        self.follow(Action::Enter(Target::PanelBack)).await;
    }
    pub(in crate::sample_workflows) async fn when_i_find_carousel(&mut self) {
        self.follow(Action::ScrollTo(
            Target::ComponentResultsScroll,
            Target::CarouselNext,
        ))
        .await;
    }
    pub(in crate::sample_workflows) async fn then_visits_is_the_first_image(&mut self) {
        self.observe(&[Observation::Media(Target::CarouselVisits, Media::Visits)])
            .await;
        self.follow(Action::Reject(Target::CarouselPrevious)).await;
    }
    pub(in crate::sample_workflows) async fn when_i_advance_the_preview(&mut self) {
        self.follow(Action::Enter(Target::CarouselNext)).await;
    }
    pub(in crate::sample_workflows) async fn then_i_see_trend(&mut self) {
        self.observe(&[Observation::Media(Target::CarouselTrend, Media::Trend)])
            .await;
    }
    pub(in crate::sample_workflows) async fn when_i_reverse_the_preview(&mut self) {
        self.follow(Action::Enter(Target::CarouselPrevious)).await;
    }
    pub(in crate::sample_workflows) async fn then_i_see_visits(&mut self) {
        self.observe(&[Observation::Media(Target::CarouselVisits, Media::Visits)])
            .await;
    }
    pub(in crate::sample_workflows) fn then_the_horizontal_carousel_appears(&self) {
        assert!(self.0.displays_example(Visual::Carousel));
    }
    pub(in crate::sample_workflows) async fn then_the_inner_control_is_unavailable(&mut self) {
        self.follow(Action::Reject(Target::CollapsibleInner)).await;
    }
    pub(in crate::sample_workflows) async fn when_i_expand_both_controls(&mut self) {
        self.follow(Action::Enter(Target::CollapsibleOuter)).await;
        self.follow(Action::Enter(Target::CollapsibleInner)).await;
    }
    pub(in crate::sample_workflows) async fn then_the_inner_content_appears(&mut self) {
        self.observe(&[Observation::Shown(Target::CollapsibleInnerContent, true)])
            .await;
    }
    pub(in crate::sample_workflows) async fn when_i_close_the_outer_control(&mut self) {
        self.follow(Action::Enter(Target::CollapsibleOuter)).await;
    }
    pub(in crate::sample_workflows) async fn when_i_choose_events(&mut self) {
        self.follow(Action::Enter(Target::ShellEvents)).await;
    }
    pub(in crate::sample_workflows) async fn then_events_replaces_activity(&mut self) {
        observe_sample_step(self.0, "SHELL", "choosing_events_replaces_activity").await;
    }
    pub(in crate::sample_workflows) async fn then_only_events_remains_after_one_change(&mut self) {
        observe_sample_step(self.0, "SHELL", "reselecting_events_keeps_one_feed_change").await;
        self.observe(&[
            Observation::Shown(Target::ShellEventsFeed, true),
            Observation::Shown(Target::ShellActivityFeed, false),
        ])
        .await;
    }
}
