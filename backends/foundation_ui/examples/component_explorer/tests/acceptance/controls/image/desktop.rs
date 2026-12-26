//! Register each scenario with a fresh, thread-bound desktop fixture.

use super::{infra::SimulatedImage, spec::ImageSpec};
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
                let mut fixture = SimulatedImage::<$server>::setup().await;
                ImageSpec::new(fixture.driver()).$scenario().await;
            });
        }
    };
}

register_delivery_modes!(
    filtering_components_keeps_the_image_card_and_hides_button,
    gallery_preview_displays_the_remote_svg_asset,
    wide_detail_explains_the_remote_svg_example,
    narrow_detail_explains_the_remote_svg_example,
    pointer_open_displays_the_remote_svg_example,
    back_restores_search_focus_and_the_preview_asset,
);
