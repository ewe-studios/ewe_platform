//! Each case starts with a new gallery session.

use super::{
    dsl::Steps,
    protocol::{Breadcrumb, Level::*},
};

impl<D: Breadcrumb> Steps<D> {
    pub(super) async fn opening_shows_two_paths_without_a_selection(&mut self) {
        self.report(None).await;
        self.original_paths().await;
        assert!(self.0.sections_align().await, "Place Default above Interactive. Match both frame edges, heights and heading positions.");
    }

    pub(super) async fn descriptions_explain_the_two_paths(&mut self) {
        assert_eq!(
            self.0.description().await,
            "A breadcrumb navigation element that shows the current location in a hierarchy."
        );
        let [(plain, plain_help), (active, active_help)] = self.0.titles().await;
        assert_eq!(plain, "Default");
        assert_eq!(plain_help, "Shows the current location in a hierarchy.");
        assert_eq!(active, "Interactive");
        assert_eq!(
            active_help,
            "Earlier levels can respond to navigation clicks."
        );
    }

    pub(super) async fn only_three_levels_are_links(&mut self) {
        let mut links = self.0.links().await;
        links.sort();
        assert_eq!(links, ["Current", "Documents", "Projects"]);
    }

    pub(super) async fn home_does_not_start_a_report(&mut self) {
        self.0.click(Home).await;
        self.report(None).await;
        self.original_paths().await;
    }

    pub(super) async fn documents_starts_the_report(&mut self) {
        self.report(None).await;
        self.0.click(Documents).await;
        self.report(Some("Selected: Documents")).await;
        self.original_paths().await;
    }

    pub(super) async fn projects_replaces_documents(&mut self) {
        self.given_selection(Documents, "Selected: Documents").await;
        self.0.click(Projects).await;
        self.report(Some("Selected: Projects")).await;
        self.original_paths().await;
    }

    pub(super) async fn current_replaces_projects_and_stays_last(&mut self) {
        self.given_selection(Projects, "Selected: Projects").await;
        self.0.click(Current).await;
        self.report(Some("Selected: Current")).await;
        self.original_paths().await;
    }

    pub(super) async fn home_keeps_the_previous_report(&mut self) {
        self.given_selection(Documents, "Selected: Documents").await;
        self.0.click(Home).await;
        self.report(Some("Selected: Documents")).await;
        self.original_paths().await;
    }

    pub(super) async fn default_keeps_the_interactive_selection(&mut self) {
        self.given_selection(Projects, "Selected: Projects").await;
        self.0.click(DefaultDocuments).await;
        self.report(Some("Selected: Projects")).await;
        self.original_paths().await;
    }

    pub(super) async fn default_home_is_plain(&mut self) {
        self.0.click(DefaultHome).await;
        self.report(None).await;
    }

    pub(super) async fn default_projects_is_plain(&mut self) {
        self.0.click(DefaultProjects).await;
        self.report(None).await;
    }

    pub(super) async fn chevrons_point_to_the_next_level(&mut self) {
        self.presentation("ChevronRight").await;
    }

    pub(super) async fn current_labels_have_stronger_contrast_without_button_frames(&mut self) {
        self.original_paths().await;
        for path in self.0.trails().await {
            assert!(
                path.last_emphasized,
                "Require stronger contrast on the final label in {}",
                path.heading
            );
            assert!(path.plain_labels, "Reject boxed labels in {}", path.heading);
        }
    }

    pub(super) async fn changing_theme_keeps_current_levels_distinct(&mut self) {
        self.0.switch_theme().await;
        self.presentation("ChevronRight").await;
    }

    pub(super) async fn reading_from_the_right_reverses_the_chevrons(&mut self) {
        self.0.right_to_left().await;
        self.presentation("ChevronLeft").await;
    }
}
