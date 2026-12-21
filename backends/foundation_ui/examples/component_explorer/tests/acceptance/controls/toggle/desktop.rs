//! Run every shared scenario with a fresh fixture on each desktop delivery path.

use foundation_core::valtron::{block_on_future_scoped, valtron_test};

use super::{dsl::Group, infra::drivers::desktop::DesktopToggle, spec::ToggleSpec};

macro_rules! register_case {
    ($server:literal, $name:ident, $scenario:ident $(, $argument:expr)*) => {
        #[valtron_test]
        fn $name() {
            block_on_future_scoped(async {
                let mut fixture = DesktopToggle::setup($server).await;
                ToggleSpec::new(&mut fixture).$scenario($($argument),*).await;
            });
        }
    };
}

macro_rules! register_delivery_modes {
    ($($name:ident => $scenario:ident $(($($argument:expr),+))?),+ $(,)?) => {
        mod desktop_local {
            use super::*;

            $(register_case!(false, $name, $scenario $($(, $argument)+)?);)+
        }

        mod desktop_in_process_server {
            use super::*;

            $(register_case!(true, $name, $scenario $($(, $argument)+)?);)+
        }
    };
}

register_delivery_modes!(
    click_current_week => clicking_the_current_period_clears_the_summary,
    click_day => clicking_a_single_choice_replaces_its_group_selection(Group::Period, 0),
    click_week => clicking_a_single_choice_replaces_its_group_selection(Group::Period, 1),
    click_month => clicking_a_single_choice_replaces_its_group_selection(Group::Period, 2),
    click_compact => clicking_a_single_choice_replaces_its_group_selection(Group::Density, 0),
    click_comfortable => clicking_a_single_choice_replaces_its_group_selection(Group::Density, 1),
    click_spacious => clicking_a_single_choice_replaces_its_group_selection(Group::Density, 2),
    space_on_spacious => space_clears_spacious_without_changing_month,
    space_on_month => space_clears_month_without_changing_spacious,
    space_on_month_after_spacious => space_clears_month_after_spacious_is_clear,
    click_bold => clicking_an_independent_choice_preserves_the_other_choices(0),
    click_italic => clicking_an_independent_choice_preserves_the_other_choices(1),
    click_code => clicking_an_independent_choice_preserves_the_other_choices(2),
    click_ghost_bell => clicking_an_independent_choice_preserves_the_other_choices(3),
    click_ghost_inbox => clicking_an_independent_choice_preserves_the_other_choices(4),
    click_ghost_check => clicking_an_independent_choice_preserves_the_other_choices(5),
    click_outline_bell => clicking_an_independent_choice_preserves_the_other_choices(6),
    click_outline_inbox => clicking_an_independent_choice_preserves_the_other_choices(7),
    click_outline_check => clicking_an_independent_choice_preserves_the_other_choices(8),
    click_favorite => clicking_an_independent_choice_preserves_the_other_choices(9),
    space_on_bold => space_clears_only_the_focused_independent_choice(0),
    space_on_italic => space_clears_only_the_focused_independent_choice(1),
    space_on_code => space_clears_only_the_focused_independent_choice(2),
    space_on_ghost_bell => space_clears_only_the_focused_independent_choice(3),
    space_on_ghost_inbox => space_clears_only_the_focused_independent_choice(4),
    space_on_ghost_check => space_clears_only_the_focused_independent_choice(5),
    space_on_outline_bell => space_clears_only_the_focused_independent_choice(6),
    space_on_outline_inbox => space_clears_only_the_focused_independent_choice(7),
    space_on_outline_check => space_clears_only_the_focused_independent_choice(8),
    space_on_favorite => space_clears_only_the_focused_independent_choice(9),
    space_on_gallery_preview => space_clears_the_gallery_preview,
    open_detail => opening_detail_keeps_the_cleared_preview_and_the_default_size,
    select_extra_small => selecting_a_size_keeps_preview_clear(0),
    select_small => selecting_a_size_keeps_preview_clear(1),
    select_medium => selecting_a_size_keeps_preview_clear(2),
    select_large => selecting_a_size_keeps_preview_clear(3),
    return_to_gallery => returning_to_the_gallery_shows_favorite_pressed,
    reopen_detail => reopening_detail_keeps_large_selected,
    reset => reset_restores_preview_favorite_and_size,
);
