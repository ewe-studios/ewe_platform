//! Show the expected outcomes through named scenario steps.
use super::{
    protocol::{Key::*, Picker::*},
    steps::Steps,
};
pub(super) fn open_combobox(s: &mut Steps) {
    s.given_the_card_is_visible();
    s.when_i_open_the_combobox_card();
    s.then_the_gallery_is_complete();
    s.given_header_position();
    s.then_layout_matches();
    s.when_i_scroll_to_the_lower_examples();
    s.then_lower_examples_match();
}
pub(super) fn open_frameworks(s: &mut Steps) {
    s.given_combobox_is_open();
    s.when_i_open(Default);
    s.then_the_search_precedes_the_choices(Default);
    s.then_frameworks_match(Default, &[], &[]);
}
pub(super) fn mixed_case_search(s: &mut Steps) {
    s.given_combobox_is_open();
    s.when_i_open(Default);
    s.then_the_search_precedes_the_choices(Default);
    s.then_search_has_focus(Default);
    s.when_i_search("sVeLtE");
    s.then_query_is(Default, "sVeLtE");
    s.then_framework_match_is("SvelteKit", &[]);
}
pub(super) fn confirm_match(s: &mut Steps) {
    s.given_combobox_is_open();
    s.when_i_open(Default);
    s.then_the_search_precedes_the_choices(Default);
    s.then_search_has_focus(Default);
    s.when_i_search("sVeLtE");
    s.then_query_is(Default, "sVeLtE");
    s.when_i_press(Enter);
    s.then_committed("SvelteKit");
}
pub(super) fn add_remix(s: &mut Steps) {
    s.given_combobox_is_open();
    s.when_i_open(Multiple);
    s.then_the_search_precedes_the_choices(Multiple);
    s.when_i_choose(Multiple, "Next.js");
    s.then_the_search_precedes_the_choices(Multiple);
    s.when_i_choose(Multiple, "Remix");
    s.then_the_search_precedes_the_choices(Multiple);
    s.then_multiple_is_independent();
}
pub(super) fn open_groups(s: &mut Steps) {
    s.given_combobox_is_open();
    s.when_i_open(Groups);
    s.then_the_search_precedes_the_choices(Groups);
    s.then_groups_have_headings();
}
pub(super) fn choose_tea(s: &mut Steps) {
    s.given_combobox_is_open();
    s.when_i_open(Groups);
    s.then_the_search_precedes_the_choices(Groups);
    s.when_i_choose(Groups, "Tea");
    s.then_closed(Groups);
    s.then_food_is("Tea");
}
pub(super) fn reject_bananas(s: &mut Steps) {
    s.given_combobox_is_open();
    s.when_i_open(Disabled);
    s.then_the_search_precedes_the_choices(Disabled);
    s.when_i_choose(Disabled, "Bananas");
    s.then_disabled_order_matches();
    s.then_the_search_precedes_the_choices(Disabled);
    s.when_i_choose(Disabled, "Broccoli");
    s.then_disabled_order_matches();
}
pub(super) fn choose_healthcare(s: &mut Steps) {
    s.given_combobox_is_open();
    s.when_i_open(Icons);
    s.then_the_search_precedes_the_choices(Icons);
    s.then_industry_art_matches();
    s.then_the_search_precedes_the_choices(Icons);
    s.when_i_choose(Icons, "Healthcare");
    s.then_closed(Icons);
    s.then_industry_trigger_is("Healthcare", "heart");
    s.when_i_open(Icons);
    s.then_the_search_precedes_the_choices(Icons);
    s.then_healthcare_checked();
}
pub(super) fn custom_mark(s: &mut Steps) {
    s.given_combobox_is_open();
    s.when_i_open(Check);
    s.then_the_search_precedes_the_choices(Check);
    s.when_i_choose(Check, "Remix");
    s.then_closed(Check);
    s.when_i_open(Check);
    s.then_the_search_precedes_the_choices(Check);
    s.then_mark_only_on_remix();
}
pub(super) fn read_universities(s: &mut Steps) {
    s.given_combobox_is_open();
    s.then_university_trigger("Harvard University");
    s.when_i_open(Footer);
    s.then_the_search_precedes_the_choices(Footer);
    s.then_schools(None);
    s.then_the_search_precedes_the_choices(Footer);
    s.when_i_choose(Footer, "Harvard University");
    s.then_closed(Footer);
    s.then_university_trigger("Harvard University");
    s.when_i_open(Footer);
    s.then_the_search_precedes_the_choices(Footer);
    s.then_schools(None);
}
pub(super) fn custom_trigger(s: &mut Steps) {
    s.given_combobox_is_open();
    s.then_palette_trigger("Select framework");
    s.when_i_open(Custom);
    s.then_the_search_precedes_the_choices(Custom);
    s.then_frameworks_match(Custom, &[], &[]);
    s.then_the_search_precedes_the_choices(Custom);
    s.when_i_choose(Custom, "Remix");
    s.then_closed(Custom);
    s.then_palette_trigger("Remix");
}
pub(super) fn remove_badge(s: &mut Steps) {
    s.given_combobox_is_open();
    s.then_badges_match();
    s.when_i_remove_the_first_badge();
    s.then_angular_badge_remains();
}
pub(super) fn reject_third(s: &mut Steps) {
    s.given_combobox_is_open();
    s.when_i_open(Maximum);
    s.then_the_search_precedes_the_choices(Maximum);
    s.when_i_choose(Maximum, "React");
    s.then_the_search_precedes_the_choices(Maximum);
    s.when_i_choose(Maximum, "Angular");
    s.then_the_search_precedes_the_choices(Maximum);
    s.then_maximum_checks("React, Angular", &[0, 2], &[1, 3, 4, 5, 6, 7, 8, 9]);
    s.when_i_choose(Maximum, "Astro");
    s.then_maximum_checks("React, Angular", &[0, 2], &[1, 3, 4, 5, 6, 7, 8, 9]);
}
pub(super) fn release_slot(s: &mut Steps) {
    s.given_combobox_is_open();
    s.when_i_open(Maximum);
    s.then_the_search_precedes_the_choices(Maximum);
    s.when_i_choose(Maximum, "React");
    s.then_the_search_precedes_the_choices(Maximum);
    s.when_i_choose(Maximum, "Angular");
    s.then_the_search_precedes_the_choices(Maximum);
    s.then_maximum_checks("React, Angular", &[0, 2], &[1, 3, 4, 5, 6, 7, 8, 9]);
    s.then_the_search_precedes_the_choices(Maximum);
    s.when_i_choose(Maximum, "Angular");
    s.then_the_search_precedes_the_choices(Maximum);
    s.then_maximum_checks("React", &[0], &[]);
    s.then_the_search_precedes_the_choices(Maximum);
    s.when_i_choose(Maximum, "Astro");
    s.then_the_search_precedes_the_choices(Maximum);
    s.then_maximum_checks("React, Astro", &[0, 5], &[1, 2, 3, 4, 6, 7, 8, 9]);
}
pub(super) fn pinned_choices(s: &mut Steps) {
    s.given_combobox_is_open();
    s.when_i_open(Pinned);
    s.then_the_search_precedes_the_choices(Pinned);
    s.then_pinned_checks(false);
    s.then_the_search_precedes_the_choices(Pinned);
    s.when_i_choose(Pinned, "Next.js");
    s.then_pinned_checks(false);
    s.then_the_search_precedes_the_choices(Pinned);
    s.when_i_choose(Pinned, "SvelteKit");
    s.then_pinned_checks(false);
}
pub(super) fn featured(s: &mut Steps) {
    s.given_combobox_is_open();
    s.when_i_open(Rich);
    s.then_the_search_precedes_the_choices(Rich);
    s.then_featured(false);
}
pub(super) fn selected_featured(s: &mut Steps) {
    s.given_combobox_is_open();
    s.when_i_open(Rich);
    s.then_the_search_precedes_the_choices(Rich);
    s.when_i_choose(Rich, "Next.js");
    s.then_closed(Rich);
    s.when_i_open(Rich);
    s.then_the_search_precedes_the_choices(Rich);
    s.then_featured(true);
}
pub(super) fn read_overflow(s: &mut Steps) {
    s.given_combobox_is_open();
    s.then_overflow("React", "Angular", "+3 more");
    s.when_i_open(Overflow);
    s.then_the_search_precedes_the_choices(Overflow);
    s.then_overflow_rows();
}
pub(super) fn remove_count(s: &mut Steps) {
    s.given_combobox_is_open();
    s.given_header_position();
    s.when_i_scroll_to_the_lower_examples();
    s.then_initial_count();
    s.when_i_open(Count);
    s.then_the_search_precedes_the_choices(Count);
    s.when_i_choose(Count, "Astro");
    s.then_remaining_count(5);
    s.then_the_search_precedes_the_choices(Count);
    s.when_i_choose(Count, "Django");
    s.then_remaining_count(4);
    s.then_the_search_precedes_the_choices(Count);
    s.when_i_choose(Count, "VueJS");
    s.then_remaining_count(3);
    s.then_the_search_precedes_the_choices(Count);
    s.when_i_choose(Count, "Angular");
    s.then_remaining_count(2);
}
pub(super) fn page_description(s: &mut Steps) {
    s.given_the_card_is_visible();
    s.when_i_open_the_combobox_card();
    s.then_the_gallery_is_complete();
    s.then_page_description_matches();
}
pub(super) fn headings(s: &mut Steps) {
    s.given_the_card_is_visible();
    s.when_i_open_the_combobox_card();
    s.then_the_gallery_is_complete();
    s.then_headings_match();
}
pub(super) fn initial_groups(s: &mut Steps) {
    s.given_combobox_is_open();
    s.then_food_is("Apples");
    s.when_i_open(Groups);
    s.then_the_search_precedes_the_choices(Groups);
    s.then_groups_have_headings();
}
pub(super) fn reject_coffee(s: &mut Steps) {
    s.given_combobox_is_open();
    s.when_i_open(Groups);
    s.then_the_search_precedes_the_choices(Groups);
    s.when_i_choose(Groups, "Coffee");
    s.then_food_is("Apples");
    s.then_groups_have_headings();
}
pub(super) fn keyboard_astro(s: &mut Steps) {
    s.given_combobox_is_open();
    s.when_i_open_from_keyboard(Default);
    s.then_search_has_focus(Default);
    s.then_the_search_precedes_the_choices(Default);
    s.then_search_has_focus(Default);
    s.when_i_search("astro");
    s.then_query_is(Default, "astro");
    s.when_i_press(Enter);
    s.then_committed("Astro");
}
pub(super) fn empty_university(s: &mut Steps) {
    s.given_combobox_is_open();
    s.when_i_open(Footer);
    s.then_the_search_precedes_the_choices(Footer);
    s.then_search_has_focus(Footer);
    s.when_i_search("Northbridge College");
    s.then_query_is(Footer, "Northbridge College");
    s.then_empty_schools();
    s.when_i_press(Enter);
    s.then_empty_search_stays_active();
    s.then_query_is(Footer, "Northbridge College");
    s.when_i_press(Escape);
    s.then_university_creation_cancelled();
    s.when_i_open(Footer);
    s.when_i_choose(Footer, "MIT");
    s.then_closed(Footer);
    s.then_university_trigger("MIT");
}
pub(super) fn new_university(s: &mut Steps) {
    s.given_combobox_is_open();
    s.when_i_open(Footer);
    s.then_the_search_precedes_the_choices(Footer);
    s.then_search_has_focus(Footer);
    s.when_i_search("Northbridge College");
    s.then_query_is(Footer, "Northbridge College");
    s.when_i_add_the_university();
    s.then_university_added("Northbridge College");
    s.then_the_search_precedes_the_choices(Footer);
    s.when_i_choose(Footer, "Northbridge College");
    s.then_closed(Footer);
    s.then_university_trigger("Northbridge College");
    s.when_i_open(Footer);
    s.then_the_search_precedes_the_choices(Footer);
    s.then_schools(Some("Northbridge College"));
}
pub(super) fn summaries(s: &mut Steps) {
    s.given_combobox_is_open();
    s.given_header_position();
    s.when_i_scroll_to_the_lower_examples();
    s.then_badges_match();
    s.then_overflow("React", "Angular", "+3 more");
    s.then_initial_count();
    s.then_reports_align();
}
pub(super) fn escape_keeps_astro(s: &mut Steps) {
    s.given_combobox_is_open();
    s.when_i_open(Default);
    s.then_the_search_precedes_the_choices(Default);
    s.when_i_choose(Default, "Astro");
    s.then_closed(Default);
    s.then_committed("Astro");
    s.when_i_open(Default);
    s.then_the_search_precedes_the_choices(Default);
    s.then_search_has_focus(Default);
    s.when_i_search("Remix");
    s.then_query_is(Default, "Remix");
    s.then_framework_match_is("Remix", &["Astro"]);
    s.when_i_press(Escape);
    s.then_committed("Astro");
}
pub(super) fn disabled_order(s: &mut Steps) {
    s.given_combobox_is_open();
    s.when_i_open(Disabled);
    s.then_the_search_precedes_the_choices(Disabled);
    s.then_disabled_order_matches();
}
pub(super) fn reject_grouped_broccoli(s: &mut Steps) {
    s.given_combobox_is_open();
    s.when_i_open(Groups);
    s.then_the_search_precedes_the_choices(Groups);
    s.when_i_choose(Groups, "Broccoli");
    s.then_food_is("Apples");
    s.then_groups_have_headings();
}
pub(super) fn create_north_campus(s: &mut Steps) {
    s.given_combobox_is_open();
    s.when_i_open(Footer);
    s.then_the_search_precedes_the_choices(Footer);
    s.then_search_has_focus(Footer);
    s.when_i_search("North Campus");
    s.then_query_is(Footer, "North Campus");
    s.then_empty_schools();
    s.when_i_add_the_university();
    s.then_university_added("North Campus");
}
pub(super) fn education_icon(s: &mut Steps) {
    s.given_combobox_is_open();
    s.when_i_open(Icons);
    s.then_the_search_precedes_the_choices(Icons);
    s.then_search_has_focus(Icons);
    s.when_i_search("Education");
    s.then_query_is(Icons, "Education");
    s.then_the_search_precedes_the_choices(Icons);
    s.when_i_choose(Icons, "Education");
    s.then_closed(Icons);
    s.then_closed(Icons);
    s.then_industry_trigger_is("Education", "book-open");
}
pub(super) fn highlight_broccoli(s: &mut Steps) {
    s.given_combobox_is_open();
    s.when_i_open(Groups);
    s.then_the_search_precedes_the_choices(Groups);
    s.then_search_has_focus(Groups);
    s.when_i_search("Vegetables");
    s.then_query_is(Groups, "Vegetables");
    s.then_vegetables(0);
    s.when_i_press(Down);
    s.then_vegetables(2);
    s.when_i_press(Up);
    s.then_vegetables(0);
}
pub(super) fn return_on_broccoli(s: &mut Steps) {
    s.given_combobox_is_open();
    s.when_i_open(Groups);
    s.then_the_search_precedes_the_choices(Groups);
    s.then_search_has_focus(Groups);
    s.when_i_search("Vegetables");
    s.then_query_is(Groups, "Vegetables");
    s.when_i_press(Down);
    s.then_vegetables(2);
    s.when_i_press(Enter);
    s.then_spinach_has_focus();
}
pub(super) fn confirm_spinach(s: &mut Steps) {
    s.given_combobox_is_open();
    s.when_i_open(Groups);
    s.then_the_search_precedes_the_choices(Groups);
    s.then_search_has_focus(Groups);
    s.when_i_search("Vegetables");
    s.then_query_is(Groups, "Vegetables");
    s.when_i_press(Down);
    s.then_vegetables(2);
    s.when_i_press(Enter);
    s.then_spinach_has_focus();
}
pub(super) fn palette_nuxt(s: &mut Steps) {
    s.given_combobox_is_open();
    s.when_i_open(Custom);
    s.then_the_search_precedes_the_choices(Custom);
    s.then_search_has_focus(Custom);
    s.when_i_search("nuxt");
    s.then_query_is(Custom, "nuxt");
    s.when_i_press(Enter);
    s.then_closed(Custom);
    s.then_palette_trigger("Nuxt.js");
}
pub(super) fn maximum_search(s: &mut Steps) {
    s.given_combobox_is_open();
    s.when_i_open(Maximum);
    s.then_the_search_precedes_the_choices(Maximum);
    s.then_search_has_focus(Maximum);
    s.when_i_search("Qwik");
    s.then_query_is(Maximum, "Qwik");
    s.then_search_filters_rows(Maximum, &["Qwik"]);
}
pub(super) fn pinned_search(s: &mut Steps) {
    s.given_combobox_is_open();
    s.when_i_open(Pinned);
    s.then_the_search_precedes_the_choices(Pinned);
    s.then_search_has_focus(Pinned);
    s.when_i_search("Remix");
    s.then_query_is(Pinned, "Remix");
    s.then_search_filters_rows(Pinned, &["Remix"]);
}
pub(super) fn rich_search(s: &mut Steps) {
    s.given_combobox_is_open();
    s.when_i_open(Rich);
    s.then_the_search_precedes_the_choices(Rich);
    s.then_search_has_focus(Rich);
    s.when_i_search("astro");
    s.then_query_is(Rich, "astro");
    s.then_search_filters_rows(Rich, &["Astro"]);
}
pub(super) fn maximum_nextjs(s: &mut Steps) {
    s.given_combobox_is_open();
    s.when_i_open(Maximum);
    s.then_the_search_precedes_the_choices(Maximum);
    s.when_i_choose(Maximum, "React");
    s.then_the_search_precedes_the_choices(Maximum);
    s.when_i_choose(Maximum, "Nextjs");
    s.then_the_search_precedes_the_choices(Maximum);
    s.then_maximum_checks("React, Nextjs", &[0, 1], &[2, 3, 4, 5, 6, 7, 8, 9]);
    s.then_the_search_precedes_the_choices(Maximum);
    s.when_i_choose(Maximum, "React");
    s.then_the_search_precedes_the_choices(Maximum);
    s.when_i_choose(Maximum, "Angular");
    s.then_the_search_precedes_the_choices(Maximum);
    s.then_maximum_checks("Nextjs, Angular", &[1, 2], &[0, 3, 4, 5, 6, 7, 8, 9]);
}
pub(super) fn reopen_pinned(s: &mut Steps) {
    s.given_combobox_is_open();
    s.when_i_open(Pinned);
    s.then_the_search_precedes_the_choices(Pinned);
    s.then_pinned_checks(false);
    s.then_the_search_precedes_the_choices(Pinned);
    s.when_i_choose(Pinned, "Nuxt.js");
    s.then_nuxt_only_in_trigger();
    s.when_i_open(Pinned);
    s.then_the_search_precedes_the_choices(Pinned);
    s.then_pinned_checks(true);
}
pub(super) fn promote_overflow(s: &mut Steps) {
    s.given_combobox_is_open();
    s.given_header_position();
    s.when_i_scroll_to_the_lower_examples();
    s.then_overflow("React", "Angular", "+3 more");
    s.when_i_open(Overflow);
    s.then_the_search_precedes_the_choices(Overflow);
    s.when_i_choose(Overflow, "React");
    s.then_overflow("Angular", "Astro", "+2 more");
    s.then_initial_count();
}
pub(super) fn remove_count_angular(s: &mut Steps) {
    s.given_combobox_is_open();
    s.given_header_position();
    s.when_i_scroll_to_the_lower_examples();
    s.then_initial_count();
    s.when_i_open(Count);
    s.then_the_search_precedes_the_choices(Count);
    s.when_i_choose(Count, "Angular");
    s.then_count_reports(&["React", "Nextjs", "VueJS", "Django", "Astro"]);
}

