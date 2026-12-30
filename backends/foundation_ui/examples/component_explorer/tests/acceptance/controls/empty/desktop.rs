//! Register each `Empty` acceptance scenario in both desktop delivery modes.

use super::{infra::SimulatedEmpty, spec::EmptySpec};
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
                let mut fixture = SimulatedEmpty::<$server>::setup().await;
                EmptySpec::new(fixture.driver()).$scenario().await;
            });
        }
    };
}

register_delivery_modes!(
    open_empty,
    create_project,
    reset_example,
    import_sample,
    upload_files,
    refresh,
    leave_message,
    invite_members,
    archive,
    clear_search,
    search_pages,
    constrained_layout,
    headings,
    initial_search,
    clear_field,
    mixed_case,
    add_file,
    dismiss_file,
);
