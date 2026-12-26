//! Render the ten Shimmer gallery sections matching the Kit reference.

use super::{Html, Samples, Site, sample_actions};
use crate::components::{
    overlays::{Shimmer, ShimmerColor, ShimmerDirection, ShimmerSpread, ShimmerStyle},
    visuals::{Marker, MarkerAlignment, MarkerVariant},
};

#[derive(Debug, Default)]
pub(super) struct Examples {
    replay_count: usize,
    once_running: bool,
    reduced_motion: bool,
}

impl Examples {
    pub(super) fn change(&mut self, command: &str) -> bool {
        match command {
            "replay" => {
                if !self.reduced_motion {
                    self.replay_count += 1;
                    self.once_running = true;
                }
                true
            }
            "reset" => {
                *self = Self::default();
                true
            }
            _ => false,
        }
    }

    fn running_label(&self, id: &str, label: &str, style: ShimmerStyle, extra_class: &str) -> Html {
        let mut shimmer = Shimmer::new(id.to_owned(), label.to_owned())
            .with_style(style)
            .with_running(!self.reduced_motion);
        shimmer.set_reduced_motion(self.reduced_motion);
        if !extra_class.is_empty() {
            shimmer = shimmer.with_utility_classes(extra_class.to_owned());
        }
        shimmer.render()
    }

    pub(super) fn render<const SERVER: bool>(&self, site: Site) -> Html {
        let shared = ShimmerStyle::new()
            .with_duration_ms(3000)
            .with_color(ShimmerColor::Primary)
            .with_spread(ShimmerSpread::Relative(0.42));

        if matches!(site, Site::Preview) {
            // Keep preview cards static so offscreen cards do not drive redraws.
            let thinking = Shimmer::new("shimmer-default-0", "Thinking…")
                .with_style(ShimmerStyle::new())
                .with_running(false)
                .with_utility_classes("kit-shimmer-row static-preview")
                .render();
            return foundation_ui_runtime::html! { <Stack spacing="8">{thinking}</Stack> };
        }

        let [default_sec, color_sec, duration_sec] = self.render_appearance_sections();
        let [spread_sec, direction_sec] = self.render_motion_sections();
        let [play_once_sec, reusable_sec, typography_sec] =
            self.render_playback_sections::<SERVER>(shared);
        let [marker_sec, attachment_sec] = self.render_embedded_sections(shared);

        foundation_ui_runtime::html! {
            <Stack class="kit-shimmer-page" spacing="40">
                {default_sec}
                {color_sec}
                {duration_sec}
                {spread_sec}
                {direction_sec}
                {play_once_sec}
                {reusable_sec}
                {typography_sec}
                {marker_sec}
                {attachment_sec}
            </Stack>
        }
    }

    fn render_appearance_sections(&self) -> [Html; 3] {
        let default_sec = section(
            "shimmer-default",
            "Default",
            "A readable, theme-aware highlight crosses the existing text.",
            stack(vec![
                self.running_label(
                    "shimmer-default-0",
                    "Thinking…",
                    ShimmerStyle::new(),
                    "kit-shimmer-row",
                ),
                self.running_label(
                    "shimmer-default-1",
                    "Searching the current project…",
                    ShimmerStyle::new(),
                    "kit-shimmer-row kit-shimmer-muted",
                ),
            ]),
        );

        let color_sec = section(
            "shimmer-color",
            "Color",
            "Highlight colors come from semantic theme roles.",
            stack(vec![
                self.running_label(
                    "shimmer-color-0",
                    "Automatic theme-aware highlight",
                    ShimmerStyle::new().with_color(ShimmerColor::Automatic),
                    "kit-shimmer-row",
                ),
                self.running_label(
                    "shimmer-color-1",
                    "Primary highlight",
                    ShimmerStyle::new().with_color(ShimmerColor::Primary),
                    "kit-shimmer-row",
                ),
                self.running_label(
                    "shimmer-color-2",
                    "Success highlight",
                    ShimmerStyle::new().with_color(ShimmerColor::Success),
                    "kit-shimmer-row",
                ),
            ]),
        );

        let duration_sec = section(
            "shimmer-duration",
            "Duration",
            "Each duration controls one complete sweep.",
            stack(vec![
                self.running_label(
                    "shimmer-duration-0",
                    "Quick sweep · 1 second",
                    ShimmerStyle::new().with_duration_ms(1000),
                    "kit-shimmer-row",
                ),
                self.running_label(
                    "shimmer-duration-1",
                    "Default sweep · 2 seconds",
                    ShimmerStyle::new().with_duration_ms(2000),
                    "kit-shimmer-row",
                ),
                self.running_label(
                    "shimmer-duration-2",
                    "Relaxed sweep · 4 seconds",
                    ShimmerStyle::new().with_duration_ms(4000),
                    "kit-shimmer-row",
                ),
            ]),
        );

        [default_sec, color_sec, duration_sec]
    }

