//! Register one test per visible outcome and delivery mode.

use super::dsl::Steps;
use crate::simulated_breadcrumb::DesktopBreadcrumb;
use foundation_core::valtron::{block_on_future_scoped, valtron_test};

macro_rules! cases {
    ($mode:ident, $server:literal, $($case:ident),+ $(,)?) => {
        mod $mode {
            use super::*;
            $(
                #[valtron_test]
                fn $case() {
                    block_on_future_scoped(async {
                        let panel = DesktopBreadcrumb::open($server).await;
                        Steps(panel).$case().await;
                    });
                }
            )+
        }
    };
}

macro_rules! both {
    ($($case:ident),+ $(,)?) => {
        cases!(local, false, $($case),+);
        cases!(in_process_server, true, $($case),+);
    };
}

both!(
    opening_shows_two_paths_without_a_selection,
    descriptions_explain_the_two_paths,
    only_three_levels_are_links,
    home_does_not_start_a_report,
    documents_starts_the_report,
    projects_replaces_documents,
    current_replaces_projects_and_stays_last,
    home_keeps_the_previous_report,
    default_keeps_the_interactive_selection,
    default_home_is_plain,
    default_projects_is_plain,
    chevrons_point_to_the_next_level,
    current_labels_have_stronger_contrast_without_button_frames,
    changing_theme_keeps_current_levels_distinct,
    reading_from_the_right_reverses_the_chevrons,
);
