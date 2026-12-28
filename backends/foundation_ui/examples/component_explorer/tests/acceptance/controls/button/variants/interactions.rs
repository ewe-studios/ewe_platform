//! Register the Button cases in both delivery modes.
mod steps;
use crate::simulated_button_variants::DesktopButtonVariants as Desktop;
use foundation_core::valtron::valtron_test;
macro_rules! run_gallery {
    ($mode:ident, $server:literal, $($case:ident),+) => {
        mod $mode {
            use super::*;
            $(
                #[valtron_test]
                async fn $case() {
                    let mut desktop = Desktop::review($server, 1320.).await;
                    super::steps::$case(&mut desktop);
                }
            )+
        }
    };
}
macro_rules! both {
    ($($case:ident),+) => {
        run_gallery!(local, false, $($case),+);
        run_gallery!(signed_server, true, $($case),+);
    };
}
both!(
    alternate_theme,
    press_shadow,
    keyboard_selection,
    disable_during_loading,
    heart,
    outline_colors,
    reference_rows,
    toolbar,
    loading,
    disabled,
    selected_and_shadow,
    compact,
    single,
    multiple,
    caret,
    groups,
    icon_row,
    custom_color,
    custom_row_geometry,
    custom_pointer_states,
    custom_disabled_fill,
    custom_loading_fill,
    sizes
);