    fn render_motion_sections(&self) -> [Html; 2] {
        let spread_sec = section(
            "shimmer-spread",
            "Spread",
            "Spread is a relative or absolute highlight half-width.",
            stack(vec![
                self.running_label(
                    "shimmer-spread-0",
                    "Narrow highlight · 0.12",
                    ShimmerStyle::new().with_spread(ShimmerSpread::Relative(0.12)),
                    "kit-shimmer-row",
                ),
                self.running_label(
                    "shimmer-spread-1",
                    "Default highlight · 0.30",
                    ShimmerStyle::new().with_spread(ShimmerSpread::Relative(0.30)),
                    "kit-shimmer-row",
                ),
                self.running_label(
                    "shimmer-spread-2",
                    "Wide highlight · 0.60",
                    ShimmerStyle::new().with_spread(ShimmerSpread::Relative(0.60)),
                    "kit-shimmer-row",
                ),
                self.running_label(
                    "shimmer-spread-3",
                    "Fixed highlight · 48px",
                    ShimmerStyle::new().with_spread(ShimmerSpread::Pixels(48.0)),
                    "kit-shimmer-row",
                ),
            ]),
        );

        let direction_sec = section(
            "shimmer-direction",
            "Direction",
            "Reverse changes movement without replacing text or layout.",
            stack(vec![
                self.running_label(
                    "shimmer-direction-0",
                    "Forward · left to right",
                    ShimmerStyle::new().with_direction(ShimmerDirection::Forward),
                    "kit-shimmer-row",
                ),
                self.running_label(
                    "shimmer-direction-1",
                    "Reverse · right to left",
                    ShimmerStyle::new().with_direction(ShimmerDirection::Reverse),
                    "kit-shimmer-row",
                ),
            ]),
        );

        [spread_sec, direction_sec]
    }

