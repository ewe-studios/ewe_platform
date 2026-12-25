//! Register each `ThemeColors` acceptance scenario in both desktop delivery modes.

use super::{infra::SimulatedThemeColors, spec::ThemeColorsSpec};
use foundation_core::valtron::{block_on_future_scoped, valtron_test};

macro_rules! register_delivery_modes {
    ($($scenario:ident),+ $(,)?) => {
        mod desktop_local {
            use super::*;

            $(register_case!($scenario, false);)+
        }

        mod desktop_in_process_server {
            use super::*;

            $(register_case!($scenario, true);)+
        }
    };
}

macro_rules! register_case {
    ($scenario:ident, $server:literal) => {
        #[valtron_test]
        fn $scenario() {
            block_on_future_scoped(async {
                let mut fixture = SimulatedThemeColors::<$server>::setup().await;
                ThemeColorsSpec::new(fixture.driver()).$scenario().await;
            });
        }
    };
}

register_delivery_modes!(
    open_theme_colors,
    choose_expand_all,
    choose_collapse_all,
    search_for_primary,
    clear_search,
    search_for_displayed_color_value,
    search_without_leading_hash,
    copy_the_swatch,
    disable_inherited_colors,
    choose_a_different_theme,
    compare_visible_headings_and_descriptions,
    choose_set_theme,
    inspect_inherited_colors_and_expand_all,
    clear_expand_all,
    hover_over_swatch,
    activate_copy_icon,
    choose_filter_by_value_from_context_menu,
    choose_show_all_values_from_context_menu,
    compare_category_and_sample_panes,
    read_final_categories,
    search_without_matches,
    compare_all_samples_and_checkerboard,
);
