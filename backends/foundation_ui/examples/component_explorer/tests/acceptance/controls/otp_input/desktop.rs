//! Register each `OtpInput` acceptance scenario in both desktop delivery modes.

use super::{infra::SimulatedOtpInput, spec::OtpInputSpec};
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
                let mut fixture = SimulatedOtpInput::<$server>::setup().await;
                OtpInputSpec::new(fixture.driver()).$scenario().await;
            });
        }
    };
}

register_delivery_modes!(
    opening_and_initial_values,
    leading_zero_backspace_mask_and_reveal,
    grouping_and_disabled,
    full_width_paste_letter_and_sizes,
    headings_and_descriptions,
);
