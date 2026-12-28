//! Register each Questionnaire acceptance scenario in both desktop delivery modes.

use super::{infra::SimulatedQuestionnaire, spec::QuestionnaireSpec};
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
                let mut fixture = SimulatedQuestionnaire::<$server>::setup().await;
                QuestionnaireSpec::new(fixture.driver()).$scenario().await;
            });
        }
    };
}

register_delivery_modes!(
    open_questionnaire,
    choose_question_prompts,
    internal_and_external_validation,
    reset_complete_flow,
    press_b,
    choose_cloud,
    dialog_and_custom_choice,
    read_descriptions,
    resize_keeps_tools_and_draft,
);
