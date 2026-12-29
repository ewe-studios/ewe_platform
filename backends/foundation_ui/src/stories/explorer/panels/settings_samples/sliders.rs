//! Keep the eight desktop examples independent. Only playback speed also appears on the card.

use std::fmt::Write as _;
use std::num::NonZeroU32;

use crate::{
    components::{
        menus::{Menu, MenuCommand, MenuEntry, MenuPopupPlacement},
        messages::Clipboard,
        RangeSlider, Slider,
    },
    shared::slider::{SliderRange, SliderScale, SliderSelection},
};
use foundation_context::Ctx;
use foundation_ui_runtime::view::template_types::Html;

use super::{change_action, sample_actions, Commands, Site};

#[derive(Debug, Clone, Copy)]
struct Track {
    id: &'static str,
    range: SliderRange,
    value: u32,
}

impl Track {
    fn new(id: &'static str, min: u32, max: u32, step: u32, value: u32) -> Self {
        Self {
            id,
            range: SliderRange::new(min, max, NonZeroU32::new(step).unwrap()).unwrap(),
            value,
        }
    }

    fn render<const SERVER: bool>(
        self,
        label: &'static str,
        scale: SliderScale,
        display: String,
        enabled: bool,
        vertical: bool,
    ) -> Html {
        let control = Slider::new(self.id, label, self.range, change_action::<SERVER>())
            .with_scale(scale)
            .expect("The playback scale has positive bounds")
            .with_value_text(display)
            .with_utility_classes("kit-slider-neutral");
        let control = if vertical {
            control.vertical()
        } else {
            control
        };
        control.render(self.value, enabled)
    }
}

#[derive(Debug)]
pub(super) struct Examples {
    volume: Track,
    prices: SliderSelection,
    capacity: Track,
    duration: Track,
    temperature: Track,
    channels: [Track; 4],
    speed: Track,
    level: Track,
    pub(super) options: bool,
    pub(super) disabled: bool,
    copied: bool,
}

fn price_range() -> SliderRange {
    SliderRange::new(0, 100, NonZeroU32::MIN).unwrap()
}

impl Default for Examples {
    fn default() -> Self {
        Self {
            // Store the signed volume as an offset from minus 255.
            volume: Track::new("slider-volume", 0, 510, 15, 330),
            prices: SliderSelection::new(price_range(), 12, 45).unwrap(),
            capacity: Track::new("slider-capacity", 0, 10, 1, 5),
            duration: Track::new("slider-duration", 0, 12, 1, 5),
            temperature: Track::new("slider-temperature", 2000, 6500, 100, 3600),
            channels: [
                Track::new("slider-hue", 0, 100, 1, 38),
                Track::new("slider-saturation", 0, 100, 1, 50),
                Track::new("slider-lightness", 0, 100, 1, 50),
                Track::new("slider-alpha", 0, 100, 1, 50),
            ],
            speed: Track::new("slider-logarithmic", 25, 400, 5, 100),
            level: Track::new("slider-level", 0, 1000, 1, 800),
            options: false,
            disabled: false,
            copied: false,
        }
    }
}

pub(super) const FIELDS: &[&str] = &[
    "slider-volume",
    "slider-price-lower",
    "slider-price-upper",
    "slider-capacity",
    "slider-duration",
    "slider-temperature",
    "slider-hue",
    "slider-saturation",
    "slider-lightness",
    "slider-alpha",
    "slider-logarithmic",
    "slider-level",
    "slider-copy",
];

