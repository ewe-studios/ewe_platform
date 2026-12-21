//! Choose a page of results.

use super::dsl::PaginationDsl;
use super::protocol::PaginationProtocol;
use ewe_specs::{scenario, specification, AsyncFixture};

pub(super) struct PaginationSpec<'a, F: AsyncFixture> {
    pages: PaginationDsl<'a, F::ProtocolDriver>,
}

#[specification(tests = pagination_cases, async_fixture)]
impl<'a, F> PaginationSpec<'a, F>
where
    F: AsyncFixture,
    F::ProtocolDriver: PaginationProtocol,
{
    pub(super) fn new(fixture: &'a mut F) -> Self {
        Self {
            pages: PaginationDsl::new(fixture.protocol_driver()),
        }
    }

    #[scenario]
    #[valtron::test]
    pub async fn choosing_another_page_changes_the_large_result_set_once(&mut self) {
        self.pages.given_i_am_on_the_first_of_fifty_pages().await;
        self.pages.when_i_choose_page_two().await;
        self.pages.then_page_two_is_current();
        self.pages.and_the_page_changes_once();
    }

    #[scenario]
    #[valtron::test]
    pub async fn disabled_navigation_keeps_page_four(&mut self) {
        self.pages.given_navigation_is_disabled_on_page_four().await;
        self.pages.when_i_try_to_go_to_the_next_page().await;
        self.pages.then_page_four_stays_current();
        self.pages.and_no_page_change_occurs();
    }

    #[scenario]
    #[valtron::test]
    pub async fn previous_returns_to_the_preceding_page(&mut self) {
        self.pages.given_i_am_on_page_five_of_ten().await;
        self.pages.when_i_choose_previous().await;
        self.pages.then_page_four_is_current();
        self.pages.and_the_page_changes_once();
    }

    #[scenario]
    #[valtron::test]
    pub async fn compact_navigation_advances_one_page(&mut self) {
        self.pages
            .given_compact_navigation_shows_page_three_of_ten()
            .await;
        self.pages.when_i_choose_next().await;
        self.pages.then_page_four_is_current();
        self.pages.and_the_page_changes_once();
    }
}

pub(super) use pagination_cases as cases;
