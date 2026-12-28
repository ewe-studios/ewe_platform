//! Register one fresh desktop per test.
use super::{driver::Desktop, spec, steps::Steps};
use foundation_core::valtron::valtron_test;
macro_rules! register {
 ($mode:ident,$server:literal,$($case:ident),+)=> {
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
    ($mode:ident,$server:literal) => {
        register!(
            $mode,
            $server,
            open_menu,
            open_edit,
            copy,
            cut,
            paste,
            handle_click,
            custom_subtitle,
            disabled,
            link_destinations,
            destructive_order,
            first_region,
            open_settings,
            open_more,
            open_even_more,
            open_deepest,
            choose_leaf,
            second_region,
            open_long,
            open_short,
            headings,
            third_region,
            first_about,
            enable_checks,
            move_checks,
            clear_checks,
            disabled_delete,
            last_branch,
            read_short,
            rename,
            rename_action,
            shortcut,
            exact_title,
            shared_check,
            custom_check,
            clear_shortcut,
            last_duplicate
        );
    };
}
examples!(desktop_local, false);
examples!(desktop_in_process_server, true);
