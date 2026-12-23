//! Register each `AppMenuBar` acceptance test in both Local and in-process Server modes.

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
            escape_dismisses_edit_without_action,
            move_right_switches_open_menu_without_action,
            appearance_change_preserves_selected_language,
            open_from_application_menu_displays_components,
            open_website_from_help_menu_displays_components,
            primary_open_shortcut_displays_components,
            menu_groups_and_disabled_documentation,
            styled_active_edit_and_idle_application,
        );
    };
}

examples!(desktop_local, false);
examples!(desktop_in_process_server, true);
