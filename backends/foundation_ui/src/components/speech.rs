//! Named controls and visual indicators for application speech dictation.

use alloc::{
    borrow::{Cow, ToOwned},
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};

use foundation_ui_traits::{
    Html, HtmlText,
    drawing::{Drawing, DrawingCommand, DrawingFit, DrawingMark},
};

use crate::shared::speech::{SpeechDictationState, SpeechPhase, SpeechState};

use super::{
    Button, TextInput,
    overlays::{Spinner, SpinnerSize, Tooltip},
};

/// Default alpha mask for opaque drawing marks tinted by `drawing-color`.
const OPAQUE_ALPHA_MASK: u32 = 0xFF;

/// Default alpha mask for liquid waveform fill tinted by `drawing-color`.
const LIQUID_ALPHA_MASK: u32 = 0xAA;

/// Bar amplitude weights matching the GPUI Kit speech indicator curve.
const INDICATOR_WEIGHTS: [f32; 4] = [0.65, 1.0, 0.85, 0.55];
/// Default microphone asset path bundled in explorer media.
pub const SPEECH_MIC_ICON: &str = "/explorer-media/mic.svg";

/// Default stop square asset path bundled in explorer media.
pub const SPEECH_STOP_ICON: &str = "/explorer-media/square.svg";

/// A speech input whose application owns its recognizer and accepted text.
#[derive(Clone, Debug)]
pub struct Speech {
    name: Cow<'static, str>,
    label: HtmlText,
    start: Button,
    cancel: Button,
}

impl Speech {
    /// Name the input and its independent start and cancellation actions.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        start_action: impl Into<Cow<'static, str>>,
        cancel_action: impl Into<Cow<'static, str>>,
    ) -> Self {
        let name = name.into();
        let start = Button::new(format!("{name}-start"), "Start recognition", start_action)
            .with_value("start");
        let cancel = Button::new(
            format!("{name}-cancel"),
            "Cancel recognition",
            cancel_action,
        )
        .with_value("cancel");
        Self {
            name,
            label: label.into(),
            start,
            cancel,
        }
    }

    /// Enable only the action that applies to the current attempt.
    #[must_use]
    pub fn render(&self, state: &SpeechState, enabled: bool) -> Html {
        let mut group = Html::view_element(
            "Stack",
            vec![
                ("id".into(), self.name.clone().into()),
                ("a11y_label".into(), self.label.clone()),
            ],
            false,
        );
        group
            .children
            .push(self.start.render(enabled && !state.listening()));
        group
            .children
            .push(self.cancel.render(enabled && state.listening()));
        if let Some(transcript) = state.transcript() {
            let mut result = Html::view_element(
                "Text",
                vec![("id".into(), format!("{}-transcript", self.name).into())],
                false,
            );
            let mut value = Html::new();
            value.text = Some(transcript.to_owned().into());
            result.children.push(value);
            group.children.push(result);
        }
        group
    }
}

/// Visual mode for a speech waveform display.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SpeechWaveformKind {
    /// Compact 48 by 12 bar waveform shown inside the trailing field area.
    #[default]
    Compact,
    /// Full-width 24-pixel liquid waveform shown below the input while listening.
    Liquid,
}

/// Renders animated audio levels as compact bars or a full-width liquid wave.
#[derive(Clone, Debug)]
pub struct SpeechWaveform {
    name: Cow<'static, str>,
    kind: SpeechWaveformKind,
    color: Option<u32>,
    utility_classes: Option<Cow<'static, str>>,
}

