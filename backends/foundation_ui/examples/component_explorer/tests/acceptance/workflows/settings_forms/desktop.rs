//! Register each scenario once for each simulated desktop delivery mode.

use foundation_core::valtron::valtron_test;

use super::{dsl::Step, spec};
use crate::simulated_settings_forms::SimulatedSettingsForms;

macro_rules! register_one {
    ($steps:ident, $name:ident, $start:expr, $server:literal) => {
        #[valtron_test]
        async fn $name() {
            let mut driver = SimulatedSettingsForms::setup($server).await;
            spec::run(&mut driver, $start, $steps, stringify!($name));
        }
    };
}

macro_rules! accent_detail {
    ($server:literal) => {
        #[valtron_test]
        async fn hovering_red_keeps_the_original_accent_color() {
            crate::color_picker::hovering_red_keeps_the_original_accent_color($server).await;
        }
        #[valtron_test]
        async fn clicking_red_after_hover_commits_the_red_accent_color() {
            crate::color_picker::clicking_red_after_hover_commits_the_red_accent_color($server)
                .await;
        }
    };
}

macro_rules! food_preview {
    ($server:literal) => {
        #[valtron_test]
        async fn searching_for_bro_shows_broccoli_and_hides_carrot() {
            crate::combobox::check_food_preview($server).await;
        }
        #[valtron_test]
        async fn clicking_filtered_broccoli_leaves_the_field_without_a_committed_value() {
            crate::combobox::check_unavailable_food($server).await;
        }
    };
}

macro_rules! stock_search {
    ($server:literal) => {
        #[valtron_test]
        async fn down_on_the_stock_chooser_focuses_its_query() {
            crate::command::stock_down($server).await;
        }
        #[valtron_test]
        async fn a_stock_search_for_zzz_reports_no_stocks() {
            crate::command::stock_empty($server).await;
        }
        #[valtron_test]
        async fn escape_from_empty_stock_results_restores_chooser_focus() {
            crate::command::stock_escape($server).await;
        }
    };
}

macro_rules! register_delivery_modes {
    (
        $($steps:ident {
            Given $start:expr;
            $(Scenario $name:ident:
                $(Given $setup:expr;)*
                When $action:expr;
                Then [$($observation:expr),+ $(,)?];
            )+
        })+
    ) => {
        $(
            const $steps: &[Step] = &[
                $(
                    $(Step { name: "", action: $setup, observations: &[] },)*
                    Step {
                        name: stringify!($name),
                        action: $action,
                        observations: &[$($observation),+],
                    },
                )+
            ];
        )+

        mod desktop_local {
            use super::*;

            $($(register_one!($steps, $name, $start, false);)*)+
            accent_detail!(false);
            food_preview!(false);
            stock_search!(false);
        }

        mod desktop_in_process_server {
            use super::*;

            $($(register_one!($steps, $name, $start, true);)*)+
            accent_detail!(true);
            food_preview!(true);
            stock_search!(true);
        }
    };
}

spec::examples!(register_delivery_modes);
