//! Register one fresh desktop window per `NativeMenu` scenario in both modes.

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
            open_native_menu,
            right_click_builder,
            choose_word_wrap,
            open_more,
            open_edit,
            choose_open_menu,
            read_descriptions,
            clear_in_builder,
            enable_in_dropdown,
            inspect_open_recent,
            open_github_once,
            reject_disabled_item,
            choose_native_menu_among_matching_titles,
        );
    };
}

examples!(desktop_local, false);
examples!(desktop_in_process_server, true);
