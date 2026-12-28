use super::{
    dsl::Steps,
    protocol::{Choice, Gallery},
};
impl<D: Gallery> Steps<D> {
    pub(super) fn open_collapsible(&mut self) {
        self.given_the_component_gallery();
        self.when_i_open_collapsible();
        self.then_the_sections_match();
        self.then_order_details_are(false);
    }
    pub(super) fn page_description(&mut self) {
        self.given_the_component_gallery();
        self.when_i_open_collapsible();
        self.then_i_see_the_description(false);
        self.when_i_choose(Choice::Theme);
        self.then_i_see_the_description(true);
    }
    pub(super) fn initial_frame_geometry(&mut self) {
        self.given_the_open_gallery_example();
        self.when_i_read_the_examples();
        self.then_layout_matches_kit();
    }
    pub(super) fn toggle_details(&mut self) {
        self.given_the_component_gallery();
        self.when_i_open_collapsible();
        self.then_order_details_are(false);
        self.when_i_choose(Choice::Order);
        self.then_order_details_are(true);
    }
    pub(super) fn collapse_details(&mut self) {
        self.given_the_open_gallery_example();
        self.when_i_choose(Choice::Order);
        self.then_order_details_are(true);
        self.when_i_choose(Choice::Order);
        self.then_order_details_are(false);
    }
    pub(super) fn click_question_text(&mut self) {
        self.given_the_component_gallery();
        self.when_i_open_collapsible();
        self.then_answer_is_visible(false);
        self.when_i_choose(Choice::Question);
        self.then_answer_is_visible(true);
        self.when_i_choose(Choice::QuestionArrow);
        self.then_answer_is_visible(false);
    }
    pub(super) fn bottom_trigger(&mut self) {
        self.given_the_component_gallery();
        self.when_i_open_collapsible();
        self.then_billing_details_are(false);
        self.when_i_choose(Choice::Usage);
        self.then_billing_details_are(true);
        self.when_i_choose(Choice::Usage);
        self.then_billing_details_are(false);
    }
    pub(super) fn expand_settings(&mut self) {
        self.given_the_open_gallery_example();
        self.when_i_choose(Choice::Settings);
        self.then_notifications_are(None);
        self.when_i_try_the_hidden_options();
        self.then_hidden_controls_reject_input(3);
        self.when_i_choose(Choice::Settings);
        self.then_notifications_are(Some([true, false, false]));
    }
    pub(super) fn toggle_email(&mut self) {
        self.given_the_component_gallery();
        self.when_i_open_collapsible();
        self.then_notifications_are(Some([true, false, false]));
        self.when_i_choose(Choice::Email);
        self.then_notifications_are(Some([true, true, false]));
    }
    pub(super) fn expand_keys(&mut self) {
        self.given_the_open_gallery_example();
        self.when_i_choose(Choice::Keys);
        self.then_keys_are_visible(false);
        self.when_i_choose(Choice::Add);
        self.then_keys_are_visible(false);
        self.when_i_choose(Choice::Keys);
        self.then_keys_are_visible(true);
    }
    pub(super) fn development_more(&mut self) {
        self.given_the_component_gallery();
        self.when_i_open_collapsible();
        self.then_keys_are_visible(true);
        self.when_i_choose(Choice::Development);
        self.then_keys_are_visible(true);
        self.when_i_choose(Choice::Production);
        self.then_keys_are_visible(true);
        self.when_i_choose(Choice::Staging);
        self.then_keys_are_visible(true);
    }
    pub(super) fn collapse_ui(&mut self) {
        self.given_the_open_gallery_example();
        self.when_i_choose(Choice::Ui);
        self.then_tree_shows(true, true);
        self.when_i_choose(Choice::Ui);
        self.then_tree_shows(true, false);
    }
    pub(super) fn expand_profile(&mut self) {
        self.given_the_open_gallery_example();
        self.when_i_choose(Choice::Profile);
        self.then_profile_details_are(false);
        self.when_i_choose(Choice::Profile);
        self.then_profile_details_are(true);
    }
    pub(super) fn headings_and_descriptions(&mut self) {
        self.given_the_open_gallery_example();
        self.when_i_read_the_examples();
        self.then_the_sections_match();
    }
    pub(super) fn initial_disclosures(&mut self) {
        self.given_the_open_gallery_example();
        self.when_i_read_the_examples();
        self.then_order_details_are(false);
        self.then_answer_is_visible(false);
        self.then_billing_details_are(false);
        self.then_notifications_are(Some([true, false, false]));
        self.then_keys_are_visible(true);
        self.then_tree_shows(true, false);
        self.then_profile_details_are(true);
    }
    pub(super) fn turn_off_push(&mut self) {
        self.given_the_component_gallery();
        self.when_i_open_collapsible();
        self.then_notifications_are(Some([true, false, false]));
        self.when_i_choose(Choice::Push);
        self.then_notifications_are(Some([false, false, false]));
    }
    pub(super) fn turn_on_sms(&mut self) {
        self.given_the_component_gallery();
        self.when_i_open_collapsible();
        self.then_notifications_are(Some([true, false, false]));
        self.when_i_choose(Choice::Sms);
        self.then_notifications_are(Some([true, false, true]));
    }
    pub(super) fn reopen_settings(&mut self) {
        self.given_the_open_gallery_example();
        self.when_i_choose(Choice::Email);
        self.then_notifications_are(Some([true, true, false]));
        self.when_i_choose(Choice::Settings);
        self.then_notifications_are(None);
        self.when_i_choose(Choice::Settings);
        self.then_notifications_are(Some([true, true, false]));
    }
    pub(super) fn displayed_masks(&mut self) {
        self.given_the_open_gallery_example();
        self.when_i_read_the_examples();
        self.then_keys_are_visible(true);
    }
    pub(super) fn add_key(&mut self) {
        self.given_the_component_gallery();
        self.when_i_open_collapsible();
        self.then_keys_are_visible(true);
        self.when_i_choose(Choice::Add);
        self.then_keys_are_visible(true);
    }
    pub(super) fn billing(&mut self) {
        self.given_the_component_gallery();
        self.when_i_open_collapsible();
        self.then_billing_details_are(false);
        self.when_i_choose(Choice::Billing);
        self.then_billing_details_are(false);
    }
    pub(super) fn expand_ui(&mut self) {
        self.given_the_open_gallery_example();
        self.when_i_choose(Choice::Components);
        self.then_tree_shows(false, false);
        self.when_i_choose(Choice::Components);
        self.then_tree_shows(true, false);
        self.when_i_choose(Choice::Ui);
        self.then_tree_shows(true, true);
    }
    pub(super) fn hover_nested_rows(&mut self) {
        self.given_the_open_gallery_example();
        self.when_i_choose(Choice::Ui);
        self.then_tree_shows(true, true);
        self.when_i_hover_each_row_then_leave();
        self.then_only_the_hovered_row_has_accent(false);
        self.when_i_choose(Choice::Theme);
        self.when_i_hover_each_row_then_leave();
        self.then_only_the_hovered_row_has_accent(true);
    }
    pub(super) fn collapse_components(&mut self) {
        self.given_the_open_gallery_example();
        self.when_i_choose(Choice::Ui);
        self.then_tree_shows(true, true);
        self.when_i_choose(Choice::Components);
        self.then_tree_shows(false, false);
    }
    pub(super) fn reopen_components(&mut self) {
        self.given_the_open_gallery_example();
        self.when_i_choose(Choice::Ui);
        self.then_tree_shows(true, true);
        self.when_i_choose(Choice::Components);
        self.then_tree_shows(false, false);
        self.when_i_choose(Choice::Components);
        self.then_tree_shows(true, true);
    }
    pub(super) fn password_answer(&mut self) {
        self.given_the_component_gallery();
        self.when_i_open_collapsible();
        self.then_answer_is_visible(false);
        self.when_i_choose(Choice::Question);
        self.then_answer_is_visible(true);
    }
    pub(super) fn billing_summary(&mut self) {
        self.given_the_open_gallery_example();
        self.when_i_read_the_examples();
        self.then_billing_details_are(false);
    }
    pub(super) fn collapse_profile(&mut self) {
        self.given_the_component_gallery();
        self.when_i_open_collapsible();
        self.then_profile_details_are(true);
        self.when_i_choose(Choice::Profile);
        self.then_profile_details_are(false);
    }
    pub(super) fn restore_profile_details(&mut self) {
        self.given_the_open_gallery_example();
        self.when_i_choose(Choice::Profile);
        self.then_profile_details_are(false);
        self.when_i_choose(Choice::Ui);
        self.then_tree_shows(true, true);
        self.when_i_choose(Choice::Profile);
        self.then_profile_details_are(true);
        self.then_tree_shows(true, true);
    }
    pub(super) fn reveal_notification_defaults(&mut self) {
        self.given_the_open_gallery_example();
        self.when_i_choose(Choice::Settings);
        self.then_notifications_are(None);
        self.when_i_choose(Choice::Settings);
        self.then_notifications_are(Some([true, false, false]));
    }
    pub(super) fn restore_closed_folder(&mut self) {
        self.given_the_open_gallery_example();
        self.when_i_choose(Choice::Components);
        self.then_tree_shows(false, false);
        self.when_i_choose(Choice::Components);
        self.then_tree_shows(true, false);
    }
    pub(super) fn preserve_order_summary(&mut self) {
        self.given_the_component_gallery();
        self.when_i_open_collapsible();
        self.then_order_details_are(false);
        self.when_i_choose(Choice::Order);
        self.then_order_details_are(true);
    }
    pub(super) fn base_restore_closed_child(&mut self) {
        self.given_the_open_gallery_example();
        self.when_i_choose(Choice::Components);
        self.then_tree_shows(false, false);
        self.when_i_choose(Choice::Components);
        self.then_tree_shows(true, false);
    }
    pub(super) fn base_restore_open_child(&mut self) {
        self.given_the_open_gallery_example();
        self.when_i_choose(Choice::Ui);
        self.then_tree_shows(true, true);
        self.when_i_choose(Choice::Components);
        self.then_tree_shows(false, false);
        self.when_i_try_the_hidden_folder();
        self.then_hidden_controls_reject_input(1);
        self.when_i_choose(Choice::Components);
        self.then_tree_shows(true, true);
    }
    pub(super) fn styled_question_in_both_themes(&mut self) {
        self.given_the_component_gallery();
        self.when_i_open_collapsible();
        self.then_i_see_the_description(false);
        self.then_answer_is_visible(false);
        self.when_i_choose(Choice::Question);
        self.then_answer_is_visible(true);
        self.when_i_choose(Choice::QuestionArrow);
        self.then_answer_is_visible(false);
        self.when_i_choose(Choice::Theme);
        self.then_i_see_the_description(true);
        self.then_answer_is_visible(false);
        self.when_i_choose(Choice::Question);
        self.then_answer_is_visible(true);
    }
}
