//! Run each scenario with a fresh simulated desktop fixture in each delivery mode.

use foundation_core::valtron::{block_on_future_scoped, valtron_test};

use super::{
    dsl::{LockedExample, OptionExample, ProjectStep, WindowExample},
    infra::SimulatedCheckbox,
    protocol::Size,
    spec::CheckboxSpec,
};

macro_rules! register_case {
    ($server:literal, $name:ident, $scenario:ident $(, $example:expr)*) => {
        #[valtron_test]
        fn $name() {
            block_on_future_scoped(async {
                let mut fixture = SimulatedCheckbox::<$server>::setup().await;
                CheckboxSpec::new(fixture.driver()).$scenario($($example),*).await;
            });
        }
    };
}

macro_rules! register_delivery_modes {
    ($($name:ident => $scenario:ident $(($($example:expr),+))?),+ $(,)?) => {
        mod desktop_local {
            use super::*;

            $(register_case!(false, $name, $scenario $($(, $example)+)?);)+
        }

        mod desktop_in_process_server {
            use super::*;

            $(register_case!(true, $name, $scenario $($(, $example)+)?);)+
        }
    };
}

register_delivery_modes!(
    click_product_updates => clicking_an_option_changes_only_that_option(OptionExample::Updates),
    click_remember_device => clicking_an_option_changes_only_that_option(OptionExample::Remember),
    click_unlabelled => clicking_an_option_changes_only_that_option(OptionExample::Unlabelled),
    click_automatic_updates => clicking_an_option_changes_only_that_option(OptionExample::Automatic),
    click_notify_new_device => clicking_an_option_changes_only_that_option(OptionExample::Notify),
    click_accept_terms => clicking_an_option_changes_only_that_option(OptionExample::Terms),
    space_on_product_updates => space_restores_the_option(OptionExample::Updates),
    space_on_remember_device => space_restores_the_option(OptionExample::Remember),
    space_on_unlabelled => space_restores_the_option(OptionExample::Unlabelled),
    space_on_automatic_updates => space_restores_the_option(OptionExample::Automatic),
    space_on_notify_new_device => space_restores_the_option(OptionExample::Notify),
    space_on_accept_terms => space_restores_the_option(OptionExample::Terms),
    narrow_window_product_updates => the_option_is_visible_and_reachable_in_the_window(OptionExample::Updates, WindowExample::Narrow),
    narrow_window_remember_device => the_option_is_visible_and_reachable_in_the_window(OptionExample::Remember, WindowExample::Narrow),
    narrow_window_unlabelled => the_option_is_visible_and_reachable_in_the_window(OptionExample::Unlabelled, WindowExample::Narrow),
    narrow_window_automatic_updates => the_option_is_visible_and_reachable_in_the_window(OptionExample::Automatic, WindowExample::Narrow),
    narrow_window_notify_new_device => the_option_is_visible_and_reachable_in_the_window(OptionExample::Notify, WindowExample::Narrow),
    narrow_window_accept_terms => the_option_is_visible_and_reachable_in_the_window(OptionExample::Terms, WindowExample::Narrow),
    wide_window_product_updates => the_option_is_visible_and_reachable_in_the_window(OptionExample::Updates, WindowExample::Wide),
    wide_window_remember_device => the_option_is_visible_and_reachable_in_the_window(OptionExample::Remember, WindowExample::Wide),
    wide_window_unlabelled => the_option_is_visible_and_reachable_in_the_window(OptionExample::Unlabelled, WindowExample::Wide),
    wide_window_automatic_updates => the_option_is_visible_and_reachable_in_the_window(OptionExample::Automatic, WindowExample::Wide),
    wide_window_notify_new_device => the_option_is_visible_and_reachable_in_the_window(OptionExample::Notify, WindowExample::Wide),
    wide_window_accept_terms => the_option_is_visible_and_reachable_in_the_window(OptionExample::Terms, WindowExample::Wide),
    notes_selection_makes_all_files_mixed_in_detail => notes_selection_makes_all_files_mixed_in_detail,
    select_all_project_files => changing_the_project_updates_its_files_and_parent(ProjectStep::SelectAll),
    clear_all_project_files => changing_the_project_updates_its_files_and_parent(ProjectStep::ClearAll),
    select_cargo => changing_the_project_updates_its_files_and_parent(ProjectStep::SelectCargo),
    select_main => changing_the_project_updates_its_files_and_parent(ProjectStep::SelectMain),
    select_readme => changing_the_project_updates_its_files_and_parent(ProjectStep::SelectReadme),
    returning_keeps_the_gallery_selection => returning_keeps_the_gallery_selection,
    reset_restores_initial_file_selections => reset_restores_initial_file_selections,
    click_disabled_checked => clicking_a_locked_checkbox_leaves_it_unchanged(LockedExample::Checked),
    click_disabled_clear => clicking_a_locked_checkbox_leaves_it_unchanged(LockedExample::Clear),
    click_locked_file => clicking_a_locked_checkbox_leaves_it_unchanged(LockedExample::File),
    enter_on_disabled_checked => a_locked_checkbox_rejects_enter(LockedExample::Checked),
    enter_on_disabled_clear => a_locked_checkbox_rejects_enter(LockedExample::Clear),
    enter_on_locked_file => a_locked_checkbox_rejects_enter(LockedExample::File),
    choose_small => choosing_a_size_preserves_the_checked_value(Size::Small),
    choose_medium => choosing_a_size_preserves_the_checked_value(Size::Medium),
    choose_large => choosing_a_size_preserves_the_checked_value(Size::Large),
    choose_extra_small => choosing_a_size_preserves_the_checked_value(Size::ExtraSmall),
    reset_restores_medium_and_clears_the_checkbox => reset_restores_medium_and_clears_the_checkbox,
    automatic_updates_explain_when_downloads_occur => automatic_updates_explain_when_downloads_occur,
    terms_description_includes_the_link => terms_description_includes_the_link,
    clicking_the_link_leaves_terms_unaccepted => clicking_the_link_leaves_terms_unaccepted,
    entering_the_link_keeps_terms_accepted => entering_the_link_keeps_terms_accepted,
);
