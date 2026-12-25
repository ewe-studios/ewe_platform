//! Register each Textarea acceptance scenario in both desktop delivery modes.

use super::{infra::SimulatedTextarea, spec::TextareaSpec};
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
                let mut fixture = SimulatedTextarea::<$server>::setup().await;
                TextareaSpec::new(fixture.driver()).$scenario().await;
            });
        }
    };
}

register_delivery_modes!(
    open,
    insert_and_replace,
    no_wrap_and_auto_grow,
    spell_check_suggestion,
    chat_enter_and_trim,
    composer_paste_text_fallback,
    tokens_workflow_save_restore_send_readonly_disabled,
    size_menu_and_prompts,
    headings_and_descriptions,
);
