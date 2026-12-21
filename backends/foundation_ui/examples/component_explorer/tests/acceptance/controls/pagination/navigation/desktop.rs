//! Register each scenario with a fresh, thread-bound desktop fixture.

use super::{infra::SimulatedPagination, spec::PaginationNavigationSpec};
use foundation_core::valtron::{block_on_future_scoped, valtron_test};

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

macro_rules! register_case {
    ($scenario:ident, $server:literal) => {
        #[valtron_test]
        fn $scenario() {
            block_on_future_scoped(async {
                let mut fixture = SimulatedPagination::<$server>::setup().await;
                PaginationNavigationSpec::new(fixture.driver())
                    .$scenario()
                    .await;
            });
        }
    };
}

register_delivery_modes!(
    clicking_next_shows_page_two,
    locked_next_refuses_focus,
    enter_on_next_shows_page_three,
);