impl Examples {
    pub(super) fn update(&mut self, id: &str, input: &str) -> Option<&'static [&'static str]> {
        if id == "slider-copy" {
            if input != self.hex() {
                return None;
            }
            self.copied = true;
            return Some(&["slider-copied"]);
        }
        if self.disabled {
            return None;
        }
        let value = input.parse::<u32>().ok()?;
        if matches!(id, "slider-price-lower" | "slider-price-upper") {
            let range = price_range();
            if range.snap(value) != value {
                return None;
            }
            self.prices = match id {
                "slider-price-lower" if value <= self.prices.upper() => {
                    self.prices.with_lower(range, value)
                }
                "slider-price-upper" if value >= self.prices.lower() => {
                    self.prices.with_upper(range, value)
                }
                _ => return None,
            };
            return Some(&[
                "slider-price-lower",
                "slider-price-upper",
                "slider-price-value",
            ]);
        }
        let track = [
            &mut self.volume,
            &mut self.capacity,
            &mut self.duration,
            &mut self.temperature,
            &mut self.speed,
            &mut self.level,
        ]
        .into_iter()
        .chain(self.channels.iter_mut())
        .find(|track| track.id == id)?;
        if track.range.snap(value) != value {
            return None;
        }
        track.value = value;
        Some(match id {
            "slider-volume" => &["slider-volume", "slider-volume-value"],
            "slider-capacity" => &["slider-capacity", "slider-capacity-value"],
            "slider-duration" => &["slider-duration", "slider-duration-value"],
            "slider-temperature" => &["slider-temperature", "slider-temperature-value"],
            "slider-logarithmic" => &["slider-logarithmic", "slider-speed-value", "slider-current"],
            "slider-level" => &["slider-level", "slider-level-value"],
            _ => {
                self.copied = false;
                &[
                    "slider-hue",
                    "slider-saturation",
                    "slider-lightness",
                    "slider-alpha",
                    "slider-hue-value",
                    "slider-saturation-value",
                    "slider-lightness-value",
                    "slider-alpha-value",
                    "slider-copy",
                    "slider-hex",
                    "slider-copied",
                ]
            }
        })
    }

    fn hex(&self) -> String {
        let [hue, saturation, lightness, alpha] =
            self.channels.map(|channel| f64::from(channel.value) / 100.);
        let chroma = saturation * lightness.min(1. - lightness);
        let byte = |x: f64| {
            num_traits::ToPrimitive::to_u8(&(255. * x).round())
                .expect("A normalized color fits in a byte")
        };
        let channel = |offset: f64| {
            let k = (offset + hue * 12.) % 12.;
            byte(lightness - chroma * (k - 3.).min(9. - k).clamp(-1., 1.))
        };
        let mut color = format!("#{:02X}{:02X}{:02X}", channel(0.), channel(8.), channel(4.));
        if alpha < 1. {
            write!(color, "{:02X}", byte(alpha)).expect("Writing to a string succeeds");
        }
        color
    }

    fn output(&self) -> String {
        // Zero decibels occupies four fifths of the track. The upper fifth adds gain.
        let raw = f64::from(self.level.value);
        match self.level.value {
            0 => "-∞ dB".to_owned(),
            800 => "0.0 dB".to_owned(),
            1..800 => format!("{:.1} dB", -60. * (1. - raw / 800.).powi(2)),
            _ => format!("{:.1} dB", 6. * (raw - 800.) / 200.),
        }
    }

    fn color_picker<const SERVER: bool>(&self, ctx: &Ctx) -> Html {
        let linear = SliderScale::Linear;
        let enabled = !self.disabled;
        let channels = self
            .channels
            .iter()
            .zip(["Hue", "Saturation", "Lightness", "Alpha"])
            .map(|(track, label)| {
                let value = if track.id == "slider-hue" {
                    ((track.value * 360 + 50) / 100).to_string()
                } else {
                    track.value.to_string()
                };
                let control = track.render::<SERVER>(label, linear, value.clone(), enabled, true);
                let id = format!("{}-value", track.id);
                foundation_ui_runtime::html! {
                    <Stack class="kit-slider-channel-col" align="center" spacing="12">
                        {control}
                        <Stack align="center" spacing="2">
                            <Text class="kit-slider-channel-label">{label}</Text>
                            <Text id={id} class="kit-slider-channel-value">{value}</Text>
                        </Stack>
                    </Stack>
                }
            })
            .collect::<Vec<_>>();
        let color = self.hex();
        let copy = Clipboard::new("slider-copy", "Copy color", change_action::<SERVER>())
            .render(color.clone());
        let confirmation = if self.copied {
            foundation_i18n::text!(ctx, "Color copied to clipboard.")
        } else {
            "".into()
        };

        foundation_ui_runtime::html! {
            <Stack class="kit-combo-section" spacing="0">
                <Stack class="kit-slider-header-row" axis="horizontal" align="center">
                    <Text id="slider-picker-heading" class="kit-combo-heading">Color Picker</Text>
                    <Stack axis="horizontal" align="center" spacing="8">
                        <Text id="slider-hex" class="kit-slider-hex">{color}</Text>
                        {copy}
                    </Stack>
                </Stack>
                <Text id="slider-copied" class="input-gallery-status">{confirmation}</Text>
                <Stack id="slider-picker-frame" class="kit-combo-frame" align="center">
                    <Stack class="kit-slider-hsl-row" axis="horizontal" spacing="16">{channels}</Stack>
                </Stack>
            </Stack>
        }
    }

    fn speed_group<const SERVER: bool>(&self) -> Html {
        let speed_value = format!("{:.2}×", f64::from(self.speed.value) / 100.);
        let speed = self.speed.render::<SERVER>(
            "Speed",
            SliderScale::Logarithmic,
            speed_value.clone(),
            !self.disabled,
            false,
        );
        foundation_ui_runtime::html! {
            <Stack class="kit-slider-box" spacing="18">
                <Stack class="kit-slider-header-row" axis="horizontal" align="center">
                    <Text class="kit-slider-label">Speed</Text>
                    <Text id="slider-speed-value" class="kit-slider-value">{speed_value}</Text>
                </Stack>
                {speed}
            </Stack>
        }
    }

    #[allow(clippy::too_many_lines)]
    pub(super) fn render<const SERVER: bool>(&self, site: Site, ctx: &Ctx) -> Html {
        let enabled = !self.disabled;
        let raw = self.speed.value.to_string();
        let speed_group = self.speed_group::<SERVER>();
        if matches!(site, Site::Preview) {
            return speed_group;
        }
        let trigger = sample_actions::button::<SERVER, Commands>("Slider", "options", "Options")
            .with_utility_classes("kit-alert-trigger");
        let disabled_item = MenuEntry::Command(
            MenuCommand::checkbox(
                sample_actions::name("Slider", "disabled"),
                "Disabled",
                sample_actions::action::<SERVER, Commands>(),
                sample_actions::value("Slider", "disabled"),
                self.disabled,
            )
            .with_utility_classes("kit-alert-choice"),
        );
        let options_menu = Menu::new(
            "slider-options-menu",
            "Options",
            trigger,
            vec![disabled_item],
        )
        .with_popup_id("slider-options-choices")
        .with_popup_anchor("slider-options")
        .with_popup_placement(MenuPopupPlacement::Dropdown)
        .with_popup_classes("kit-alert-menu popup-top-right popup-gap-4")
        .render(self.options);
        let linear = SliderScale::Linear;
        let volume_value = (i64::from(self.volume.value) - 255).to_string();
        let volume = self.volume.render::<SERVER>(
            "Output volume",
            linear,
            volume_value.clone(),
            enabled,
            false,
        );
        let price_value = format!("${}..{}", self.prices.lower(), self.prices.upper());
        let prices = RangeSlider::new(
            "slider-price",
            "Price range",
            price_range(),
            ("Minimum price".into(), change_action::<SERVER>().into()),
            ("Maximum price".into(), change_action::<SERVER>().into()),
        )
        .with_utility_classes("kit-slider-neutral")
        .render(self.prices, enabled);
        let capacity_value = format!("{} GB", 10 - self.capacity.value);
        let capacity = self.capacity.render::<SERVER>(
            "Storage remaining",
            SliderScale::Reversed,
            capacity_value.clone(),
            enabled,
            false,
        );
        let months = self.duration.value.to_string();
        let duration = self.duration.render::<SERVER>(
            "Duration (months)",
            linear,
            months.clone(),
            enabled,
            false,
        );
        let ticks = (0..=12)
            .map(|month| {
                let id = format!("slider-month-{month}");
                let major = month % 2 == 0;
                let tick_class = if major {
                    "kit-slider-tick-major"
                } else {
                    "kit-slider-tick-minor"
                };
                let label = major.then(|| {
                    let num = month.to_string();
                    foundation_ui_runtime::html! {<Text class="kit-slider-tick-label">{num}</Text>}
                });
                foundation_ui_runtime::html! {
                    <Stack id={id} class="kit-slider-tick-col" align="center" spacing="4">
                        <Stack class={tick_class}/>
                        {label}
                    </Stack>
                }
            })
            .collect::<Vec<_>>();
        let kelvin = format!("{} K", self.temperature.value);
        let temperature = self.temperature.render::<SERVER>(
            "Color temperature",
            linear,
            kelvin.clone(),
            enabled,
            false,
        );
        let picker = self.color_picker::<SERVER>(ctx);
        let db = self.output();
        let level = self
            .level
            .render::<SERVER>("Level", linear, db.clone(), enabled, false);

        let default_sec = slider_section(
            "slider-default",
            "Default",
            "Adjust a single value within a defined range.",
            foundation_ui_runtime::html! {
                <Stack class="kit-slider-card-bordered" spacing="20">
                    <Stack class="kit-slider-header-row" axis="horizontal" align="center">
                        <Text class="kit-slider-label">Output volume</Text>
                        <Text id="slider-volume-value" class="kit-slider-value">{volume_value}</Text>
                    </Stack>
                    {volume}
                </Stack>
            },
        );
        let range_sec = slider_section(
            "slider-range",
            "Range",
            "Choose minimum and maximum values together.",
            foundation_ui_runtime::html! {
                <Stack class="kit-slider-card-muted" spacing="20">
                    <Stack class="kit-slider-header-row" axis="horizontal" align="center">
                        <Text class="kit-slider-label">Price range</Text>
                        <Text id="slider-price-value" class="kit-slider-value">{price_value}</Text>
                    </Stack>
                    {prices}
                </Stack>
            },
        );
        let reverse_sec = slider_section(
            "slider-reverse",
            "Reverse",
            "Reverse the fill direction for remaining capacity.",
            foundation_ui_runtime::html! {
                <Stack class="kit-slider-box" spacing="20">
                    <Stack class="kit-slider-header-row" axis="horizontal" align="center">
                        <Text class="kit-slider-label">Storage remaining</Text>
                        <Text id="slider-capacity-value" class="kit-slider-value">{capacity_value}</Text>
                    </Stack>
                    {capacity}
                </Stack>
            },
        );
        let duration_sec = slider_section(
            "slider-duration-sec",
            "Duration",
            "Compose a slider with a labeled tick scale.",
            foundation_ui_runtime::html! {
                <Stack class="kit-slider-box" spacing="8">
                    <Stack class="kit-slider-header-row" axis="horizontal" align="center">
                        <Text class="kit-slider-label">Duration (months)</Text>
                        <Text id="slider-duration-value" class="kit-slider-value">{months}</Text>
                    </Stack>
                    <Stack class="kit-slider-duration-pad" spacing="4">
                        {duration}
                        <Stack class="kit-slider-ticks" axis="horizontal" align="start">{ticks}</Stack>
                    </Stack>
                </Stack>
            },
        );
        let temp_sec = slider_section(
            "slider-temp-sec",
            "Color temperature",
            "Place a color scale beside a regular slider.",
            foundation_ui_runtime::html! {
                <Stack class="kit-slider-box" spacing="12">
                    <Stack class="kit-slider-header-row" axis="horizontal" align="center">
                        <Text class="kit-slider-label">Color temperature</Text>
                        <Text id="slider-temperature-value" class="kit-slider-value">{kelvin}</Text>
                    </Stack>
                    <Stack class="kit-slider-temp-bar" axis="horizontal" spacing="0">
                        <Stack class="kit-slider-temp-warm"/>
                        <Stack class="kit-slider-temp-cool"/>
                    </Stack>
                    {temperature}
                </Stack>
            },
        );
        let speed_sec = slider_section(
            "slider-speed-sec",
            "Playback speed",
            "Logarithmic mappings provide finer control near common values.",
            speed_group,
        );
        let level_sec = slider_section(
            "slider-level-sec",
            "Output level",
            "A dB fader from silence to +6 dB, with finer travel around 0 dB.",
            foundation_ui_runtime::html! {
                <Stack class="kit-slider-box" spacing="12">
                    <Stack class="kit-slider-header-row" axis="horizontal" align="center">
                        <Text class="kit-slider-label">Level</Text>
                        <Text id="slider-level-value" class="kit-slider-value">{db}</Text>
                    </Stack>
                    {level}
                </Stack>
            },
        );

        foundation_ui_runtime::html! {
            <Stack class="kit-slider-page" spacing="12">
                <Stack class="example-toolbar" axis="horizontal">{options_menu}</Stack>
                <Stack class="kit-slider-page" spacing="36">
                    {default_sec}
                    {range_sec}
                    {reverse_sec}
                    {duration_sec}
                    {temp_sec}
                    {picker}
                    {speed_sec}
                    <Text id="slider-current" class="input-gallery-status">{raw}</Text>
                    {level_sec}
                </Stack>
            </Stack>
        }
    }
}

fn slider_section(id: &str, title: &str, description: &str, body: Html) -> Html {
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
                {body}
            </Stack>
        </Stack>
    }
}
