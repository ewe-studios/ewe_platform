//! Register one fresh desktop window per `Settings` scenario in both modes.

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
            open_settings,
            read_appearance,
            choose_open_general_font,
            choose_reveal_line_height,
            choose_reveal_auto_update,
            search_for_update,
            clear_the_search,
            choose_courier_new,
            try_to_increase_font_size,
            try_to_decrease_line_height,
            choose_outline,
            choose_compact,
            reset_changed_setting_on_general,
            enable_disable_settings,
            release_disable_settings,
            toggle_auto_update,
            read_links,
            compare_visible_headings_and_descriptions,
            inspect_foo,
            search_for_bar,
            choose_fill,
            choose_normal,
            read_font_and_other_before_editing,
            edit_the_command_path,
            lock_the_command_path,
            reset_the_command_path,
            open_repository,
            open_rust_docs,
            open_website,
            search_settings_without_changing_gallery_page,
        );
    };
}

examples!(desktop_local, false);
examples!(desktop_in_process_server, true);
