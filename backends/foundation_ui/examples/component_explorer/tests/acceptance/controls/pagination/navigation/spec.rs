use super::{dsl::PaginationNavigationDsl, protocol::PaginationNavigation};

pub(super) struct PaginationNavigationSpec<'a, D> {
    pages: PaginationNavigationDsl<'a, D>,
}

impl<'a, D: PaginationNavigation> PaginationNavigationSpec<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self {
            pages: PaginationNavigationDsl::new(panel),
        }
    }

    pub(super) async fn clicking_next_shows_page_two(&mut self) {
        self.pages.given_i_open_the_narrow_results().await;
        self.pages.when_i_click_next().await;
        self.pages.then_the_summary_shows_page_two_of_fifty();
    }

    pub(super) async fn locked_next_refuses_focus(&mut self) {
        self.pages.given_a_click_advanced_to_page_two().await;
        self.pages.when_i_try_to_focus_locked_next().await;
        self.pages.then_locked_next_does_not_receive_focus();
    }

    pub(super) async fn enter_on_next_shows_page_three(&mut self) {
        self.pages
            .given_a_click_advanced_to_page_two_and_editable_next_has_focus()
            .await;
        self.pages.when_i_press_enter().await;
        self.pages.then_the_summary_shows_page_three_of_fifty();
    }
}
