//! Register one fresh desktop window per Toolbar and `ToolbarGroup` scenario in both modes.

use foundation_core::valtron::valtron_test;

use super::{driver::Desktop, spec, steps::Steps};

macro_rules! register {
    ($mode:ident, $server:literal, $($case:ident),+ $(,)?) => {
        mod $mode {
            use super::*;
            $(
                #[valtron_test]
                async fn $case() {
                    spec::$case(Steps::new(Desktop::gallery($server).await));
                }
            )+
        }
    };
}

macro_rules! examples {
    ($mode:ident, $server:literal) => {
        register!(
            $mode,
            $server,
            open_toolbar,
            move_right_with_the_keyboard,
            move_left_with_the_keyboard,
            choose_bold,
            choose_georgia,
            choose_hong_kong,
            search_for_fill,
            confirm_filled,
            choose_xsmall,
            try_to_open_market,
            compare_the_visible_headings_and_descriptions,
            read_the_default_selections,
            clear_bold,
            toggle_italic,
            toggle_underline,
            read_the_market_choices,
            keep_the_toolbar_query_separate,
            choose_toolbar_among_matching_titles,
            group_activate_italic,
            group_inspect_boundaries,
            group_clear_bold_while_italic_is_pressed,
            group_keep_independent_formatting_choices,
        );
    };
}

examples!(desktop_local, false);
examples!(desktop_in_process_server, true);
