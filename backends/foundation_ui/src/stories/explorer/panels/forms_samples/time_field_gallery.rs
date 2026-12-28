//! Render the five Kit `TimeField` sections and size selector with Local and Server parity.

use super::{action, sample_actions::with_class, Button, Document, Html, Radio, Site};
use crate::components::fields::{HourCycle, Time, TimeField, TimeFieldLabels, TimeFieldSize};
use foundation_ui_runtime::action::Interaction;

const SIZES: &[(TimeFieldSize, &str, &str)] = &[
    (TimeFieldSize::XSmall, "XSmall", "size-xsmall"),
    (TimeFieldSize::Small, "Small", "size-small"),
    (TimeFieldSize::Medium, "Medium", "size-medium"),
    (TimeFieldSize::Large, "Large", "size-large"),
];

#[derive(Debug)]
pub(super) struct Gallery {
    size: TimeFieldSize,
    menu_open: bool,
    default: TimeField,
    seconds: TimeField,
    twelve: TimeField,
    disabled: TimeField,
    invalid: TimeField,
}

impl Gallery {
    pub(super) fn new<const SERVER: bool>() -> Self {
        let act = action::<SERVER>();
        let initial = Time::new(9, 30, 0).expect("Valid initial gallery time");

        let mut default = TimeField::new("time-field-default", "Default", initial, act.clone())
            .with_auto_advance(true);
        let mut seconds =
            TimeField::new("time-field-seconds", "With seconds", initial, act.clone())
                .with_auto_advance(true);
        seconds.set_seconds(true);

        let mut twelve =
            TimeField::new("time-field-twelve", "12-hour clock", initial, act.clone())
                .with_auto_advance(true);
        twelve.set_hour_cycle(HourCycle::Twelve);

        let mut disabled = TimeField::new("time-field-disabled", "Disabled", initial, act.clone());
        disabled.set_enabled(false);

        let mut invalid = TimeField::new("time-field-invalid", "Invalid", initial, act)
            .with_invalid(true)
            .with_auto_advance(true);

        if SERVER {
            default = default.with_action_state();
            seconds = seconds.with_action_state();
            twelve = twelve.with_action_state();
            invalid = invalid.with_action_state();
        }

        Self {
            size: TimeFieldSize::Medium,
            menu_open: false,
            default,
            seconds,
            twelve,
            disabled,
            invalid: invalid_builder(invalid),
        }
    }

    pub(super) fn owns<T>(site: Site, document: &Document, event: &Interaction<T>) -> bool {
        let owns = |name: &str| site.owns(document, name, event);
        if owns("time-field-size")
            || SIZES
                .iter()
                .any(|(_, _, cmd)| owns(&format!("time-field-{cmd}")))
        {
            return true;
        }
        for prefix in [
            "time-field-default",
            "time-field-seconds",
            "time-field-twelve",
            "time-field-invalid",
        ] {
            for seg in ["hour", "minute", "second", "period"] {
                if owns(&format!("{prefix}-{seg}")) {
                    return true;
                }
            }
        }
        false
    }

    fn set_size(&mut self, size: TimeFieldSize) {
        self.size = size;
        self.default.set_size(size);
        self.seconds.set_size(size);
        self.twelve.set_size(size);
        self.disabled.set_size(size);
        self.invalid.set_size(size);
    }

    pub(super) fn render<const SERVER: bool>(&self, site: Site) -> Html {
        let labels = TimeFieldLabels {
            hour: "Hours".into(),
            minute: "Minutes".into(),
            second: "Seconds".into(),
        };
        if matches!(site, Site::Preview) {
            return self.default.render_segmented(labels);
        }

        let toolbar = self.render_toolbar::<SERVER>();
        let sections = self.render_sections(labels);

        foundation_ui_runtime::html! {
            <Stack id="time-field-gallery" spacing="12" class="tf-page">
                {toolbar}
                {sections}
            </Stack>
        }
    }

    fn render_toolbar<const SERVER: bool>(&self) -> Html {
        let size_label = SIZES
            .iter()
            .find(|(sz, _, _)| *sz == self.size)
            .map_or("Medium", |(_, label, _)| *label);
        let size_trigger = with_class(
            Button::new(
                "time-field-size",
                format!("Size: {size_label}"),
                action::<SERVER>(),
            )
            .with_value("time-field-size")
            .render(true),
            "kit-alert-trigger",
        );
        let size_menu = self.menu_open.then(|| {
            let options = SIZES
                .iter()
                .map(|&(sz, label, cmd)| {
                    let mut radio = Radio::new(
                        format!("time-field-{cmd}"),
                        label,
                        cmd,
                        action::<SERVER>(),
                    )
                    .with_property_updates();
                    if SERVER {
                        radio = radio.with_action_state();
                    }
                    with_class(radio.render(sz == self.size, true), "kit-alert-choice")
                })
                .collect::<Vec<_>>();
            foundation_ui_runtime::html! {
                <Stack id="time-field-size-choices" class="menu-entries kit-alert-menu popup-anchor-time-field-size popup-top-right">
                    {options}
                </Stack>
            }
        });
        foundation_ui_runtime::html! {
            <Stack class="example-toolbar" axis="horizontal">
                <Stack>{size_trigger}{size_menu}</Stack>
            </Stack>
        }
    }

