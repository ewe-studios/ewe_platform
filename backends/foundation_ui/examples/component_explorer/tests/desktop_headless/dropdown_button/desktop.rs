//! Run all examples in the two gallery modes.
use super::{driver::Desktop, spec, steps::Steps};
use foundation_core::valtron::valtron_test;
macro_rules! examples {
    ($mode:ident, $server:literal, $($name:ident),+ $(,)?) => {
        mod $mode {
            use super::*;
            $(
                #[valtron_test]
                async fn $name() {
                    spec::$name(Steps::new(Desktop::gallery($server).await));
                }
            )+
        }
    };
}
macro_rules! gallery {
    ($mode:ident, $server:literal) => {
        examples!(
            $mode,
            $server,
            open_dropdown_button,
            export_view,
            export_all,
            download_report,
            save_document,
            save_new,
            save_template,
            open_latest,
            open_report,
            open_watchlist,
            disabled_export,
            loading_save,
            default_options,
            disable_shadow,
            shadow_disabled,
            shadow_restored,
            page_descriptions,
            split_faces,
            loading_menu,
            save_tooltip,
            export_menu,
            cancel_recent,
            large_size,
            selected_faces,
            compact_faces,
            disabled_save,
            dismiss_export,
            alternate_export,
            matching_entry,
            only_export_arrow,
            keyboard_focus,
            enter_export,
            enter_report,
            recent_hover,
            selected_escape,
        );
    };
}
gallery!(desktop_local, false);
gallery!(desktop_in_process_server, true);
