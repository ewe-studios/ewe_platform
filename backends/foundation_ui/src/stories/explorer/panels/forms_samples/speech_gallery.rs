//! Render the two Kit Speech sections with custom and system recognizers.

use super::{action, sample_actions::with_class, ActionResult, Document, Html, Site};
use crate::{
    components::{overlays::Notification, Button, SpeechInput},
    shared::speech::{SpeechDictationState, SpeechPhase, SPEECH_SCRIPT_WORD_SAMPLES},
};
use foundation_ui_runtime::action::Interaction;

#[derive(Debug, Default)]
pub(super) struct Gallery {
    custom: SpeechDictationState,
    system: SpeechDictationState,
    system_available: bool,
    hold_final_delivery: bool,
}

impl Gallery {
    pub(super) fn reset(&mut self) {
        *self = Self::default();
    }

    pub(super) fn owns<T>(site: Site, document: &Document, event: &Interaction<T>) -> bool {
        let owns = |name: &str| site.owns(document, name, event);
        [
            "speech-custom-input",
            "speech-custom-mic",
            "speech-custom-tick",
            "speech-system-input",
            "speech-system-mic",
            "speech-system-tick",
        ]
        .into_iter()
        .any(owns)
    }

    pub(super) fn render<const SERVER: bool>(&self, site: Site) -> Html {
        let act = action::<SERVER>();
        let mut custom_builder = SpeechInput::new(
            "speech-custom",
            "Custom recognizer draft",
            act.clone(),
            act.clone(),
        );
        if SERVER {
            custom_builder = custom_builder.with_action_state();
        }
        let custom_field = custom_builder.render(&self.custom, true);

        if matches!(site, Site::Preview) {
            return custom_field;
        }

        let mut system_builder = SpeechInput::new(
            "speech-system",
            "System recognizer draft",
            act.clone(),
            act.clone(),
        );
        if SERVER {
            system_builder = system_builder.with_action_state();
        }
        let system_field = system_builder.render(&self.system, self.system_available);

        let tick = (self.custom.phase() == SpeechPhase::Listening).then(|| {
            let mut btn = Button::new("speech-custom-tick", "Advance audio", act)
                .with_value("tick")
                .with_utility_classes("progress-step");
            if SERVER {
                btn = btn.with_action_state();
            }
            let btn = btn.render(true);
            foundation_ui_runtime::html! {
                <Stack id="speech-custom-timer" class="progress-interval-ms-300 kit-combo-commands">
                    {btn}
                </Stack>
            }
        });

        let error_notice = self
            .custom
            .error_message()
            .or_else(|| self.system.error_message())
            .map(|msg| {
                let mut notes = Notification::new("speech-error-list");
                notes.push("speech-error-notice", msg.to_owned());
                with_class(notes.render(), "speech-error-banner")
            });

        let sec1 = section(
            "speech-custom-section",
            "With a custom recognizer",
            "A recognizer defined in this story types a scripted sentence while it receives audio.",
            foundation_ui_runtime::html! {
                <Stack class="speech-center-col" align="center" spacing="8">
                    {custom_field}
                    {tick}
                </Stack>
            },
        );
        let sec2 = section(
            "speech-system-section",
            "System recognizer",
            "Recognizes speech on macOS and Windows. Elsewhere, and in an app without the required usage descriptions, the button is disabled.",
            foundation_ui_runtime::html! {
                <Stack class="speech-center-col" align="center" spacing="8">
                    {system_field}
                </Stack>
            },
        );

        foundation_ui_runtime::html! {
            <Stack id="speech-gallery" spacing="36" class="speech-page">
                {error_notice}
                {sec1}
                {sec2}
            </Stack>
        }
    }
}