impl SpeechWaveform {
    /// Name the waveform node and select its compact or liquid layout.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, kind: SpeechWaveformKind) -> Self {
        Self {
            name: name.into(),
            kind,
            color: None,
            utility_classes: None,
        }
    }

    /// Set an explicit RGBA color instead of using the theme `drawing-color` token.
    #[must_use]
    pub const fn with_color(mut self, rgba: u32) -> Self {
        self.color = Some(rgba);
        self
    }

    /// Apply caller-owned utility classes to the waveform container.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = Some(classes.into());
        self
    }

    /// Render the waveform for the supplied normalized audio levels.
    #[expect(
        clippy::cast_precision_loss,
        reason = "Waveform bar and column counts are at most twenty and fit within f32"
    )]
    #[must_use]
    pub fn render(&self, levels: &[f32]) -> Html {
        let mut marks = Vec::new();
        match self.kind {
            SpeechWaveformKind::Compact => {
                let bars = 8usize;
                let color = self.color.unwrap_or(OPAQUE_ALPHA_MASK);
                for index in 0..bars {
                    let level = level_at(levels, index, bars);
                    let height = (level * 0.85).clamp(0.2, 0.95);
                    let top = (1.0 - height) * 0.5;
                    let left = (index as f32) / (bars as f32) + 0.025;
                    let right = left + 0.07;
                    marks.push(rect_mark(
                        format!("bar-{index}"),
                        left,
                        top,
                        right,
                        top + height,
                        color,
                    ));
                }
            }
            SpeechWaveformKind::Liquid => {
                let cols = 20usize;
                let color = self.color.unwrap_or(LIQUID_ALPHA_MASK);
                let mut commands = Vec::with_capacity(cols * 2 + 4);
                commands.push(DrawingCommand::Move([0.0, 0.5]));
                for index in 0..=cols {
                    let t = (index as f32) / (cols as f32);
                    let level = level_at(levels, index, cols + 1);
                    let y = (0.5 - level * 0.42).clamp(0.06, 0.48);
                    commands.push(DrawingCommand::Line([t, y]));
                }
                for index in (0..=cols).rev() {
                    let t = (index as f32) / (cols as f32);
                    let level = level_at(levels, index, cols + 1);
                    let y = (0.5 + level * 0.42).clamp(0.52, 0.94);
                    commands.push(DrawingCommand::Line([t, y]));
                }
                commands.push(DrawingCommand::Close);
                marks.push(DrawingMark {
                    name: String::from("liquid-wave"),
                    commands,
                    color,
                    stroke_width: 0.0,
                });
            }
        }
        let (default_class, width, height) = match self.kind {
            SpeechWaveformKind::Compact => ("speech-waveform-compact", "48", "12"),
            SpeechWaveformKind::Liquid => ("speech-waveform-liquid", "100%", "24"),
        };
        let classes = match &self.utility_classes {
            Some(extra) if !extra.is_empty() => format!("{default_class} {extra}"),
            _ => String::from(default_class),
        };
        let mut drawing = render_drawing(self.name.to_string(), classes, width, height, marks);
        drawing
            .attributes
            .push(("a11y_label".into(), "Audio waveform".into()));
        drawing
    }
}

fn render_drawing(
    name: String,
    classes: String,
    width: &str,
    height: &str,
    marks: Vec<DrawingMark>,
) -> Html {
    let drawing = Drawing {
        fit: DrawingFit::Stretch,
        marks,
    };
    Html::view_element(
        "DrawingSurface",
        vec![
            ("id".into(), name.into()),
            ("class".into(), classes.into()),
            ("width".into(), String::from(width).into()),
            ("height".into(), String::from(height).into()),
            ("drawing".into(), drawing.to_attribute().into()),
        ],
        false,
    )
}

#[expect(
    clippy::cast_precision_loss,
    reason = "Sample indexing over short level history fits within f32"
)]
fn level_at(levels: &[f32], index: usize, count: usize) -> f32 {
    if levels.is_empty() {
        let phase = ((index * 3 + 1) % 5) as f32;
        return 0.25 + phase * 0.14;
    }
    let mapped = (index * levels.len()) / count.max(1);
    levels.get(mapped).copied().unwrap_or(0.35).clamp(0.15, 1.0)
}

fn rect_mark(
    name: String,
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
    color: u32,
) -> DrawingMark {
    DrawingMark {
        name,
        commands: vec![
            DrawingCommand::Move([left, top]),
            DrawingCommand::Line([right, top]),
            DrawingCommand::Line([right, bottom]),
            DrawingCommand::Line([left, bottom]),
            DrawingCommand::Close,
        ],
        color,
        stroke_width: 0.0,
    }
}

/// Capturing indicator showing level bars, a stop square, or a stopping spinner.
#[derive(Clone, Debug)]
pub struct SpeechIndicator {
    name: Cow<'static, str>,
    mic_icon: Cow<'static, str>,
    stop_icon: Cow<'static, str>,
    color: Option<u32>,
}

