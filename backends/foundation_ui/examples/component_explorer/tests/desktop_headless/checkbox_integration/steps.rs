use super::driver::{LinkDriver, Reply};
pub(super) struct Links {
    driver: LinkDriver,
    visible: Option<[bool; 4]>,
    results: Option<[Reply; 4]>,
}
impl Links {
    pub(super) async fn start() -> Self {
        Self {
            driver: LinkDriver::open().await,
            visible: None,
            results: None,
        }
    }
    pub(super) fn given_the_terms_links_are_visible(&mut self) {
        self.visible = Some(self.driver.visible_terms_links());
    }
    pub(super) fn when_i_try_the_four_unavailable_links(&mut self) {
        self.results = Some(self.driver.try_unavailable_links());
    }
    pub(super) fn then_no_link_opens(&self) {
        let results = self.results.as_ref().unwrap();
        assert_eq!(self.visible, Some([true; 4]));
        for result in results {
            assert_eq!(result.destinations, Vec::<String>::new());
        }
    }
    pub(super) fn then_only_the_application_rejection_reports_an_error(&self) {
        let results = self.results.as_ref().unwrap();
        assert_eq!(
            results.each_ref().map(|r| r.accepted),
            [false, true, true, true]
        );
        assert_eq!(
            results.each_ref().map(|r| r.failed),
            [false, false, false, true]
        );
    }
}
