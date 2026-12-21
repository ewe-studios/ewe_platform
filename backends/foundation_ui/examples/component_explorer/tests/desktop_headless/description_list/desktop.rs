//! Register a fresh gallery for each case in each mode.
use super::{dsl::Steps, infra::drivers::desktop::Desktop};
use foundation_core::valtron::valtron_test;
macro_rules! cases {
    ($mode:ident, $server:literal, $($case:ident),+) => {
        mod $mode {
            use super::*;

            $(
                #[valtron_test]
                async fn $case() {
                    Steps::new(Desktop::setup($server).await).$case();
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
    open_summary,
    enable_vertical,
    enable_bordered,
    disable_vertical,
    page_copy,
    initial_options,
    description_paragraphs,
    divider_and_spans,
    disable_bordered,
    select_xsmall,
    select_small,
    restore_medium,
    select_large,
    repository_destination,
    light_layout,
    vertical_without_borders,
    compare_layout_options,
    keep_pairs_on_orientation_change,
    search_list,
    stack_then_remove_borders,
);

/// Reuse the same driver for the existing file-preview integration registration.
pub(crate) async fn file_order(server: bool) {
    Steps::new(Desktop::setup(server).await).file_preview_keeps_its_order();
}