    fn render_sections(&self, labels: TimeFieldLabels) -> Html {
        let val = self.default.value();
        let report = format!(
            "Value: {:02}:{:02}:{:02}",
            val.hour(),
            val.minute(),
            val.second()
        );
        let sec1 = section(
            "time-field-default",
            "Default",
            Some("Up/Down change the selected segment; digits type it and move to the next."),
            foundation_ui_runtime::html! {
                <Stack spacing="12" align="center">
                    {self.default.render_segmented(labels.clone())}
                    <Text id="time-field-default-value" class="tf-report">{report}</Text>
                </Stack>
            },
        );
        let sec2 = section(
            "time-field-seconds",
            "With seconds",
            Some("Set the precision to edit seconds as well."),
            self.seconds.render_segmented(labels.clone()),
        );
        let sec3 = section(
            "time-field-twelve",
            "12-hour clock",
            Some("An AM/PM segment follows the time; type a or p to set it."),
            self.twelve.render_segmented(labels.clone()),
        );
        let sec4 = section(
            "time-field-disabled",
            "Disabled",
            None,
            self.disabled.render_segmented(labels.clone()),
        );
        let sec5 = section(
            "time-field-invalid",
            "Invalid",
            Some("Show a validation result from the owner."),
            self.invalid.render_segmented(labels),
        );
        foundation_ui_runtime::html! {
            <Stack spacing="36" class="tf-sections">
                {sec1}
                {sec2}
                {sec3}
                {sec4}
                {sec5}
            </Stack>
        }
    }
}

const fn invalid_builder(field: TimeField) -> TimeField {
    field
}

fn section(id: &str, heading: &str, description: Option<&str>, content: Html) -> Html {
    let heading_id = format!("{id}-heading");
    let frame_id = format!("{id}-frame");
    let heading = heading.to_owned();
    let desc = description.map(|text| {
        let desc_id = format!("{id}-description");
        let text = text.to_owned();
        foundation_ui_runtime::html! {
            <Text id={desc_id} class="kit-combo-description">{text}</Text>
        }
    });
    foundation_ui_runtime::html! {
        <Stack class="example-block" spacing="0">
            <Text id={heading_id} class="kit-alert-section-title">{heading}</Text>
            {desc}
            <Stack id={frame_id} class="tf-frame" align="center">
                {content}
            </Stack>
        </Stack>
    }
}

enum TimeFieldHit {
    ToggleMenu,
    SetSize(TimeFieldSize),
    Segment(&'static str),
}

pub(super) fn interact<const SERVER: bool, T>(
    ctx: &foundation_ui_runtime::action::Context,
    document: &mut Document,
    site: Site,
    event: &Interaction<T>,
) -> super::ActionResult {
    let owns = |name: &str| site.owns(document, name, event);
    let hit = if owns("time-field-size") {
        Some(TimeFieldHit::ToggleMenu)
    } else if let Some(&(sz, _, _)) = SIZES
        .iter()
        .find(|(_, _, cmd)| owns(&format!("time-field-{cmd}")))
    {
        Some(TimeFieldHit::SetSize(sz))
    } else {
        [
            "time-field-default",
            "time-field-seconds",
            "time-field-twelve",
            "time-field-invalid",
        ]
        .into_iter()
        .find(|prefix| {
            ["hour", "minute", "second", "period"]
                .into_iter()
                .any(|seg| owns(&format!("{prefix}-{seg}")))
        })
        .map(TimeFieldHit::Segment)
    };

    let Some(hit) = hit else {
        return Ok(());
    };

    let gallery = document
        .panel_state
        .forms_samples
        .time_gallery
        .get_or_insert_with(Gallery::new::<SERVER>);

    let refresh_prefix = match hit {
        TimeFieldHit::ToggleMenu => {
            gallery.menu_open = !gallery.menu_open;
            None
        }
        TimeFieldHit::SetSize(sz) => {
            gallery.set_size(sz);
            gallery.menu_open = false;
            None
        }
        TimeFieldHit::Segment(prefix) => {
            let field = match prefix {
                "time-field-default" => &mut gallery.default,
                "time-field-seconds" => &mut gallery.seconds,
                "time-field-twelve" => &mut gallery.twelve,
                _ => &mut gallery.invalid,
            };
            let value = event.input_value.as_str();
            if !field.set_segment_from_action(value) {
                field.step_from_action(value);
            }
            Some(prefix)
        }
    };

    if let Some(prefix) = refresh_prefix {
        const DEFAULT_IDS: &[&str] = &[
            "time-field-default-hour",
            "time-field-default-minute",
            "time-field-default-value",
        ];
        const SECONDS_IDS: &[&str] = &[
            "time-field-seconds-hour",
            "time-field-seconds-minute",
            "time-field-seconds-second",
        ];
        const TWELVE_IDS: &[&str] = &[
            "time-field-twelve-hour",
            "time-field-twelve-minute",
            "time-field-twelve-period",
        ];
        const INVALID_IDS: &[&str] = &[
            "time-field-invalid-hour",
            "time-field-invalid-minute",
        ];
        let refs = match prefix {
            "time-field-default" => DEFAULT_IDS,
            "time-field-seconds" => SECONDS_IDS,
            "time-field-twelve" => TWELVE_IDS,
            _ => INVALID_IDS,
        };
        return site.refresh::<SERVER>(ctx, document, "TimeField", refs);
    }

    site.replace::<SERVER>(ctx, document, "TimeField")
}
