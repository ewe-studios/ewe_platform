//! Share route assertions with the individual sample checks.
use super::{expected, Action, Media, Observation, SampleSteps, Target};
use crate::sample_workflows::{
    desktop::sample_steps,
    protocol::{Visual, VisualRoutes},
};
impl<D: VisualRoutes> SampleSteps<'_, D> {
    async fn follow(&mut self, action: Action) {
        let accepted = self.when(action).await;
        self.actions.push((action, accepted));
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
        let card = self.driver.reveal_card(visual);
        self.follow(Action::Enter(panel)).await;
        let example = self.driver.reveal_example(visual);
        let steps = sample_steps(sequence);
        let mut readings = Vec::new();
        for step in steps
            .iter()
            .skip_while(|s| s.action != Action::Enter(panel))
        {
            if !readings.is_empty() {
                self.follow(step.action).await;
            }
            self.save(step.observations).await;
            readings.push((step.observations, std::mem::take(&mut self.saved)));
        }
        self.visit = Some(super::Visit {
            card,
            example,
            readings,
        });
        self.save(&[Observation::Focused(panel)]).await;
    }
    async fn try_action(&mut self, action: Action) {
        self.action = Some((action, self.when(action).await));
    }
    pub(in crate::sample_workflows) fn then_focus_returns_to(&self, panel: Target) {
        let visit = self.visit.as_ref().expect("Open a component");
        assert!(
            visit.card.is_ok() && visit.example.is_ok(),
            "Missing visible card or detail for {panel:?}: {:?} {:?}",
            visit.card,
            visit.example
        );
        assert!(!visit.readings.is_empty(), "No route for {panel:?}");
        for (observations, readings) in &visit.readings {
            Self::check_readings(readings, observations);
        }
        self.check_saved(&[Observation::Focused(panel)]);
    }
    pub(in crate::sample_workflows) async fn when_i_find_chart(&mut self) {
        self.follow(Action::ScrollTo(
            Target::ComponentResultsScroll,
            Target::ChartUpdate,
        ))
        .await;
        self.save(expected(
            "CHART",
            "chart_starts_with_seven_visits_on_tuesday",
        ))
        .await;
    }
    pub(in crate::sample_workflows) fn then_tuesday_has_seven_visits(&self) {
        self.check_saved(expected(
            "CHART",
            "chart_starts_with_seven_visits_on_tuesday",
        ));
    }
    pub(in crate::sample_workflows) async fn when_i_update_visits(&mut self) {
        self.follow(Action::Enter(Target::ChartUpdate)).await;
        self.save(expected(
            "CHART",
            "updating_chart_shows_nine_visits_in_its_value_and_summaries",
        ))
        .await;
    }
    pub(in crate::sample_workflows) fn then_tuesday_has_nine_visits(&self) {
        self.check_saved(expected(
            "CHART",
            "updating_chart_shows_nine_visits_in_its_value_and_summaries",
        ));
    }
    pub(in crate::sample_workflows) async fn when_i_open(&mut self, component: Target) {
        self.follow(Action::Enter(component)).await;
        match component {
            Target::Chart => {
                self.save(expected(
                    "CHART",
                    "opening_chart_shows_its_read_only_examples",
                ))
                .await;
            }
            Target::Carousel => {
                self.carousel = Some(self.driver.reveal_example(Visual::Carousel));
            }
            Target::Collapsible => {
                self.save(&[Observation::Shown(Target::CollapsibleOrder, true)])
                    .await;
            }
            _ => {}
        }
    }
    pub(in crate::sample_workflows) fn then_the_chart_is_read_only(&self) {
        self.check_saved(expected(
            "CHART",
            "opening_chart_shows_its_read_only_examples",
        ));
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
        self.save(&[Observation::Media(Target::CarouselVisits, Media::Visits)])
            .await;
        self.try_action(Action::Reject(Target::CarouselPrevious))
            .await;
    }
    pub(in crate::sample_workflows) fn then_visits_is_the_first_image(&self) {
        self.check_saved(&[Observation::Media(Target::CarouselVisits, Media::Visits)]);
        assert_eq!(
            self.action,
            Some((Action::Reject(Target::CarouselPrevious), false))
        );
    }
    pub(in crate::sample_workflows) async fn when_i_advance_the_preview(&mut self) {
        self.follow(Action::Enter(Target::CarouselNext)).await;
        self.save(&[Observation::Media(Target::CarouselTrend, Media::Trend)])
            .await;
    }
    pub(in crate::sample_workflows) fn then_i_see_trend(&self) {
        self.check_saved(&[Observation::Media(Target::CarouselTrend, Media::Trend)]);
    }
    pub(in crate::sample_workflows) async fn when_i_reverse_the_preview(&mut self) {
        self.follow(Action::Enter(Target::CarouselPrevious)).await;
        self.save(&[Observation::Media(Target::CarouselVisits, Media::Visits)])
            .await;
    }
    pub(in crate::sample_workflows) fn then_i_see_visits(&self) {
        self.check_saved(&[Observation::Media(Target::CarouselVisits, Media::Visits)]);
    }
    pub(in crate::sample_workflows) fn then_the_horizontal_carousel_appears(&self) {
        self.check_actions();
        assert_eq!(self.carousel, Some(Ok(())));
    }
    pub(in crate::sample_workflows) async fn when_i_try_the_closed_workspace(&mut self) {
        self.follow(Action::ScrollTo(
            Target::ComponentResultsScroll,
            Target::CollapsibleOuter,
        ))
        .await;
        self.try_action(Action::Reject(Target::CollapsibleInner))
            .await;
    }
    pub(in crate::sample_workflows) fn then_the_order_appears(&self) {
        self.check_saved(&[Observation::Shown(Target::CollapsibleOrder, true)]);
    }
    pub(in crate::sample_workflows) fn then_the_inner_control_is_unavailable(&self) {
        self.check_actions();
        assert_eq!(
            self.action,
            Some((Action::Reject(Target::CollapsibleInner), false))
        );
    }
    pub(in crate::sample_workflows) async fn when_i_expand_both_controls(&mut self) {
        self.follow(Action::Enter(Target::CollapsibleOuter)).await;
        self.follow(Action::Enter(Target::CollapsibleInner)).await;
        self.save(&[Observation::Shown(Target::CollapsibleInnerContent, true)])
            .await;
    }
    pub(in crate::sample_workflows) fn then_the_inner_content_appears(&self) {
        self.check_saved(&[Observation::Shown(Target::CollapsibleInnerContent, true)]);
    }
    pub(in crate::sample_workflows) async fn when_i_close_the_outer_control(&mut self) {
        self.follow(Action::Enter(Target::CollapsibleOuter)).await;
        self.try_action(Action::Reject(Target::CollapsibleInner))
            .await;
    }
    pub(in crate::sample_workflows) async fn when_i_choose_events(&mut self) {
        self.follow(Action::Enter(Target::ShellEvents)).await;
        self.save(expected("SHELL", "choosing_events_replaces_activity"))
            .await;
    }
    pub(in crate::sample_workflows) fn then_events_replaces_activity(&self) {
        self.check_saved(expected("SHELL", "choosing_events_replaces_activity"));
    }
    pub(in crate::sample_workflows) async fn when_i_reselect_events(&mut self) {
        self.follow(Action::Enter(Target::ShellEvents)).await;
        self.save(
            &[
                expected("SHELL", "reselecting_events_keeps_one_feed_change"),
                &[
                    Observation::Shown(Target::ShellEventsFeed, true),
                    Observation::Shown(Target::ShellActivityFeed, false),
                ],
            ]
            .concat(),
        )
        .await;
    }
    pub(in crate::sample_workflows) fn then_only_events_remains_after_one_change(&self) {
        self.check_saved(
            &[
                expected("SHELL", "reselecting_events_keeps_one_feed_change"),
                &[
                    Observation::Shown(Target::ShellEventsFeed, true),
                    Observation::Shown(Target::ShellActivityFeed, false),
                ],
            ]
            .concat(),
        );
    }
}

