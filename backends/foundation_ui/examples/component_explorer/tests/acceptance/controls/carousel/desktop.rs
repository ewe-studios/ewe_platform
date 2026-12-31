//! Register each shared example in both delivery modes.
use super::{dsl::Steps, infra::drivers::desktop::Desktop};
use foundation_core::valtron::valtron_test;

macro_rules! register {
    ($mode:ident, $server:literal, $($case:ident),+) => {
        mod $mode {
            use super::*;
            $(
                #[valtron_test]
                async fn $case() {
                    Steps::new(Desktop::open($server).await).$case();
                }
            )+
        }
    };
}

macro_rules! cases {
    ($($name:ident),+) => {
        register!(desktop_local, false, $($name),+);
        register!(desktop_in_process_server, true, $($name),+);
    };
}

cases!(
    opening,
    copy,
    right,
    left,
    third,
    forward,
    back,
    row_next,
    down,
    up,
    vertical_next,
    vertical_previous,
    wrap_next,
    wrap_previous,
    last,
    first,
    row_end,
    row_back,
    ignore_right,
    ignore_down,
    home,
    end,
    page_one,
    page_two,
    controlled_right,
    controlled_previous,
    long_drag,
    short_drag,
    previous_arrow,
    bounded,
    vertical_upper_bound,
    vertical_lower_bound,
    vertical_home,
    vertical_up_from_end,
    multiple_end,
    multiple_right_bound,
    multiple_left,
    pointer_then_left,
    space_on_next,
    repeat_page,
    hover_forward,
    cross_axis,
    pass_scroll,
    keep_scroll,
    cancel_scroll,
    wheel_pair,
    vertical_wheel_next,
    vertical_wheel_previous,
    horizontal_wheel_next,
    horizontal_wheel_previous,
    horizontal_wheel_cross_axis_ignored,
    horizontal_wheel_diagonal_cross_axis_ignored,
    vertical_wheel_cross_axis_ignored,
    vertical_wheel_boundary_passes_scroll,
    drag_below_threshold,
    drag_wrap_previous,
    drag_wrap_next,
    repeat_last,
    controlled_drag,
    reduced_motion,
    reopen_large,
    independent_vertical,
    size_xsmall,
    size_small,
    size_large,
    size_medium
);
