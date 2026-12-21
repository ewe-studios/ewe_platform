//! Register the Button cases in both delivery modes.
mod steps;
use crate::simulated_button_variants::Gallery;
use foundation_core::valtron::valtron_test;
pub(super) use steps::then_art_matches;
pub(crate) use steps::transport;
macro_rules! register_delivery {
    ($mode:ident, $server:literal, $($case:ident),+) => {
        mod $mode {
            use super::*;
            $(
                #[valtron_test]
                async fn $case() {
                    let gallery = Gallery::read($server).await;
                    super::steps::$case(&gallery);
                }
            )+
        }
    };
}
macro_rules! both_modes {
    ($($case:ident),+) => {
        register_delivery!(local, false, $($case),+);
        register_delivery!(signed_server, true, $($case),+);
    };
}
both_modes!(
    page_description_matches_kit,
    complete_story_in_kit_order,
    exact_section_copy_and_actions,
    ordered_faces_and_unlabelled_symbols,
    progress_matches_four_labels_and_sweeps
);
