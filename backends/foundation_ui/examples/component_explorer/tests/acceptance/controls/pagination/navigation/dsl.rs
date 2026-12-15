use super::protocol::PaginationNavigation;

pub(super) struct PaginationNavigationDsl<'a, D> {
    panel: &'a mut D,
    summary: Option<String>,
    locked_next_focus: Option<bool>,
}

impl<'a, D: PaginationNavigation> PaginationNavigationDsl<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self {
            panel,
            summary: None,
            locked_next_focus: None,
        }
    }

    pub(super) async fn given_i_open_the_narrow_results(&mut self) {
        self.panel.prepare_narrow_results().await;
    }

    pub(super) async fn given_a_click_advanced_to_page_two(&mut self) {
        self.given_i_open_the_narrow_results().await;
        self.click_next().await;
        self.then_the_summary_shows_page_two_of_fifty();
    }

    pub(super) async fn given_a_click_advanced_to_page_two_and_editable_next_has_focus(&mut self) {
        self.given_a_click_advanced_to_page_two().await;
        self.try_to_focus_locked_next().await;
        self.then_locked_next_does_not_receive_focus();
        assert!(
            self.panel.focus_editable_next().await,
            "Focus the editable Next control"
        );
    }

    pub(super) async fn when_i_click_next(&mut self) {
        self.click_next().await;
    }

    pub(super) async fn when_i_try_to_focus_locked_next(&mut self) {
        self.try_to_focus_locked_next().await;
    }

    pub(super) async fn when_i_press_enter(&mut self) {
        self.summary = self.panel.press_enter().await;
    }

    pub(super) fn then_the_summary_shows_page_two_of_fifty(&self) {
        assert_eq!(self.summary.as_deref(), Some("Page 2 of 50"));
    }

    pub(super) fn then_locked_next_does_not_receive_focus(&self) {
        assert_eq!(self.locked_next_focus, Some(false));
    }

    pub(super) fn then_the_summary_shows_page_three_of_fifty(&self) {
        assert_eq!(self.summary.as_deref(), Some("Page 3 of 50"));
    }

    async fn click_next(&mut self) {
        self.summary = self.panel.click_next().await;
    }

    async fn try_to_focus_locked_next(&mut self) {
        self.locked_next_focus = Some(self.panel.focus_locked_next().await);
    }
}