pub(super) fn food_preview(s: &mut Steps) {
    s.given_food_preview();
    s.when_i_filter_food("bro");
    s.then_only_broccoli_is_visible();
}
pub(super) fn popup_reduced_motion(s: &mut Steps) {
    s.given_combobox_is_open();
    s.when_i_open(Default);
    s.then_the_search_precedes_the_choices(Default);
    s.then_open_popup_is_aligned();
    s.when_i_press(Escape);
    s.then_closed(Default);
    s.when_i_open(Custom);
    s.then_the_search_precedes_the_choices(Custom);
    s.then_list_is_above_trigger();
}
pub(super) fn popup_motion(s: &mut Steps) {
    s.given_combobox_is_open();
    s.given_motion_is_enabled();
    s.when_i_open(Default);
    s.then_the_search_precedes_the_choices(Default);
    s.when_the_popup_opens();
    s.then_surface_approaches_trigger_gap();
    s.when_i_press(Escape);
    s.then_closed(Default);
}
pub(super) fn fruit_heading(s: &mut Steps) {
    s.given_combobox_is_open();
    s.when_i_open(Groups);
    s.then_the_search_precedes_the_choices(Groups);
    s.then_search_has_focus(Groups);
    s.when_i_search("Fruits");
    s.then_query_is(Groups, "Fruits");
    s.then_filtered_food_is(
        &["Apples", "Bananas", "Cherries"],
        &[0],
        &[],
        [Some(0), None, None],
    );
}
pub(super) fn vegetable_heading(s: &mut Steps) {
    s.given_combobox_is_open();
    s.when_i_open(Groups);
    s.then_the_search_precedes_the_choices(Groups);
    s.then_search_has_focus(Groups);
    s.when_i_search("Vegetables");
    s.then_query_is(Groups, "Vegetables");
    s.then_filtered_food_is(
        &["Carrots", "Broccoli", "Spinach"],
        &[],
        &[1],
        [None, Some(0), None],
    );
}
pub(super) fn beverage_heading(s: &mut Steps) {
    s.given_combobox_is_open();
    s.when_i_open(Groups);
    s.then_the_search_precedes_the_choices(Groups);
    s.then_search_has_focus(Groups);
    s.when_i_search("BEVERAGES");
    s.then_query_is(Groups, "BEVERAGES");
    s.then_filtered_food_is(
        &["Tea", "Coffee", "Juice"],
        &[],
        &[1],
        [None, None, Some(0)],
    );
}
pub(super) fn match_broccoli(s: &mut Steps) {
    s.given_combobox_is_open();
    s.when_i_open(Groups);
    s.then_the_search_precedes_the_choices(Groups);
    s.then_search_has_focus(Groups);
    s.when_i_search("RoC");
    s.then_query_is(Groups, "RoC");
    s.then_filtered_food_is(&["Broccoli"], &[], &[0], [None, Some(0), None]);
}
pub(super) fn match_coffee(s: &mut Steps) {
    s.given_combobox_is_open();
    s.when_i_open(Groups);
    s.then_the_search_precedes_the_choices(Groups);
    s.then_search_has_focus(Groups);
    s.when_i_search("offee");
    s.then_query_is(Groups, "offee");
    s.then_filtered_food_is(&["Coffee"], &[], &[0], [None, None, Some(0)]);
}
pub(super) fn child_match_wins(s: &mut Steps) {
    s.given_combobox_is_open();
    s.when_i_open(Groups);
    s.then_the_search_precedes_the_choices(Groups);
    s.then_search_has_focus(Groups);
    s.when_i_search("a");
    s.then_query_is(Groups, "a");
    s.then_filtered_food_is(
        &["Apples", "Bananas", "Carrots", "Spinach", "Tea"],
        &[0],
        &[],
        [Some(0), Some(2), Some(4)],
    );
}

pub(super) fn unavailable_food(s: &mut Steps) {
    s.given_food_preview();
    s.when_i_filter_food("bro");
    s.then_only_broccoli_is_visible();
    s.when_i_try_broccoli();
    s.then_the_field_has_no_selection();
}

pub(super) fn outside_click_dismisses(s: &mut Steps) {
    s.given_combobox_is_open();
    s.when_i_open(Default);
    s.then_the_search_precedes_the_choices(Default);
    s.when_i_click_the_background();
    s.then_closed(Default);
    s.when_i_open(Default);
    s.then_the_search_precedes_the_choices(Default);
    s.when_i_click_the_trigger(Default);
    s.then_closed(Default);
}
