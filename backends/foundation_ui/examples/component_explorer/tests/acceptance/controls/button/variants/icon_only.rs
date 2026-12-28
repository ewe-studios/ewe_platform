//! Register the Button cases in both delivery modes.
mod steps;
use crate::simulated_button_variants::{DesktopButtonVariants as Desktop, Gallery};
use foundation_core::valtron::valtron_test;
pub(super) use steps::{inspect_icon_colors, then_sprite_matches, GLYPHS, SLOTS};
macro_rules! register {
    ($server:literal,$index:literal,$($test:ident => $scenario:ident($($arg:expr),*)),+) => {$(
        #[valtron_test]
        async fn $test(){
            let mut desktop=Desktop::review($server,1141.).await;
            super::super::steps::$scenario(&mut desktop,$index,$($arg),*);
        }
    )+};
}
macro_rules! slot_cases {
    ($module:ident,$index:literal,$server:literal)=>{
        mod $module {
            use super::*;
            #[valtron_test]
            async fn enabled_button_without_visible_text(){
                let gallery=Gallery::read($server).await;
                super::super::steps::enabled_button_without_visible_text(&gallery,$index);
            }
            register!($server,$index,
                accessible_button_at_rest=>accessible_button_at_rest(),
                symbol_stroke_and_contours=>symbol_stroke_and_contours(),
                symbol_paint_bounds=>symbol_paint_bounds(),
                rotating_loading_symbol=>rotating_loading_symbol(),
                painted_face=>painted_face(),
                loading_replaces_then_restores_symbol=>loading_replaces_then_restores_symbol(),
                medium_square_gap_and_symbol=>geometry(2),
                xsmall_square_and_symbol=>geometry(0),
                small_square_and_symbol=>geometry(1),
                large_square_and_symbol=>geometry(3)
            );
        }
    };
}
macro_rules! delivery {
    ($mode:ident,$server:literal) => {
        mod $mode {
            use super::*;
            slot_cases!(primary_search, 0, $server);
            slot_cases!(info, 1, $server);
            slot_cases!(danger_close, 2, $server);
            slot_cases!(second_primary_search, 3, $server);
            slot_cases!(outline_search, 4, $server);
            slot_cases!(ghost_arrow_left, 5, $server);
        }
    };
}
delivery!(local, false);
delivery!(in_process_server, true);
