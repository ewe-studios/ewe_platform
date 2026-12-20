//! Exercise Rating pointer and keyboard input in each simulated delivery mode.

mod driver;
mod dsl;
mod protocol;
mod spec;

use foundation_core::valtron::{block_on_future_scoped, valtron_test};

use self::{driver::DesktopRating, spec::RatingNavigationSpec};

macro_rules! register_case {
    ($scenario:ident, $server:literal) => {
        #[valtron_test]
        fn $scenario() {
            block_on_future_scoped(async {
                let mut driver = DesktopRating::open($server).await;
                RatingNavigationSpec::new(&mut driver).$scenario().await;
            });
        }
    };
}

macro_rules! register_delivery_modes {
    ($($scenario:ident),+ $(,)?) => {
        mod desktop_local {
            use super::*;

            $(register_case!($scenario, false);)+
        }

        mod desktop_in_process_server {
            use super::*;

            $(register_case!($scenario, true);)+
        }
    };
}

register_delivery_modes!(
    clicking_the_editable_fifth_star_selects_five,
    the_locked_fifth_star_refuses_focus,
    clicking_the_locked_fifth_star_preserves_two,
    right_moves_focus_from_the_fourth_to_the_fifth_star,
    enter_on_the_filled_fifth_star_leaves_four_after_right,
    enter_on_the_fifth_star_selects_five,
);
