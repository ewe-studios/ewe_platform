//! Register each scenario in both delivery modes.
use super::{driver::Desktop, spec, steps::Steps};
use foundation_core::valtron::valtron_test;
macro_rules! register{
    ($mode:ident,$server:literal,[$($measured:ident),+],$($case:ident),+)=>{mod $mode{
        use super::*;
        $(#[valtron_test] async fn $measured(){spec::$measured(Steps::new(Desktop::measured_gallery($server).await));})+
        $(#[valtron_test] async fn $case(){spec::$case(Steps::new(Desktop::gallery($server).await));})+
    }};
}
macro_rules! gallery {
    ($mode:ident,$server:literal) => {
        register!(
            $mode,
            $server,
            [open_command, smile, open_menu],
            suggestions,
            confirm_smile,
            calculator,
            confirm_menu,
            dismiss_menu,
            next_action,
            replace_result,
            reach_globe,
            variable_rows,
            tesla,
            hk,
            no_match,
            headings,
            disabled_enter,
            checked_command,
            quick_entries,
            scroll_groups,
            popular,
            confirm_tesla,
            popular_amounts,
            empty_menu_query,
            moutai_code,
            moutai_company,
            wuliangye_code,
            wuliangye_company,
            shared_suffix,
            confirm_calendar,
            cancel_lookup,
            hong_kong_suffix,
            company_by_name,
            confirm_sole_result,
            settings_shortcuts,
            navigation_shortcuts,
            action_shortcuts,
            erase_query,
            delete_action,
            cancel_focused,
            close_pending,
            delayed_lookup
        );
    };
}
gallery!(desktop_local, false);
gallery!(desktop_in_process_server, true);