impl SpeechIndicator {
    /// Name the indicator node.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>) -> Self {
        Self {
            name: name.into(),
            mic_icon: Cow::Borrowed(SPEECH_MIC_ICON),
            stop_icon: Cow::Borrowed(SPEECH_STOP_ICON),
            color: None,
        }
    }

    /// Set an explicit RGBA color for active level bars instead of `drawing-color`.
    #[must_use]
    pub const fn with_color(mut self, rgba: u32) -> Self {
        self.color = Some(rgba);
        self
    }

    /// Render the indicator for the supplied capture phase and audio levels.
    #[expect(
        clippy::cast_precision_loss,
        reason = "Indicator bar count is four and fits within f32"
    )]
    #[must_use]
    pub fn render(&self, phase: SpeechPhase, levels: &[f32], enabled: bool) -> Html {
        match phase {
            SpeechPhase::Idle => {
                let class = if enabled {
                    "speech-mic-icon icon-tint"
                } else {
                    "speech-mic-icon speech-mic-icon-disabled icon-tint"
                };
                Button::icon_asset(
                    format!("{}-mic", self.name),
                    self.mic_icon.clone(),
                    12,
                    class,
                )
            }
            SpeechPhase::Listening => {
                let bars_count = INDICATOR_WEIGHTS.len();
                let mut bars = Vec::with_capacity(bars_count);
                let color = self.color.unwrap_or(OPAQUE_ALPHA_MASK);
                for (index, weight) in INDICATOR_WEIGHTS.into_iter().enumerate() {
                    let level = level_at(levels, index, bars_count);
                    let height = (level * weight * 0.85).clamp(0.22, 0.92);
                    let top = (1.0 - height) * 0.5;
                    let left = 0.08 + (index as f32) * 0.225;
                    bars.push(rect_mark(
                        format!("ind-{index}"),
                        left,
                        top,
                        left + 0.125,
                        top + height,
                        color,
                    ));
                }
                let active = render_drawing(
                    format!("{}-bars", self.name),
                    String::from("speech-stop-bars"),
                    "20",
                    "20",
                    bars,
                );
                let square = Button::icon_asset(
                    format!("{}-square", self.name),
                    self.stop_icon.clone(),
                    12,
                    "speech-stop-square icon-tint",
                );
                let mut stack = Html::view_element(
                    "Stack",
                    vec![
                        ("id".into(), self.name.clone().into()),
                        ("class".into(), "speech-indicator".into()),
                    ],
                    false,
                );
                stack.children.extend([active, square]);
                stack
            }
            SpeechPhase::Stopping => Spinner::new(format!("{}-spinner", self.name), "Stopping")
                .with_size(SpinnerSize::XSmall)
                .with_color_class("speech-spinner")
                .render(),
        }
    }
}

/// Accessible labels for the speech button states.
#[derive(Clone, Debug)]
pub struct SpeechButtonLabels {
    /// Accessible label when idle and enabled.
    pub dictate: HtmlText,
    /// Accessible label when listening.
    pub stop: HtmlText,
    /// Accessible label while waiting for the final transcript.
    pub stopping: HtmlText,
    /// Accessible label when speech recognition is unavailable.
    pub unavailable: HtmlText,
}

impl Default for SpeechButtonLabels {
    fn default() -> Self {
        Self {
            dictate: "Dictate".into(),
            stop: "Stop dictation".into(),
            stopping: "Stopping dictation".into(),
            unavailable: "Dictation unavailable".into(),
        }
    }
}

/// Microphone and stop action button positioned inside a speech field.
#[derive(Clone, Debug)]
pub struct SpeechButton {
    name: Cow<'static, str>,
    action: Cow<'static, str>,
    labels: SpeechButtonLabels,
    attach_state: bool,
    utility_classes: Option<Cow<'static, str>>,
}

impl SpeechButton {
    /// Name the button and bind its tap action.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, action: impl Into<Cow<'static, str>>) -> Self {
        Self {
            name: name.into(),
            action: action.into(),
            labels: SpeechButtonLabels::default(),
            attach_state: false,
            utility_classes: None,
        }
    }

    /// Override the accessible labels for idle, listening, stopping, and unavailable states.
    #[must_use]
    pub fn with_labels(mut self, labels: SpeechButtonLabels) -> Self {
        self.labels = labels;
        self
    }

    /// Attach signed view state to taps on this button.
    #[must_use]
    pub const fn with_action_state(mut self) -> Self {
        self.attach_state = true;
        self
    }

    /// Append caller-owned utility classes.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = Some(classes.into());
        self
    }

    /// Render the speech button for the supplied phase and availability.
    #[must_use]
    pub fn render(&self, phase: SpeechPhase, levels: &[f32], enabled: bool) -> Html {
        let (label, value, active, state_class) = match (enabled, phase) {
            (false, _) => (
                self.labels.unavailable.clone(),
                "unavailable",
                false,
                "speech-mic-btn speech-mic-btn-disabled",
            ),
            (true, SpeechPhase::Idle) => {
                (self.labels.dictate.clone(), "start", true, "speech-mic-btn")
            }
            (true, SpeechPhase::Listening) => (
                self.labels.stop.clone(),
                "stop",
                true,
                "speech-mic-btn speech-stop-button",
            ),
            (true, SpeechPhase::Stopping) => (
                self.labels.stopping.clone(),
                "stopping",
                false,
                "speech-mic-btn speech-stopping-button",
            ),
        };
        let classes = match &self.utility_classes {
            Some(extra) if !extra.is_empty() => format!("{state_class} {extra}"),
            _ => String::from(state_class),
        };
        let tooltip_label = label.clone();
        let mut button = Button::new(self.name.clone(), label, self.action.clone())
            .with_value(value)
            .with_utility_classes(classes);
        if self.attach_state {
            button = button.with_action_state();
        }
        let indicator =
            SpeechIndicator::new(format!("{}-indicator", self.name)).render(phase, levels, enabled);
        let rendered = button.render_with_content(indicator, active);
        // Use a dedicated tooltip anchor so the stop button keeps its own hover listener.
        let mut anchor = Html::view_element(
            "Stack",
            vec![("id".into(), format!("{}-tip-anchor", self.name).into())],
            false,
        );
        anchor.children.push(rendered);
        Tooltip::new(format!("{}-tooltip", self.name), tooltip_label)
            .with_desktop_trigger()
            .render(Some(anchor))
    }
}

