//! State the starting page and check the result of one navigation attempt.

use super::protocol::{Destination, Page, PaginationProtocol, Results};

pub(super) struct PaginationDsl<'a, D> {
    driver: &'a mut D,
    start: Option<(Results, Page)>,
    outcome: Option<Page>,
}

impl<'a, D: PaginationProtocol> PaginationDsl<'a, D> {
    pub fn new(driver: &'a mut D) -> Self {
        Self {
            driver,
            start: None,
            outcome: None,
        }
    }

    async fn start_at(&mut self, results: Results, number: usize, total: usize) {
        let page = self.driver.open_pages(results).await;
        assert_eq!((page.number, page.total), (number, total));
        assert_eq!(page.changes, 0);
        assert_eq!(
            page.next_enabled,
            !matches!(results, Results::Disabled),
            "Check whether Next is available"
        );
        self.start = Some((results, page));
    }

    pub async fn given_i_am_on_the_first_of_fifty_pages(&mut self) {
        self.start_at(Results::Large, 1, 50).await;
    }

    pub async fn given_navigation_is_disabled_on_page_four(&mut self) {
        self.start_at(Results::Disabled, 4, 10).await;
    }

    pub async fn given_i_am_on_page_five_of_ten(&mut self) {
        self.start_at(Results::Default, 5, 10).await;
    }

    pub async fn given_compact_navigation_shows_page_three_of_ten(&mut self) {
        self.start_at(Results::Compact, 3, 10).await;
    }

    async fn choose(&mut self, destination: Destination) {
        let (results, before) = self.start.as_ref().expect("Open a result set");
        self.outcome = Some(self.driver.navigate(*results, destination, before).await);
    }

    pub async fn when_i_choose_page_two(&mut self) {
        self.choose(Destination::Number(2)).await;
    }

    pub async fn when_i_try_to_go_to_the_next_page(&mut self) {
        self.choose(Destination::Next).await;
    }

    pub async fn when_i_choose_previous(&mut self) {
        self.choose(Destination::Previous).await;
    }

    pub async fn when_i_choose_next(&mut self) {
        self.choose(Destination::Next).await;
    }

    fn current_page(&self, number: usize) {
        let (_, before) = self.start.as_ref().expect("Open a result set");
        let after = self.outcome.as_ref().expect("Choose a page");
        assert_eq!(after.number, number);
        assert_eq!(after.total, before.total);
    }

    pub fn then_page_two_is_current(&self) {
        self.current_page(2);
    }

    pub fn then_page_four_stays_current(&self) {
        self.current_page(4);
    }

    pub fn then_page_four_is_current(&self) {
        self.current_page(4);
    }

    pub fn and_the_page_changes_once(&self) {
        assert_eq!(self.outcome.as_ref().expect("Choose a page").changes, 1);
    }

    pub fn and_no_page_change_occurs(&self) {
        assert_eq!(
            self.outcome
                .as_ref()
                .expect("Try the disabled control")
                .changes,
            0
        );
    }
}
