use super::steps::Links;
pub(super) fn unavailable_links(s: &mut Links) {
    s.given_the_terms_links_are_visible();
    s.when_i_try_the_four_unavailable_links();
    s.then_no_link_opens();
    s.then_only_the_application_rejection_reports_an_error();
}
