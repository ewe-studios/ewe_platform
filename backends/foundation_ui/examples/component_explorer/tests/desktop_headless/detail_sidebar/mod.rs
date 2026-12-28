//! Check the shared detail sidebar in both delivery modes.
mod driver;
mod spec;
mod steps;

macro_rules! examples {
    ($mode:ident, $server:literal, $($case:ident),+ $(,)?) => {
        mod $mode {
            use super::{spec, steps::Steps};
            use foundation_core::valtron::valtron_test;
            $(
                #[valtron_test]
                async fn $case() {
                    spec::$case(&mut Steps::start($server, false).await);
                }
            )+
            #[valtron_test]
            async fn back() {
                spec::back(&mut Steps::start($server, true).await);
            }
        }
    }
}
macro_rules! both {
    ($($case:ident),+ $(,)?) => {
        examples!(local,false,$($case),+);
        examples!(in_process_server,true,$($case),+);
    }
}
both!(
    pane,
    divider,
    keyboard_focus,
    gutters,
    heading_inset,
    fixed_header,
    collapse,
    hidden_search,
    hidden_row,
    restore_query,
    compact
);
