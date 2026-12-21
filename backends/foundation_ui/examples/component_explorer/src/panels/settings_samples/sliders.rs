//! Keep the eight desktop examples independent. Only playback speed also appears on the card.

use std::fmt::Write as _;
use std::num::NonZeroU32;

use foundation_context::Ctx;
use foundation_ui::{
    components::{messages::Clipboard, RangeSlider, Slider},
    shared::slider::{SliderRange, SliderScale, SliderSelection},
};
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
            .with_value_text(display);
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
        let channels=self.channels.iter().zip(["Hue","Saturation","Lightness","Alpha"]).map(|(track,label)|{
            let value=if track.id=="slider-hue"{((track.value*360+50)/100).to_string()}else{track.value.to_string()};
            let control=track.render::<SERVER>(label,linear,value.clone(),enabled,true);
            let id=format!("{}-value",track.id);
            foundation_ui_runtime::html!{<Stack align="center">{control}<Text>{label}</Text><Text id={id}>{value}</Text></Stack>}
        }).collect::<Vec<_>>();
        let color = self.hex();
        let copy = Clipboard::new("slider-copy", "Copy color", change_action::<SERVER>())
            .render(color.clone());
        let confirmation = if self.copied {
            foundation_i18n::text!(ctx, "Color copied to clipboard.")
        } else {
            "".into()
        };

        foundation_ui_runtime::html! {                <Stack><Text>Color Picker</Text><Text id="slider-hex">{color}</Text>{copy}<Text id="slider-copied">{confirmation}</Text>
                            <Stack axis="horizontal" spacing="8">{channels}</Stack>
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
            <Stack><Text>Playback speed</Text><Text id="slider-speed-value">{speed_value}</Text>{speed}</Stack>
        }
    }

    pub(super) fn render<const SERVER: bool>(&self, site: Site, ctx: &Ctx) -> Html {
        let enabled = !self.disabled;
        let raw = self.speed.value.to_string();
        let speed_group = self.speed_group::<SERVER>();
        if matches!(site, Site::Preview) {
            return speed_group;
        }
        let command = |id, label| sample_actions::button::<SERVER, Commands>("Slider", id, label);
        let options = command("options", "Options")
            .with_selected(self.options)
            .render(true);
        let lock = self
            .options
            .then(|| {
                command("disabled", "Disabled")
                    .with_selected(self.disabled)
                    .render(true)
            })
            .into_iter()
            .collect::<Vec<_>>();
        let linear = SliderScale::Linear;
        let volume_value = (i64::from(self.volume.value) - 255).to_string();
        let volume = self.volume.render::<SERVER>(
            "Output volume",
            linear,
            volume_value.clone(),
            enabled,
            false,
        );
        let price_value = format!("${} – ${}", self.prices.lower(), self.prices.upper());
        let prices = RangeSlider::new(
            "slider-price",
            "Price range",
            price_range(),
            ("Minimum price".into(), change_action::<SERVER>().into()),
            ("Maximum price".into(), change_action::<SERVER>().into()),
        )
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
                let label = if month % 2 == 0 {
                    month.to_string()
                } else {
                    "·".to_string()
                };
                foundation_ui_runtime::html! {<Text id={id}>{label}</Text>}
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
        foundation_ui_runtime::html! {
                    <Stack spacing="12">
                        <Stack axis="horizontal">{options}{lock}</Stack>
                        <Stack><Text>Default</Text><Text>Output volume</Text><Text id="slider-volume-value">{volume_value}</Text>{volume}</Stack>
                        <Stack><Text>Range</Text><Text>Price range</Text><Text id="slider-price-value">{price_value}</Text>{prices}</Stack>
                        <Stack><Text>Reverse</Text><Text>Storage remaining</Text><Text id="slider-capacity-value">{capacity_value}</Text>{capacity}</Stack>
                        <Stack><Text>Duration</Text><Text>Duration (months)</Text><Text id="slider-duration-value">{months}</Text>{duration}
                        <Stack axis="horizontal" spacing="8">{ticks}</Stack></Stack>
                        <Stack><Text>Color temperature</Text><Text id="slider-temperature-value">{kelvin}</Text>{temperature}</Stack>
        {picker}
                        {speed_group}
                        <Stack axis="horizontal"><Text>Speed percentage</Text><Text id="slider-current">{raw}</Text></Stack>
                        <Stack><Text>Output level</Text><Text id="slider-level-value">{db}</Text>{level}</Stack>
                    </Stack>
                }
    }
}
