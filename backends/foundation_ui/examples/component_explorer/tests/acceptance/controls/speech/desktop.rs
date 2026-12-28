//! Register each Speech acceptance scenario in both desktop delivery modes.

use super::{infra::SimulatedSpeech, spec::SpeechSpec};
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
                let mut fixture = SimulatedSpeech::<$server>::setup().await;
                SpeechSpec::new(fixture.driver()).$scenario().await;
            });
        }
    };
}

register_delivery_modes!(
    open_speech,
    start_dictation,
    continue_listening,
    stop_listening,
    stop_before_words,
    unavailable_system,
    microphone_semantics,
    microphone_keyboard_access,
    headings,
    partial_result,
    final_transcript,
);