/// Complete speech dictation field combining editable text, suffix controls, and live feedback.
#[derive(Clone, Debug)]
pub struct SpeechInput {
    name: Cow<'static, str>,
    label: HtmlText,
    placeholder: HtmlText,
    change_action: Cow<'static, str>,
    mic_action: Cow<'static, str>,
    button_labels: SpeechButtonLabels,
    attach_state: bool,
}

impl SpeechInput {
    /// Define the dictation input identity, accessible label, and action bindings.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        change_action: impl Into<Cow<'static, str>>,
        mic_action: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            placeholder: "Type or dictate".into(),
            change_action: change_action.into(),
            mic_action: mic_action.into(),
            button_labels: SpeechButtonLabels::default(),
            attach_state: false,
        }
    }

    /// Override the empty-field placeholder prompt.
    #[must_use]
    pub fn with_placeholder(mut self, placeholder: impl Into<HtmlText>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Override the speech button accessible labels.
    #[must_use]
    pub fn with_button_labels(mut self, labels: SpeechButtonLabels) -> Self {
        self.button_labels = labels;
        self
    }

    /// Attach signed view state to both text edits and microphone taps.
    #[must_use]
    pub const fn with_action_state(mut self) -> Self {
        self.attach_state = true;
        self
    }

    /// Render the field, its trailing microphone/waveform suffix, and active transcript area.
    #[must_use]
    pub fn render(&self, state: &SpeechDictationState, mic_enabled: bool) -> Html {
        let phase = state.phase();
        let levels = state.levels();

        let mut field = TextInput::new(format!("{}-input", self.name), self.label.clone())
            .with_placeholder(self.placeholder.clone())
            .with_change(self.change_action.clone())
            .with_utility_classes("speech-input-field");
        if self.attach_state {
            field = field.with_action_state();
        }
        let field_html = field.render_enabled(state.draft().to_owned(), true);

        let mut mic = SpeechButton::new(format!("{}-mic", self.name), self.mic_action.clone())
            .with_labels(self.button_labels.clone());
        if self.attach_state {
            mic = mic.with_action_state();
        }
        let mic_html = mic.render(phase, levels, mic_enabled);

        let mut suffix_children = Vec::new();
        if phase == SpeechPhase::Listening {
            suffix_children.push(
                SpeechWaveform::new(
                    format!("{}-suffix-wave", self.name),
                    SpeechWaveformKind::Compact,
                )
                .render(levels),
            );
        }
        suffix_children.push(mic_html);

        let mut suffix = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("{}-suffix", self.name).into()),
                ("class".into(), "speech-input-suffix".into()),
                ("axis".into(), "horizontal".into()),
                ("align".into(), "center".into()),
                ("spacing".into(), "8".into()),
            ],
            false,
        );
        suffix.children = suffix_children;

        let mut row = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("{}-box", self.name).into()),
                ("class".into(), "speech-input-box".into()),
                ("axis".into(), "horizontal".into()),
                ("align".into(), "center".into()),
            ],
            false,
        );
        row.children = vec![field_html, suffix];

        let mut children = vec![row];
        if phase == SpeechPhase::Listening {
            children.push(
                SpeechWaveform::new(
                    format!("{}-liquid-wave", self.name),
                    SpeechWaveformKind::Liquid,
                )
                .render(levels),
            );
        }
        let partial = state.partial_transcript().trim();
        if phase != SpeechPhase::Idle && !partial.is_empty() {
            let mut transcript = Html::view_element(
                "Text",
                vec![
                    ("id".into(), format!("{}-transcript", self.name).into()),
                    ("class".into(), "speech-partial-transcript".into()),
                ],
                false,
            );
            let mut text = Html::new();
            text.text = Some(partial.to_owned().into());
            transcript.children.push(text);
            children.push(transcript);
        }

        let mut container = Html::view_element(
            "Stack",
            vec![
                ("id".into(), self.name.clone().into()),
                ("class".into(), "speech-input-root".into()),
                ("spacing".into(), "8".into()),
            ],
            false,
        );
        container.children = children;
        container
    }
}
