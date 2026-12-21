//! Register each scenario with a fresh, thread-bound desktop fixture.

use super::{infra::SimulatedBadge, spec::BadgeSpec};
use foundation_core::valtron::{block_on_future_scoped, valtron_test};

macro_rules! register_delivery_modes {
    ($preview:literal; $($scenario:ident),+ $(,)?) => {
        mod desktop_local {
            use super::*;

            $(register_case!($scenario, false, $preview);)+
        }

        mod desktop_in_process_server {
            use super::*;

            $(register_case!($scenario, true, $preview);)+
        }
    };
}

macro_rules! register_case {
    ($scenario:ident, $server:literal, $preview:literal) => {
        #[valtron_test]
        fn $scenario() {
            // Drive the future on the thread that owns the simulated window.
            block_on_future_scoped(async {
                let mut fixture = SimulatedBadge::<$server>::setup($preview).await;
                BadgeSpec::new(fixture.driver()).$scenario().await;
            });
        }
    };
}

mod application_preview {
    use super::*;
    // Application preview only. These actions do not belong in the Kit gallery.
    register_delivery_modes!(true;
       document_keeps_its_text_and_pin_status,
       inbox_starts_with_three_unread_messages,
       enter_caps_the_display_and_names_the_exact_count,
       enter_keeps_focus_on_inbox,
       clicking_inbox_reduces_the_unread_count,
       activating_inbox_preserves_the_exact_count_above_the_limit,
       reset_restores_three_unread_messages,
       clearing_inbox_hides_only_the_unread_count,
       activating_a_clear_inbox_restores_the_unread_count,
    );
}

register_delivery_modes!(false;
    opening_size_marks_only_medium,
    page_description_explains_the_unread_indicator,
    gallery_matches_the_reference,
    dot_stays_numberless,
    gallery_excludes_application_controls,
    icon_badges_compare_three_and_the_limit,
    portrait_badges_compare_three_and_the_limit,
    color_examples_show_a_count_and_a_numberless_dot,
    status_icons_show_verified_and_favorite,
    nested_examples_keep_each_indicator_and_description,
    extra_small_becomes_selected,
    small_becomes_selected,
    large_becomes_selected,
    medium_becomes_selected_again,
);