use crate::sample_workflows::protocol::{NavigationExample, NavigationRoutes};
impl<D: NavigationRoutes> SampleSteps<'_, D> {
    pub(in crate::sample_workflows) async fn when_i_select_navigation(&mut self) {
        self.follow(Action::Enter(Target::GalleryCategory)).await;
        self.follow(Action::Enter(Target::CategoryNavigation)).await;
    }
    pub(in crate::sample_workflows) async fn when_i_use_navigation(
        &mut self,
        example: NavigationExample,
    ) {
        let (sequence, panel) = match example {
            NavigationExample::Accordion => ("ACCORDION", Target::Accordion),
            NavigationExample::Breadcrumb => ("BREADCRUMB", Target::Breadcrumb),
            NavigationExample::Collapsible => ("COLLAPSIBLE", Target::Collapsible),
            NavigationExample::Dock => ("DOCK", Target::Dock),
            NavigationExample::GridLayout => ("GRID_LAYOUT", Target::GridLayout),
            NavigationExample::GroupBox => ("GROUP_BOX", Target::GroupBox),
            NavigationExample::Resizable => ("RESIZABLE", Target::Resizable),
            NavigationExample::Separator => ("SEPARATOR", Target::Separator),
            NavigationExample::Shell => ("SHELL", Target::Shell),
            NavigationExample::Sidebar => ("SIDEBAR", Target::Sidebar),
            NavigationExample::StatusBar => ("STATUS_BAR", Target::StatusBar),
            NavigationExample::Tabs => ("TABS", Target::Tabs),
            NavigationExample::Welcome => ("WELCOME", Target::Welcome),
            NavigationExample::RevealTabFocus => ("REVEAL_TAB_FOCUS", Target::RevealTabFocus),
        };
        let card = self.driver.find_navigation_card(example);
        let mut detail = Err("The route never opened the component".to_owned());
        let mut readings = Vec::new();
        for step in sample_steps(sequence)
            .iter()
            .skip_while(|s| s.action != Action::Enter(Target::CategoryNavigation))
            .skip(1)
        {
            self.follow(step.action).await;
            if step.action == Action::Enter(panel) {
                detail = self.driver.show_navigation_example(example);
            }
            self.save(step.observations).await;
            readings.push((step.observations, std::mem::take(&mut self.saved)));
        }
        self.driver.finish_navigation_example(example);
        self.visit = Some(super::Visit {
            card,
            example: detail,
            readings,
        });
        self.save(&[Observation::Focused(panel)]).await;
    }
}
