//! Give each example a fresh local and server session.

use super::{driver::Accordion, dsl::Steps};
use foundation_core::valtron::{block_on_future_scoped, valtron_test};

macro_rules! route {
    ($module:ident,$server:literal,$($case:ident),+ $(,)?)=>{
        mod $module {
            use super::*;
            $(
                #[valtron_test]
                fn $case(){
                    block_on_future_scoped(async {
                        Steps(Accordion::open($server).await).$case().await;
                    });
                }
            )+
        }
    };
}
macro_rules! both {
    ($($cases:tt)*)=>{
        route!(desktop_local,false,$($cases)*);
        route!(desktop_in_process_server,true,$($cases)*);
    };
}
both!(
    open_accordion,
    reverse_disclosure_in_motion,
    expand_content,
    activate_switch,
    select_checkbox,
    multiple_animation,
    close_animation,
    disabled_item,
    privacy,
    disable_both,
    blocked_content,
    enable_icons,
    border,
    options,
    collapse,
    enter,
    space,
    tab,
    custom_icons,
    new_tag_outline,
    custom_frame_tint,
    answer_inset_with_icons,
    help,
    multiple_privacy,
    blocked_help,
    choose_xsmall_with_keyboard,
    xsmall,
    small,
    medium,
    large,
    page_description,
    page_description_position,
    headings,
    disable_icons,
    read_accessibility,
    read_content,
    read_animation,
    read_account,
);
