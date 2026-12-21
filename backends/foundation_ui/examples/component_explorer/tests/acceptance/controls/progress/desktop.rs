//! Register each scenario with a fresh, thread-bound desktop fixture.

use super::{infra::DesktopProgress, spec::ProgressSpec};
use foundation_core::valtron::{block_on_future_scoped, valtron_test};

macro_rules! register_case {
    ($scenario:ident, $server:literal) => {
        #[valtron_test]
        fn $scenario() {
            block_on_future_scoped(async {
                let mut panel = DesktopProgress::setup($server).await;
                ProgressSpec::new(&mut panel).$scenario().await;
            });
        }
    };
}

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

register_delivery_modes!(
    opening_detail_keeps_the_gallery_value,
    choosing_empty_updates_both_displays,
    choosing_quarter_updates_both_displays,
    choosing_three_quarters_updates_both_displays,
    choosing_full_updates_both_displays,
    returning_to_the_gallery_keeps_full_progress,
    clicking_loading_hides_analysis_progress,
    choosing_a_preset_while_loading_updates_the_upload,
    leaving_loading_restores_progress_and_the_estimate,
    enter_selects_extra_small_and_keeps_the_value,
    enter_selects_small_and_keeps_the_value,
    enter_selects_medium_and_keeps_the_value,
    enter_selects_large_and_keeps_the_value,
    starting_the_upload_shows_sixty_percent,
    cancelling_the_upload_marks_both_displays,
    playing_after_cancel_starts_at_zero,
    one_tick_advances_both_displays_to_two_percent,
    time_does_not_advance_a_cancelled_replay,
    full_playback_after_a_second_cancel_reaches_completion,
    reset_stops_playback_and_restores_the_sample_after_two_ticks,
);