    fn render_playback_sections<const SERVER: bool>(&self, shared: ShimmerStyle) -> [Html; 3] {
        let mut play_once = Shimmer::new(
            "shimmer-play-once-label",
            "A single sweep completes and then stops",
        )
        .with_style(ShimmerStyle::new().with_once(true))
        .with_replay_count(self.replay_count)
        .with_running(self.once_running && !self.reduced_motion)
        .with_utility_classes("kit-shimmer-row");
        play_once.set_reduced_motion(self.reduced_motion);
        let replay_btn = sample_actions::button::<SERVER, Samples>("Shimmer", "replay", "Replay")
            .with_utility_classes("kit-shimmer-replay-btn")
            .render(true);
        let play_once_sec = section(
            "shimmer-play-once",
            "Play once",
            "A stable explicit identity controls one-shot playback and replay.",
            foundation_ui_runtime::html! {
                <Stack align="center" spacing="12" class="kit-shimmer-group">
                    {play_once.render()}
                    {replay_btn}
                </Stack>
            },
        );

        let reusable_sec = section(
            "shimmer-reusable",
            "Reusable style",
            "One ShimmerStyle can be shared by independent status labels.",
            stack(vec![
                self.running_label(
                    "shimmer-reusable-0",
                    "Analyzing source files…",
                    shared,
                    "kit-shimmer-row",
                ),
                self.running_label(
                    "shimmer-reusable-1",
                    "Preparing a response…",
                    shared,
                    "kit-shimmer-row",
                ),
            ]),
        );

        let compact = self.running_label(
            "shimmer-typography-compact",
            "Compact supporting status",
            ShimmerStyle::new(),
            "kit-shimmer-compact",
        );
        let prominent = self.running_label(
            "shimmer-typography-prominent",
            "Prominent status",
            ShimmerStyle::new(),
            "kit-shimmer-prominent",
        );
        let wrapped = self.running_label(
            "shimmer-typography-long",
            "Long loading messages remain readable as the surrounding region becomes narrower.",
            ShimmerStyle::new(),
            "kit-shimmer-wrap-text",
        );
        let typography_sec = section(
            "shimmer-typography",
            "Typography and wrapping",
            "Text inherits typography, color, and the surrounding layout.",
            foundation_ui_runtime::html! {
                <Stack align="center" spacing="12" class="kit-shimmer-group">
                    {compact}
                    {prominent}
                    <Stack id="shimmer-typography-wrap-box" class="kit-shimmer-wrap-box">
                        {wrapped}
                    </Stack>
                </Stack>
            },
        );

        [play_once_sec, reusable_sec, typography_sec]
    }

    fn render_embedded_sections(&self, shared: ShimmerStyle) -> [Html; 2] {
        let marker_text = self.running_label(
            "shimmer-marker-text",
            "Generating an answer…",
            shared,
            "kit-shimmer-marker-text",
        );
        let marker_row = Marker::new("shimmer-marker-row", "shimmer-marker-text")
            .with_appearance(MarkerAlignment::Start, MarkerVariant::Plain)
            .render_with_content(marker_text, None, None);
        let marker_sec = section(
            "shimmer-marker",
            "Marker",
            "Marker applies the same reusable style to its text content.",
            foundation_ui_runtime::html! {
                <Stack class="kit-shimmer-marker-box">
                    {marker_row}
                </Stack>
            },
        );

        let attachment_title = self.running_label(
            "shimmer-attachment-title",
            "meeting-transcript.pdf",
            shared,
            "kit-shimmer-attachment-title",
        );
        let attachment_card = foundation_ui_runtime::html! {
            <Stack id="shimmer-attachment-card" class="kit-shimmer-attachment-card" spacing="2">
                {attachment_title}
                <Text id="shimmer-attachment-subtitle" class="kit-shimmer-attachment-desc">
                    {"Extracting key discussion points"}
                </Text>
            </Stack>
        };
        let attachment_sec = section(
            "shimmer-attachment",
            "Attachment",
            "An uploading or processing title can share its loading style.",
            attachment_card,
        );

        [marker_sec, attachment_sec]
    }
}

fn stack(rows: Vec<Html>) -> Html {
    foundation_ui_runtime::html! {
        <Stack align="center" spacing="8" class="kit-shimmer-group">
            {rows}
        </Stack>
    }
}

fn section(id: &str, title: &str, description: &str, body: Html) -> Html {
    let heading = format!("{id}-heading");
    let caption = format!("{id}-description");
    let frame = format!("{id}-frame");
    let title = title.to_owned();
    let description = description.to_owned();
    foundation_ui_runtime::html! {
        <Stack class="kit-combo-section" spacing="0">
            <Text id={heading} class="kit-combo-heading">{title}</Text>
            <Text id={caption} class="kit-combo-description">{description}</Text>
            <Stack id={frame} class="kit-combo-frame" align="center">
                <Stack class="kit-shimmer-column" align="center">
                    {body}
                </Stack>
            </Stack>
        </Stack>
    }
}