fn section(id: &str, heading: &str, description: &str, content: Html) -> Html {
    let heading_id = format!("{id}-heading");
    let desc_id = format!("{id}-description");
    let frame_id = format!("{id}-frame");
    let heading = heading.to_owned();
    let description = description.to_owned();
    foundation_ui_runtime::html! {
        <Stack class="kit-combo-section" spacing="0">
            <Text id={heading_id} class="kit-combo-heading">{heading}</Text>
            <Text id={desc_id} class="kit-combo-description">{description}</Text>
            <Stack id={frame_id} class="kit-combo-frame" align="center">
                {content}
            </Stack>
        </Stack>
    }
}

enum SpeechHit {
    CustomInput,
    SystemInput,
    CustomTick,
    CustomMic,
    SystemMic,
}

pub(super) fn interact<const SERVER: bool, T>(
    ctx: &foundation_ui_runtime::action::Context,
    document: &mut Document,
    site: Site,
    event: &Interaction<T>,
) -> ActionResult {
    let owns = |name: &str| site.owns(document, name, event);
    let hit = if owns("speech-custom-input") {
        Some(SpeechHit::CustomInput)
    } else if owns("speech-system-input") {
        Some(SpeechHit::SystemInput)
    } else if owns("speech-custom-tick") {
        Some(SpeechHit::CustomTick)
    } else if owns("speech-custom-mic") {
        Some(SpeechHit::CustomMic)
    } else if owns("speech-system-mic") {
        Some(SpeechHit::SystemMic)
    } else {
        None
    };

    let Some(hit) = hit else {
        return Ok(());
    };

    let value = event.input_value.as_str();
    let gallery = &mut document.panel_state.forms_samples.speech_gallery;
    let should_replace = match hit {
        SpeechHit::CustomInput => {
            gallery.custom.set_draft(value);
            false
        }
        SpeechHit::SystemInput => {
            gallery.system.set_draft(value);
            false
        }
        SpeechHit::CustomTick => {
            if value == "tick" && gallery.custom.phase() == SpeechPhase::Listening {
                gallery.custom.feed_scripted(SPEECH_SCRIPT_WORD_SAMPLES);
                true
            } else {
                false
            }
        }
        SpeechHit::CustomMic => {
            apply_custom_mic(&mut gallery.custom, &mut gallery.hold_final_delivery, value);
            true
        }
        SpeechHit::SystemMic => {
            if let Some(avail) = value.strip_prefix("available:") {
                gallery.system_available = avail == "true";
                true
            } else if gallery.system_available {
                apply_system_mic(&mut gallery.system, value);
                true
            } else {
                false
            }
        }
    };

    if should_replace {
        return site.replace::<SERVER>(ctx, document, "Speech");
    }
    Ok(())
}

fn apply_custom_mic(state: &mut SpeechDictationState, hold_final_delivery: &mut bool, value: &str) {
    match value {
        "start" => {
            let _ = state.start();
        }
        "stop" => {
            if *hold_final_delivery {
                state.request_stop();
            } else {
                state.stop_and_commit_partial();
            }
        }
        "cancel" => {
            state.cancel();
        }
        _ => {
            if let Some(samples) = value.strip_prefix("samples:") {
                if let Ok(count) = samples.parse::<usize>() {
                    state.feed_scripted(count);
                }
            } else if let Some(reason) = value.strip_prefix("error:") {
                state.fail(reason);
            } else if let Some(hold) = value.strip_prefix("hold:") {
                *hold_final_delivery = hold == "true";
            } else if let Some(final_text) = value.strip_prefix("finish:") {
                state.set_partial(final_text.to_owned());
                state.stop_and_commit_partial();
            }
        }
    }
}

fn apply_system_mic(state: &mut SpeechDictationState, value: &str) {
    match value {
        "start" => {
            let _ = state.start();
        }
        "stop" => {
            state.stop_and_commit_partial();
        }
        "cancel" => {
            state.cancel();
        }
        _ => {
            if let Some(partial) = value.strip_prefix("partial:") {
                state.set_partial(partial);
            } else if let Some(reason) = value.strip_prefix("error:") {
                state.fail(reason);
            }
        }
    }
}
