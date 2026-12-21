//! Save observations during the action. Compare only the saved results in outcome steps.
mod expectations;
use super::protocol::*;
pub(super) struct Steps<D> {
    driver: D,
    page: Option<Page>,
    hover: Vec<Hover>,
    attempts: Vec<bool>,
}
impl<D: Gallery> Steps<D> {
    pub(super) fn new(driver: Result<D, String>) -> Self {
        Self {
            driver: driver.expect("Open the gallery"),
            page: None,
            hover: Vec::new(),
            attempts: Vec::new(),
        }
    }
    pub(super) fn given_the_component_gallery(&mut self) {
        self.driver.find_collapsible().expect("Find the card");
    }
    pub(super) fn when_i_open_collapsible(&mut self) {
        self.driver.show_collapsible().expect("Open the card");
        self.when_i_read_the_examples();
    }
    pub(super) fn given_the_open_gallery_example(&mut self) {
        self.given_the_component_gallery();
        self.when_i_open_collapsible();
    }
    pub(super) fn when_i_read_the_examples(&mut self) {
        self.page = Some(
            self.driver
                .read_gallery()
                .expect("Read the displayed examples"),
        );
    }
    pub(super) fn when_i_choose(&mut self, choice: Choice) {
        self.driver
            .choose(choice)
            .unwrap_or_else(|err| panic!("Choose {choice:?}. {err}"));
        self.when_i_read_the_examples();
    }
    pub(super) fn when_i_try_the_hidden_folder(&mut self) {
        self.attempts = vec![self.driver.try_activation(Choice::Ui)];
    }
    pub(super) fn when_i_try_the_hidden_options(&mut self) {
        self.attempts = [Choice::Push, Choice::Email, Choice::Sms]
            .map(|choice| self.driver.try_activation(choice))
            .to_vec();
    }
    pub(super) fn when_i_hover_each_row_then_leave(&mut self) {
        self.hover = self.driver.sweep_tree().expect("Move over each row");
    }
    fn page(&self) -> &Page {
        self.page.as_ref().expect("Read the gallery first")
    }
}
